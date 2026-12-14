//! Viral X scanner: velocity ranking over fetched posts, plus the own-post
//! tracker math (spike / milestone / 24h summary) from metric snapshots.
//!
//! Adapted from the viral-x-scanner setup doc to the desk's free OpenCLI
//! lane. Deviations from the doc are deliberate and stated inline:
//! OpenCLI search rows do not carry author follower counts, so the doc's
//! `score = velocity / max(followers, 500)` cannot be computed here — the
//! ranking is velocity alone and cards are labelled as such. No number is
//! ever invented: posts with an unparseable timestamp are skipped, and a
//! card only carries numbers it actually read.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::domain::SourcePost;
use crate::time::parse_created_at;

/// A post that is beating the clock: high engagement rate for its age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScannerCard {
    pub id: String,
    pub author: String,
    pub text: String,
    pub url: String,
    pub views: u64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    pub created_at: String,
    /// When this card's numbers were read (unix), for the "read at" line.
    pub read_at_unix: i64,
    /// views/hour, or likes/hour when the row had no views yet.
    pub velocity_per_h: f64,
    pub velocity_basis: &'static str,
    pub media: Vec<String>,
}

/// Rank fetched posts by engagement velocity. `seen` are ids from earlier
/// scans; `own_handle` is the user's handle (no @) and is skipped. Posts
/// under `min_views` are dropped, unparseable timestamps are dropped, and
/// the rest are ordered fastest-first, capped at `cap`.
pub fn rank_by_velocity(
    posts: Vec<SourcePost>,
    now_unix: i64,
    seen: &BTreeSet<String>,
    own_handle: &str,
    min_views: u64,
    cap: usize,
) -> Vec<ScannerCard> {
    let own = own_handle.trim().trim_start_matches('@');
    let mut cards: Vec<ScannerCard> = Vec::new();
    for post in posts {
        if seen.contains(&post.id) || post.id.is_empty() || post.url.is_empty() {
            continue;
        }
        if !own.is_empty()
            && post
                .author
                .trim()
                .trim_start_matches('@')
                .eq_ignore_ascii_case(own)
        {
            continue;
        }
        let Some(created) = post.created_at.as_deref().and_then(parse_created_at) else {
            continue;
        };
        let age_secs = now_unix - created;
        if age_secs < 0 {
            continue;
        }
        let age_h = (age_secs as f64 / 3600.0).max(0.5);
        let (velocity, basis) = if post.views > 0 {
            (post.views as f64 / age_h, "views/h")
        } else {
            (post.likes as f64 / age_h, "likes/h")
        };
        if post.views < min_views {
            continue;
        }
        if velocity <= 0.0 {
            continue;
        }
        cards.push(ScannerCard {
            id: post.id.clone(),
            author: post.author.clone(),
            text: post.text.clone(),
            url: post.url.clone(),
            views: post.views,
            likes: post.likes,
            reposts: post.reposts,
            replies: post.replies,
            created_at: post.created_at.clone().unwrap_or_default(),
            read_at_unix: now_unix,
            velocity_per_h: velocity,
            velocity_basis: basis,
            media: post.media.clone(),
        });
    }
    cards.sort_by(|a, b| {
        b.velocity_per_h
            .partial_cmp(&a.velocity_per_h)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.id.cmp(&a.id))
    });
    cards.truncate(cap);
    cards
}

// ── scan state ───────────────────────────────────────────────────────────

const SCAN_STATE_FILE: &str = "scan_state.json";
const SCAN_STATE_MAX: usize = 5_000;

pub fn scan_state_path(root: &Path) -> std::path::PathBuf {
    root.join(SCAN_STATE_FILE)
}

pub fn load_seen(root: &Path) -> BTreeSet<String> {
    let Ok(text) = std::fs::read_to_string(scan_state_path(root)) else {
        return BTreeSet::new();
    };
    serde_json::from_str::<Vec<String>>(&text)
        .map(|rows| rows.into_iter().collect())
        .unwrap_or_default()
}

