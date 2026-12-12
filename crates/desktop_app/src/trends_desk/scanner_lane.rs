//! The Viral X scanner lane: a velocity scan over the desk's subjects on a
//! two-hour cadence (or on demand), and a ten-minute own-post tracker that
//! snapshots published posts for 24 hours and files spike / milestone
//! alerts. Both adapted from the viral-x-scanner setup doc to the desk's
//! free OpenCLI lane — no paid API, no invented numbers.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use gpui_kit::Context;
use termy_x::io::SystemRunner;
use termy_x::trends_desk::{
    MetricPoint, OpenCliDesk, ScannerCard, TrackerAlert, load_seen, save_seen, save_tracker_alerts,
    spike_alert, milestone_alert, rank_by_velocity, tracker_csv_rows,
};

use super::TrendsDesk;

const SCANNER_INTERVAL_MINS: u64 = 120;
const TRACKER_INTERVAL_MINS: u64 = 10;
/// Cap on live reads per tracker run, so the lane stays polite even with
/// several posts out at once.
const TRACKER_MAX_POSTS: usize = 8;
const TRACKED_WINDOW_SECS: i64 = 24 * 3600;
const RECHECK_QUIET_SECS: i64 = 30 * 60;

impl TrendsDesk {
    /// Wire both lanes at startup. The first scan runs a couple of minutes
    /// in so startup is never blocked on OpenCLI.
    pub(super) fn spawn_scanner_lane(&mut self, cx: &mut Context<Self>) {
        self.spawn_scanner_timer(cx);
        self.spawn_tracker_timer(cx);
    }

