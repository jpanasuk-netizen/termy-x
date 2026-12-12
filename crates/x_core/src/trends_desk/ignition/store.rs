//! Reading `desk.db` into an `IgnitionBrief`.
//!
//! Every function here opens the database; the caller runs them on a
//! background executor, never in a render path.

use std::path::Path;

use super::super::mc_schema;
use super::{DayResult, DidItWork, IgnitionBrief, ReplyPick, TopPost, Window};

/// Distinct local days with published activity, newest first.
pub fn published_days(root: &Path) -> Vec<String> {
    mc_schema::published_days(root)
}

/// Snapshot every published post from the last 30 days. Returns how many
/// posts were captured.
pub fn capture(root: &Path, now: i64) -> usize {
    let since = now - 30 * 86_400;
    let rows = mc_schema::published_since(root, since);
    let mut captured = 0;
    for (card_id, _, _, account_id) in &rows {
        if let Some((_, likes, reposts, replies, views)) = mc_schema::latest_counts(root, card_id) {
            mc_schema::snapshot_metrics(
                root, card_id, account_id, likes, reposts, replies, views, 0, 0, now,
            );
            captured += 1;
        }
    }
    captured
}

/// The whole brief for `now`.
pub fn brief(root: &Path, now: i64) -> IgnitionBrief {
    let today = super::day_key(now);
    let mut out = IgnitionBrief::empty(&today);
    out.streak_days = super::streak_from_days(&published_days(root), &today);

    let replied: Vec<String> = super::super::pack::load_pack(root)
        .receipts
        .into_iter()
        .map(|mark| mark.card_id)
        .collect();
    out.replies = today_replies(root, &replied, now);
    out.idea = first_content_map_idea(&crate::trends_desk::dankoe::load_content_map(root))
        .or_else(|| first_draft_idea(root));

    let daily = mc_schema::daily_metrics(root, now - 30 * 86_400);
    out.did_it_work = did_it_work(root, &daily, now, &out.date);

    out.empty_reason = if out.idea.is_none() {
        Some(super::EmptyReason::NoIdea)
    } else if out.replies.is_empty() {
        Some(super::EmptyReason::NoFreshReplies)
    } else if out.did_it_work.yesterday.is_none() {
        Some(super::EmptyReason::NoHistory)
    } else {
        None
    };
    out
}

/// The first Content Map idea, if the map has any.
fn first_content_map_idea(map: &crate::trends_desk::dankoe::ContentMap) -> Option<super::PostIdea> {
    for topic in &map.topics {
        for sub in &topic.subtopics {
            if let Some(idea) = sub.ideas.first() {
                let text = idea.text.clone();
                return Some(super::PostIdea {
                    title: text.chars().take(60).collect(),
                    text,
                    source: super::IdeaSource::ContentMap,
                });
            }
        }
    }
    None
}

/// The newest saved draft that is an original post, not a reply. Drafts carry
/// a `tone` of `reply` when they were written as a reply.
fn first_draft_idea(root: &Path) -> Option<super::PostIdea> {
    let path = crate::trends_desk::drafts_file(root);
    let rows = crate::drafts::load_drafts(&path);
    rows.into_iter()
        .filter(|row| {
            !row.tone
                .as_deref()
                .is_some_and(|tone| tone.eq_ignore_ascii_case("reply"))
        })
        .filter(|row| !row.text.trim().is_empty())
        .max_by(|left, right| left.created_at.cmp(&right.created_at))
        .map(|row| {
            let text = row.text.trim().to_string();
            super::PostIdea {
                title: text.chars().take(60).collect(),
                text,
                source: super::IdeaSource::Draft,
            }
        })
}

/// Today's picks from the posts table, minus anything already replied to.
fn today_replies(root: &Path, replied: &[String], now: i64) -> Vec<ReplyPick> {
    let Some(posts) = mc_schema::recent_posts(root, now - super::REPLY_MAX_AGE_SECS) else {
        return Vec::new();
    };
    let watchlist: Vec<String> = super::super::viral_operator::load_operator(root)
        .watchlist
        .into_iter()
        .map(|account| account.handle)
        .collect();
    super::rank_replies_with_watchlist(&posts, replied, &watchlist, now, 5)
}

/// Yesterday's result, the 7-day deltas, the best hour and the top post.
fn did_it_work(
    root: &Path,
    daily: &[(String, i64, i64, i64, i64, i64)],
    now: i64,
    today: &str,
) -> DidItWork {
    let mut out = DidItWork::default();
    let yesterday_key = super::previous_day(today);
    if let Some(row) = daily.iter().find(|row| row.0 == yesterday_key) {
        out.yesterday = Some(DayResult {
            day: row.0.clone(),
            posts: row.1 as u64,
            likes: row.2 as u64,
            replies: row.4 as u64,
            views: row.5 as u64,
        });
    }

    // Last 7 days vs the 7 before them, for the delta strip.
    let cutoff = now - 7 * 86_400;
    let (mut recent, mut prior) = ((0u64, 0u64), (0u64, 0u64));
    for row in daily {
        let unix_like = row.0.as_str() >= super::day_key(cutoff).as_str();
        let bucket = if unix_like { &mut recent } else { &mut prior };
        bucket.0 += row.2 as u64;
        bucket.1 += row.5 as u64;
    }
    if prior != (0, 0) {
        out.window_7 = Some(Window {
            days: 7,
            delta_likes: super::delta_pct(recent.0, prior.0).unwrap_or(0.0),
            delta_views: super::delta_pct(recent.1, prior.1).unwrap_or(0.0),
        });
    }

    out.best_hour = mc_schema::best_times(root, "", 1)
        .first()
        .map(|(_, hour, _)| *hour as u8);
    out.series = super::day_series(daily, today, 14);
    out
}

/// The single best-performing published post by latest views.
#[allow(dead_code)]
pub fn top_post(root: &Path) -> Option<TopPost> {
    let mut best: Option<TopPost> = None;
    for (card_id, url, _, _) in mc_schema::published_since(root, 0) {
        let Some((_, latest, _)) = mc_schema::metric_growth(root, &card_id) else {
            continue;
        };
        if best
            .as_ref()
            .is_none_or(|have| (latest as u64) > have.views)
        {
            best = Some(TopPost {
                card_id,
                url,
                views: latest as u64,
            });
        }
    }
    best
}