pub fn save_seen(root: &Path, seen: &BTreeSet<String>) -> Result<(), String> {
    let mut rows: Vec<String> = seen.iter().cloned().collect();
    if rows.len() > SCAN_STATE_MAX {
        let drop = rows.len() - SCAN_STATE_MAX;
        rows.drain(0..drop);
    }
    let path = scan_state_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string(&rows).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

// ── format library ───────────────────────────────────────────────────────

/// One dated, sourced line block per saved card. The reverse-engineered
/// hook/structure fields are filled by the analysis pass when it runs;
/// the stub always carries the real numbers and the link.
pub fn append_format_card(root: &Path, card: &ScannerCard) -> Result<(), String> {
    let path = root.join("format-library.md");
    if !path.exists() {
        std::fs::write(
            &path,
            "# Format library\n\nOne card per stolen format. Numbers are the source's, read at the time shown.\n\n",
        )
        .map_err(|error| error.to_string())?;
    }
    let (date, hour, minute) = super::domain::chicago_stamp(card.read_at_unix);
    let entry = format!(
        "| {date} {hour:02}:{minute:02} CT | @{} | {:.0} {basis} | {views} views / {likes} likes | new | {link}\n",
        card.author.trim().trim_start_matches('@'),
        card.velocity_per_h,
        views = card.views,
        likes = card.likes,
        basis = card.velocity_basis,
        link = card.url,
    );
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .map_err(|error| error.to_string())?;
    file.write_all(entry.as_bytes())
        .map_err(|error| error.to_string())
}

// ── tracker math ─────────────────────────────────────────────────────────

/// One reading of a tracked post's view count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricPoint {
    pub unix: i64,
    pub views: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackerAlert {
    pub card_id: String,
    pub url: String,
    pub kind: String,
    pub detail: String,
    pub at_unix: i64,
}

const MILESTONE_VIEWS: u64 = 10_000;

/// Spike detection per the scanner doc: current-interval views/min at
/// least 2x the reference (average of up to 3 previous intervals, floor
/// 1.0/min) and at least 20 views/min and at least 100 new views. Small
/// accounts use 5/min and 25 new. The fake-spike guard recomputes against
/// the last interval where the count actually changed when the previous
/// interval gained 0 views.
pub fn spike_alert(points: &[MetricPoint], small_account: bool) -> Option<(f64, f64, u64)> {
    if points.len() < 2 {
        return None;
    }
    let last = points[points.len() - 1];
    let prev = points[points.len() - 2];
    let span_min = (last.unix - prev.unix) as f64 / 60.0;
    if span_min <= 0.0 {
        return None;
    }
    let gained = last.views.saturating_sub(prev.views);
    let rate = gained as f64 / span_min;

    // Reference: up to 3 intervals before the current one, from the last
    // reading where the count actually changed (X's counter stalls).
    let mut reference = Vec::new();
    let mut cursor = points.len() - 2;
    while cursor > 0 && reference.len() < 3 {
        let a = points[cursor - 1];
        let b = points[cursor];
        if b.views > a.views {
            let mins = (b.unix - a.unix) as f64 / 60.0;
            if mins > 0.0 {
                reference.push((b.views - a.views) as f64 / mins);
            }
        }
        cursor -= 1;
    }
    let reference_rate = if reference.is_empty() {
        1.0
    } else {
        (reference.iter().sum::<f64>() / reference.len() as f64).max(1.0)
    };

    let (min_rate, min_new) = if small_account {
        (5.0, 25u64)
    } else {
        (20.0, 100u64)
    };
    if gained >= min_new && rate >= min_rate && rate >= 2.0 * reference_rate {
        Some((rate, reference_rate, gained))
    } else {
        None
    }
}

/// First reading at or above the milestone.
pub fn milestone_alert(points: &[MetricPoint]) -> Option<u64> {
    points
        .iter()
        .find(|point| point.views >= MILESTONE_VIEWS)
        .map(|point| point.views)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DaySummary {
    pub card_id: String,
    pub url: String,
    pub views: u64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    /// Views at 1/3/6/12/24h, `None` where no row sat within 10 minutes.
    pub checkpoints: [Option<u64>; 4],
    /// (views, minutes) of the fastest observed 30-minute stretch.
    pub fastest_30m: Option<(u64, f64)>,
    /// True when tracking began more than 15 minutes after posting.
    pub partial_coverage: bool,
    pub posted_unix: i64,
}

const CHECKPOINT_HOURS: [f64; 4] = [1.0, 3.0, 6.0, 12.0];

/// The 24-hour summary for one post from its snapshot rows.
pub fn summary_24h(
    card_id: &str,
    url: &str,
    posted_unix: i64,
    points: &[MetricPoint],
    totals: (u64, u64, u64),
) -> DaySummary {
    let mut out = DaySummary {
        card_id: card_id.to_string(),
        url: url.to_string(),
        posted_unix,
        ..DaySummary::default()
    };
    if let Some(last) = points.last() {
        out.views = last.views;
    }
    let (likes, reposts, replies) = totals;
    out.likes = likes;
    out.reposts = reposts;
    out.replies = replies;

    if let Some(first) = points.first() {
        out.partial_coverage = first.unix - posted_unix > 15 * 60;
    }

    for (index, hours) in CHECKPOINT_HOURS.iter().enumerate() {
        let target = posted_unix + (*hours * 3600.0) as i64;
        out.checkpoints[index] = points
            .iter()
            .filter(|point| (point.unix - target).abs() <= 10 * 60)
            .map(|point| point.views)
            .next();
    }

    let mut best: Option<(u64, f64)> = None;
    for window in points.windows(2) {
        let mins = (window[1].unix - window[0].unix) as f64 / 60.0;
        if !(10.0..=50.0).contains(&mins) {
            continue;
        }
        let gained = window[1].views.saturating_sub(window[0].views);
        if best.is_none_or(|(views, _)| gained > views) {
            best = Some((gained, mins));
        }
    }
    out.fastest_30m = best;
    out
}

/// CSV rows for one tracked post: timestamp,views,likes,bookmarks,reposts,quotes,replies.
pub fn tracker_csv_rows(rows: &[(i64, i64, i64, i64, i64)]) -> String {
    let mut out = String::from("timestamp,views,likes,bookmarks,reposts,quotes,replies\n");
    for (unix, views, likes, reposts, replies) in rows {
        out.push_str(&format!("{unix},{views},{likes},0,{reposts},0,{replies}\n"));
    }
    out
}

// ── alerts file ──────────────────────────────────────────────────────────

const ALERTS_FILE: &str = "tracker-alerts.json";
const ALERTS_MAX: usize = 50;

pub fn tracker_alerts_path(root: &Path) -> std::path::PathBuf {
    root.join(ALERTS_FILE)
}

pub fn load_tracker_alerts(root: &Path) -> Vec<TrackerAlert> {
    let Ok(text) = std::fs::read_to_string(tracker_alerts_path(root)) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_tracker_alerts(root: &Path, alerts: &[TrackerAlert]) -> Result<(), String> {
    let mut rows: Vec<TrackerAlert> = alerts.to_vec();
    if rows.len() > ALERTS_MAX {
        let drop = rows.len() - ALERTS_MAX;
        rows.drain(0..drop);
    }
    let path = tracker_alerts_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn post(id: &str, mins_ago: i64, views: u64, likes: u64) -> SourcePost {
        SourcePost::from_value(&json!({
            "id": id,
            "author": format!("user_{id}"),
            "text": format!("fixture {id}"),
            "created_at": 1_700_000_000i64 - mins_ago * 60,
            "views": views,
            "likes": likes,
            "url": format!("https://x.com/user_{id}/status/{id}"),
        }))
        .unwrap()
    }

    fn point(mins_ago: i64, views: u64) -> MetricPoint {
        MetricPoint {
            unix: 1_700_000_000 - mins_ago * 60,
            views,
        }
    }

    #[test]
    fn velocity_rank_skips_seen_own_stale_and_low_views() {
        // Ids must be numeric: SourcePost normalizes status links and a
        // non-numeric id never survives a real fetch either. `post()` takes
        // minutes-ago, so "1005" at -5 is five minutes in the future.
        let mut posts = vec![
            post("1001", 10, 5_000, 10),
            post("1002", 300, 5_000, 10),
            post("1003", 5, 500, 300),
            post("1004", 5, 9_999, 10), // faster than 1001, so it ranks first
            post("1005", -5, 9_999, 10),
        ];
        // A genuinely timestamp-less row is dropped, not guessed.
        let timeless = json!({
            "id": "1006",
            "author": "user_1006",
            "text": "fixture 1006",
            "views": 9_999,
            "url": "https://x.com/user_1006/status/1006",
        });
        posts.push(SourcePost::from_value(&timeless).unwrap());
        let mut seen = BTreeSet::new();
        seen.insert("1002".to_string());
        let cards = rank_by_velocity(posts, 1_700_000_000, &seen, "user_1003", 1_000, 10);
        let ids: Vec<&str> = cards.iter().map(|card| card.id.as_str()).collect();
        assert_eq!(ids, vec!["1004", "1001"]);
        let card = &cards[1];
        // 10 minutes floored to the 0.5h minimum age: 5_000/0.5 = 10_000/h.
        assert!((card.velocity_per_h - 10_000.0).abs() < 1.0);
        assert_eq!(card.velocity_basis, "views/h");
    }

    #[test]
    fn likes_fallback_when_views_missing() {
        let raw = json!({
            "id": "1006",
            "author": "someone",
            "text": "fixture",
            "created_at": 1_700_000_000i64 - 30 * 60,
            "likes": 600,
            "url": "https://x.com/someone/status/1006",
        });
        let post = SourcePost::from_value(&raw).unwrap();
        let cards = rank_by_velocity(vec![post], 1_700_000_000, &BTreeSet::new(), "", 0, 10);
        // min_views filter: views=0 < min 0 passes when min_views is 0.
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].velocity_basis, "likes/h");
        assert!((cards[0].velocity_per_h - 1_200.0).abs() < 1.0);
    }

    #[test]
    fn spike_fires_on_a_real_acceleration_and_guard_skips_the_stall() {
        // 30-minute intervals. First legs crawl at 10-20/min, the last leg
        // jumps to 60/min: above 2x the reference and 100+ new views.
        let ramp = vec![
            point(240, 0),
            point(180, 600),
            point(120, 1_200),
            point(90, 1_800),
            point(60, 3_600),
        ];
        let spike = spike_alert(&ramp, false).expect("spike fires");
        assert!(spike.0 >= 2.0 * spike.1);

        // Stalled counter: previous interval gained 0, catch-up interval
        // must be tested against the last changed interval, not the stall.
        let stalled = vec![
            point(180, 0),
            point(120, 3_600),
            point(60, 3_600),
            point(30, 4_500),
        ];
        // 900 new over 30m = 30/min; reference from last changed = 60/min.
        assert!(spike_alert(&stalled, false).is_none());

        let quiet = vec![
            point(180, 0),
            point(120, 60),
            point(90, 90),
            point(60, 120),
            point(30, 145),
        ];
        assert!(spike_alert(&quiet, false).is_none());
    }

    #[test]
    fn milestone_fires_once_at_the_threshold() {
        let points = vec![point(30, 5_000), point(15, 9_999), point(5, 10_500)];
        assert_eq!(milestone_alert(&points), Some(10_500));
        let under = vec![point(30, 5_000), point(5, 9_999)];
        assert_eq!(milestone_alert(&under), None);
    }

    #[test]
    fn summary_uses_checkpoints_within_ten_minutes_and_flags_coverage() {
        // `point(mins_ago)` counts back from 1_700_000_000 and the post went
        // up 24h ago, so the checkpoint at `hours` after posting sits
        // (24 - hours) hours before now.
        let posted = 1_700_000_000 - 24 * 3600;
        // Ascending time (mins_ago descending), monotonically growing views.
        // A checkpoint at `hours` after posting sits (24 - hours) hours
        // before now: 6h -> 1080, 12h -> 720 minutes ago.
        let points = vec![
            point(24 * 60 - 20, 0),           // first read 20m after posting -> partial
            point((24 - 3) * 60 + 40, 3_600), // 40m past the 3h checkpoint -> blank
            point(20 * 60, 3_900),
            point((24 - 6) * 60 - 3, 4_200), // 3m before the 6h checkpoint
            point((24 - 6) * 60 - 33, 4_300), // 30m later than the row above
            point((24 - 12) * 60 + 3, 4_500), // 3m past the 12h checkpoint
            point((24 - 12) * 60 - 357, 4_800), // ~6h checkpoint age minus 3m
            point(0, 5_000),
        ];
        let summary = summary_24h(
            "c1",
            "https://x.com/a/status/1",
            posted,
            &points,
            (50, 5, 2),
        );
        assert_eq!(summary.views, 5_000);
        assert_eq!(summary.checkpoints[0], None); // 1h: nothing within 10m
        assert_eq!(summary.checkpoints[1], None); // 3h: nearest row is 40m off
        assert_eq!(summary.checkpoints[2], Some(4_200)); // 6h hit
        assert_eq!(summary.checkpoints[3], Some(4_500)); // 12h hit
        assert!(summary.partial_coverage);
        // The only 10–50 minute window: 4200 -> 4300 over 30 minutes.
        assert_eq!(summary.fastest_30m, Some((100, 30.0)));
    }

    #[test]
    fn csv_rows_shape() {
        let rows = vec![(1_700_000_000, 120, 10, 2, 1)];
        assert_eq!(
            tracker_csv_rows(&rows),
            "timestamp,views,likes,bookmarks,reposts,quotes,replies\n1700000000,120,10,0,2,0,1\n"
        );
    }
}
