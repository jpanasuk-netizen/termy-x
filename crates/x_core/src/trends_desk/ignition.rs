//! Ignition: the one-screen daily brief.
//!
//! Pure model — ranking today's replies, the streak, and the growth deltas.
//! `store` reads `desk.db` and composes an `IgnitionBrief`; the view renders
//! it. Nothing here posts.

use std::path::Path;

use super::domain::SourcePost;
use super::pack::heat_score;

mod store;
pub use store::{brief, capture};

/// Where today's post idea came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeaSource {
    ContentMap,
    Draft,
    Generated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostIdea {
    pub title: String,
    pub text: String,
    pub source: IdeaSource,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReplyPick {
    pub card_id: String,
    pub author: String,
    pub text: String,
    pub url: String,
    pub heat: f64,
    pub age_secs: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayResult {
    pub day: String,
    pub posts: u64,
    pub views: u64,
    pub likes: u64,
    pub replies: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub days: u32,
    pub delta_likes: f64,
    pub delta_views: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopPost {
    pub card_id: String,
    pub url: String,
    pub views: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DidItWork {
    pub yesterday: Option<DayResult>,
    pub window_7: Option<Window>,
    pub best_hour: Option<u8>,
    pub top_post: Option<TopPost>,
    /// One entry per day, oldest first, today last. Zero days included so a
    /// chart keeps its shape.
    pub series: Vec<DayResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyReason {
    NoIdea,
    NoFreshReplies,
    NoHistory,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IgnitionBrief {
    pub date: String,
    pub streak_days: u32,
    pub idea: Option<PostIdea>,
    pub replies: Vec<ReplyPick>,
    pub did_it_work: DidItWork,
    pub empty_reason: Option<EmptyReason>,
}

impl IgnitionBrief {
    /// The brief before any data exists. Every panel renders from this.
    pub fn empty(date: &str) -> Self {
        Self {
            date: date.to_string(),
            streak_days: 0,
            idea: None,
            replies: Vec::new(),
            did_it_work: DidItWork::default(),
            empty_reason: Some(EmptyReason::NoIdea),
        }
    }
}

/// Posts older than this are not worth replying to any more.
pub const REPLY_MAX_AGE_SECS: i64 = 6 * 3600;
/// A thinner reply thread makes a good reply more visible.
const QUIET_REPLY_COUNTS: u64 = 40;

/// The local calendar day for a unix time, as `YYYY-MM-DD`.
pub fn day_key(unix: i64) -> String {
    super::domain::chicago_stamp(unix).0
}

/// How much recency multiplies the heat rate. A fresh post has the author
/// still reading replies; a two-hour-old one mostly does not.
fn recency_boost(age_secs: i64) -> f64 {
    if age_secs < 15 * 60 {
        2.0
    } else if age_secs < 60 * 60 {
        1.4
    } else {
        1.0
    }
}

/// A good reply is more likely to be seen when the thread is not already
/// buried under hundreds of replies.
fn reply_window(post: &SourcePost) -> f64 {
    let replies = post.replies;
    if replies < 10 {
        1.3
    } else if replies < QUIET_REPLY_COUNTS {
        1.0
    } else if replies < 200 {
        0.8
    } else {
        0.5
    }
}

/// Today's five: hot *and* still worth joining. Replied, future, stale and
/// dead posts are excluded.
pub fn rank_replies(
    posts: &[SourcePost],
    replied: &[String],
    now: i64,
    max: usize,
) -> Vec<ReplyPick> {
    rank_replies_with_watchlist(posts, replied, &[], now, max)
}

/// Today's picks weighted by early reply window and operator watchlist handles.
pub fn rank_replies_with_watchlist(
    posts: &[SourcePost],
    replied: &[String],
    watchlist_handles: &[String],
    now: i64,
    max: usize,
) -> Vec<ReplyPick> {
    let mut scored: Vec<(f64, ReplyPick)> = Vec::new();
    for post in posts {
        if replied.iter().any(|id| id == &post.id) {
            continue;
        }
        let Some(created) = post
            .created_at
            .as_deref()
            .and_then(crate::time::parse_created_at)
        else {
            continue;
        };
        let age_secs = now - created;
        if !(0..=REPLY_MAX_AGE_SECS).contains(&age_secs) {
            continue;
        }
        let Some(heat) = heat_score(post, now) else {
            continue;
        };
        if heat < 1.0 {
            continue;
        }
        let is_watch = super::viral_formats::matches_watchlist(&post.author, watchlist_handles);
        let opp = super::viral_formats::reply_opportunity_score(post, now, is_watch, None);
        let score = heat * recency_boost(age_secs) * reply_window(post) + opp.score;
        scored.push((
            score,
            ReplyPick {
                card_id: post.id.clone(),
                author: post.author.clone(),
                text: post.text.clone(),
                url: post.url.clone(),
                heat,
                age_secs,
            },
        ));
    }
    scored.sort_by(|left, right| {
        right
            .0
            .partial_cmp(&left.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.1.card_id.cmp(&right.1.card_id))
    });
    scored.into_iter().take(max).map(|(_, pick)| pick).collect()
}

/// The calendar day before `day` (`YYYY-MM-DD`). Pure day arithmetic, no
/// datetime crate, and it never crosses a DST boundary because days are whole.
pub fn previous_day(day: &str) -> String {
    let Some((y, m, d)) = parse_day(day) else {
        return day.to_string();
    };
    let (y, m, d) = if d > 1 {
        (y, m, d - 1)
    } else if m > 1 {
        let prev_month = m - 1;
        (y, prev_month, days_in_month(y, prev_month))
    } else {
        (y - 1, 12, 31)
    };
    format!("{y:04}-{m:02}-{d:02}")
}

fn parse_day(day: &str) -> Option<(i32, u32, u32)> {
    let mut parts = day.split('-');
    let y = parts.next()?.parse::<i32>().ok()?;
    let m = parts.next()?.parse::<u32>().ok()?;
    let d = parts.next()?.parse::<u32>().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

/// Consecutive days with activity, counting back from `today`.
pub fn streak_from_days(days: &[String], today: &str) -> u32 {
    let mut sorted: Vec<String> = days.to_vec();
    sorted.sort();
    sorted.dedup();
    sorted.reverse();
    let mut streak = 0u32;
    let mut cursor = today.to_string();
    for day in &sorted {
        if day == &cursor {
            streak += 1;
            cursor = previous_day(&cursor);
        } else if day < &cursor {
            // Days are descending, so anything below the cursor after a hit is
            // a gap; anything above it was already counted.
            break;
        }
    }
    streak
}

/// Percent change, or `None` when there is no prior reading to compare to.
pub fn delta_pct(current: u64, prior: u64) -> Option<f64> {
    if prior == 0 {
        return None;
    }
    Some((current as f64 - prior as f64) / prior as f64 * 100.0)
}

/// The last `days` days ending `today`, oldest first, from daily metric rows.
/// Days with no rows still appear, zeroed, so the chart keeps its shape and a
/// quiet day reads as quiet rather than missing.
pub fn day_series(
    daily: &[(String, i64, i64, i64, i64, i64)],
    today: &str,
    days: usize,
) -> Vec<DayResult> {
    let mut out = Vec::with_capacity(days);
    let mut cursor = today.to_string();
    for _ in 0..days {
        let row = daily.iter().find(|row| row.0 == cursor);
        out.push(DayResult {
            day: cursor.clone(),
            posts: row.map_or(0, |row| row.1 as u64),
            likes: row.map_or(0, |row| row.2 as u64),
            replies: row.map_or(0, |row| row.4 as u64),
            views: row.map_or(0, |row| row.5 as u64),
        });
        cursor = previous_day(&cursor);
    }
    out.reverse();
    out
}

/// Today's post: the first unused idea from the Content Map.
pub fn pick_idea(ideas: &[(String, String)], used: &[String]) -> Option<PostIdea> {
    ideas
        .iter()
        .find(|(title, _)| !used.iter().any(|seen| seen == title))
        .map(|(title, text)| PostIdea {
            title: title.clone(),
            text: text.clone(),
            source: IdeaSource::ContentMap,
        })
}

/// Which day the database's newest activity is on, or `None` when empty.
pub fn latest_day(root: &Path) -> Option<String> {
    store::published_days(root).into_iter().next()
}

#[cfg(test)]
mod tests;