    fn spawn_scanner_timer(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut first = true;
            loop {
                let delay = if first {
                    first = false;
                    std::time::Duration::from_secs(2 * 60)
                } else {
                    std::time::Duration::from_secs(SCANNER_INTERVAL_MINS * 60)
                };
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |desk, cx| {
                    desk.run_scanner(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn spawn_tracker_timer(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(TRACKER_INTERVAL_MINS * 60))
                    .await;
                let _ = this.update(cx, |desk, cx| {
                    desk.run_tracker_tick(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Scan now, from the button. Same lane as the timer, just immediate.
    pub(crate) fn run_scanner_now(&mut self, cx: &mut Context<Self>) {
        if self.scanner_busy {
            self.action_note = "Scanner is already running.".into();
            cx.notify();
            return;
        }
        self.run_scanner(cx);
        cx.notify();
    }

    /// One scan: up to three subjects' live searches, velocity-ranked with
    /// seen-id filtering. Only the refresh owner drives OpenCLI so two
    /// windows never double-read.
    pub(crate) fn run_scanner(&mut self, cx: &mut Context<Self>) {
        if self.scanner_busy || !self.refresh_owner {
            return;
        }
        let topics: Vec<termy_x::trends_desk::Topic> = self
            .columns
            .iter()
            .filter(|column| column.topic.search_source != "treg")
            .take(3)
            .map(|column| column.topic.clone())
            .collect();
        if topics.is_empty() {
            return;
        }
        self.scanner_busy = true;
        let config = self.config.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let data_root = self.data_root.clone();
        let own = self.settings.reply_as.clone();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let desk = OpenCliDesk::new(&config, Arc::new(SystemRunner));
                    let mut collected: Vec<termy_x::trends_desk::SourcePost> = Vec::new();
                    let mut scanned = 0usize;
                    let mut last_error = String::new();
                    for topic in &topics {
                        let outcome = desk.run_topic(topic, "", &cancel);
                        if outcome.kind == termy_x::trends_desk::OutcomeKind::Fresh {
                            scanned += 1;
                            collected.extend(outcome.posts);
                        } else if !outcome.message.is_empty() {
                            last_error = outcome.message;
                        }
                        // Pacing between reads.
                        std::thread::sleep(std::time::Duration::from_millis(1_500));
                    }
                    (collected, scanned, last_error)
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.scanner_busy = false;
                let (fetched, scanned, last_error) = outcome;
                let mut seen = load_seen(&desk.data_root);
                let cards = rank_by_velocity(
                    fetched,
                    termy_x::time::unix_now(),
                    &seen,
                    &own,
                    1_000,
                    10,
                );
                if !cards.is_empty() {
                    for card in &cards {
                        seen.insert(card.id.clone());
                    }
                    let _ = save_seen(&desk.data_root, &seen);
                }
                if !cards.is_empty() {
                    desk.scanner_cards = cards;
                }
                desk.action_note = if scanned == 0 && !last_error.is_empty() {
                    format!("Scanner: no reads landed. {last_error}")
                } else {
                    format!("Scanner: {scanned} subject reads done. Cards show the fastest posts.")
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// One tracker tick: snapshot every tracked published post (up to the
    /// cap), then file spike / milestone alerts from the stored series.
    pub(crate) fn run_tracker_tick(&mut self, cx: &mut Context<Self>) {
        if !self.refresh_owner {
            return;
        }
        let config = self.config.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let data_root = self.data_root.clone();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let now = termy_x::time::unix_now();
                    let published: Vec<(String, String, String, String)> =
                        termy_x::trends_desk::mc_schema::published_since(
                            &data_root,
                            now - TRACKED_WINDOW_SECS,
                        );
                    if published.is_empty() {
                        return Vec::new();
                    }
                    let desk = OpenCliDesk::new(&config, Arc::new(SystemRunner));
                    let mut alerts: Vec<TrackerAlert> =
                        termy_x::trends_desk::load_tracker_alerts(&data_root);
                    for (card_id, url, _, _) in published.into_iter().take(TRACKER_MAX_POSTS) {
                        // Older posts are re-read every 30 minutes, fresh
                        // ones every tick, per the tracker cadence rules.
                        let points: Vec<MetricPoint> =
                            termy_x::trends_desk::mc_schema::metrics_for_card(&data_root, &card_id)
                                .into_iter()
                                .map(|(unix, views, _, _, _)| MetricPoint { unix, views: views.max(0) as u64 })
                                .collect();
                        let due = match points.last() {
                            Some(last) => now - last.unix >= RECHECK_QUIET_SECS,
                            None => true,
                        };
                        if !due {
                            continue;
                        }
                        let Ok(Some(post)) = desk.fetch_post_metrics(&card_id, &url, &cancel)
                        else {
                            continue;
                        };
                        termy_x::trends_desk::mc_schema::snapshot_metrics(
                            &data_root,
                            &card_id,
                            "",
                            post.likes as i64,
                            post.reposts as i64,
                            post.replies as i64,
                            post.views as i64,
                            0,
                            0,
                            now,
                        );
                        let mut series = points;
                        series.push(MetricPoint {
                            unix: now,
                            views: post.views,
                        });
                        if let Some((rate, reference, gained)) =
                            spike_alert(&series, post.views < 10_000)
                        {
                            let detail = format!(
                                "{:.0}/min vs {:.0}/min reference · +{gained} views",
                                rate, reference
                            );
                            push_alert(&mut alerts, &card_id, &url, "spike", detail, now);
                        }
                        if let Some(views) = milestone_alert(&series) {
                            let already = alerts.iter().any(|alert| {
                                alert.card_id == card_id && alert.kind == "milestone"
                            });
                            if !already {
                                push_alert(
                                    &mut alerts,
                                    &card_id,
                                    &url,
                                    "milestone",
                                    format!("{views} views"),
                                    now,
                                );
                            }
                        }
                    }
                    let _ = save_tracker_alerts(&data_root, &alerts);
                    alerts
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                if outcome.len() != desk.tracker_alerts.len() {
                    desk.tracker_alerts = outcome;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Copy the whole tracker series for the newest tracked post to the
    /// clipboard as CSV (timestamp,views,likes,bookmarks,reposts,quotes,replies).
    pub(crate) fn export_tracker_csv(&mut self, cx: &mut Context<Self>) {
        let data_root = self.data_root.clone();
        let csv = termy_x::trends_desk::mc_schema::newest_tracker_csv(&data_root);
        match csv {
            Some((name, text)) if !text.is_empty() => {
                self.copy_text(&text, cx);
                self.action_note = format!("Copied CSV for {name}.");
            }
            _ => {
                self.action_note =
                    "No tracker rows yet. Published posts get their first reading within 10 minutes."
                        .into();
            }
        }
        cx.notify();
    }
}

fn push_alert(
    alerts: &mut Vec<TrackerAlert>,
    card_id: &str,
    url: &str,
    kind: &str,
    detail: String,
    now: i64,
) {
    // One spike per post per hour, per the doc; milestones are keyed above.
    if kind == "spike"
        && alerts
            .iter()
            .any(|alert| alert.card_id == card_id && alert.kind == "spike" && now - alert.at_unix < 3_600)
    {
        return;
    }
    alerts.push(TrackerAlert {
        card_id: card_id.to_string(),
        url: url.to_string(),
        kind: kind.to_string(),
        detail,
        at_unix: now,
    });
}
