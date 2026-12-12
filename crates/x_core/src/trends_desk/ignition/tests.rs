//! Tests for the pure Ignition model. No database, no network.

use super::*;

fn post(id: &str, hours_ago: i64, likes: u64, now: i64) -> SourcePost {
    SourcePost {
        id: id.to_string(),
        author: "ada".to_string(),
        text: format!("post {id}"),
        // A bare unix string is accepted by parse_created_at.
        created_at: Some((now - hours_ago * 3600).to_string()),
        url: format!("https://x.com/ada/status/{id}"),
        source_url: String::new(),
        likes,
        reposts: 0,
        views: 100,
        replies: 1,
        ..SourcePost::default()
    }
}

#[test]
fn rank_replies_prefers_hot_and_recent() {
    let now = 10_000_000;
    let posts = vec![post("1", 2, 500, now), post("2", 0, 50, now)];
    let picks = rank_replies(&posts, &[], now, 5);
    assert_eq!(picks.len(), 2);
    assert_eq!(picks[0].card_id, "2", "a fresh post outranks a 2h one");
}

#[test]
fn rank_replies_excludes_already_replied() {
    let now = 10_000_000;
    let posts = vec![post("1", 0, 50, now), post("2", 0, 50, now)];
    let picks = rank_replies(&posts, &["1".to_string()], now, 5);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].card_id, "2");
}

#[test]
fn rank_replies_ignores_future_and_stale_posts() {
    let now = 10_000_000;
    let posts = vec![post("1", -1, 900, now), post("2", 9, 900, now)];
    assert!(rank_replies(&posts, &[], now, 5).is_empty());
}

#[test]
fn rank_replies_caps_at_max() {
    let now = 10_000_000;
    let posts: Vec<SourcePost> = (0..9).map(|n| post(&n.to_string(), 0, 50, now)).collect();
    assert_eq!(rank_replies(&posts, &[], now, 5).len(), 5);
}

#[test]
fn streak_counts_consecutive_days_ending_today() {
    let days = ["2026-11-29", "2026-11-28", "2026-11-27", "2026-11-24"]
        .map(String::from)
        .to_vec();
    assert_eq!(streak_from_days(&days, "2026-11-29"), 3);
    assert_eq!(streak_from_days(&days, "2026-11-24"), 1, "ends at today");
    assert_eq!(streak_from_days(&[], "2026-11-29"), 0);
}

#[test]
fn streak_counts_each_day_once() {
    let days = ["2026-11-29", "2026-11-29", "2026-11-28"]
        .map(String::from)
        .to_vec();
    assert_eq!(streak_from_days(&days, "2026-11-29"), 2);
}

#[test]
fn previous_day_crosses_month_and_year() {
    assert_eq!(previous_day("2026-11-29"), "2026-11-28");
    assert_eq!(previous_day("2026-11-01"), "2026-10-31");
    assert_eq!(previous_day("2026-03-01"), "2026-02-28");
    assert_eq!(previous_day("2024-03-01"), "2024-02-29", "leap year");
    assert_eq!(previous_day("2027-01-01"), "2026-12-31");
}

#[test]
fn delta_pct_zero_prior_is_none() {
    assert_eq!(delta_pct(10, 0), None);
    assert_eq!(delta_pct(0, 0), None);
    assert_eq!(delta_pct(15, 10), Some(50.0));
    assert_eq!(delta_pct(5, 10), Some(-50.0));
}

#[test]
fn pick_idea_skips_used_and_prefers_newest() {
    let ideas = [
        ("used one".to_string(), "text".to_string()),
        ("fresh one".to_string(), "text".to_string()),
    ];
    let picked = pick_idea(&ideas, &["used one".to_string()]).expect("a fresh idea");
    assert_eq!(picked.title, "fresh one");
    assert_eq!(picked.source, IdeaSource::ContentMap);
    assert!(pick_idea(&ideas, &["used one".into(), "fresh one".into()]).is_none());
}

#[test]
fn empty_brief_names_every_panel() {
    let brief = IgnitionBrief::empty("2026-11-29");
    assert_eq!(brief.streak_days, 0);
    assert!(brief.idea.is_none());
    assert!(brief.replies.is_empty());
    assert!(brief.did_it_work.yesterday.is_none());
    assert_eq!(brief.empty_reason, Some(EmptyReason::NoIdea));
}

#[test]
fn day_key_is_the_local_calendar_day() {
    // 2026-11-29T18:00:00Z is 2026-11-29 in Chicago (UTC-6).
    assert_eq!(day_key(1_795_975_200), "2026-11-29");
    // 06:40Z the next day is already Nov 30 locally.
    assert_eq!(day_key(1_796_020_800), "2026-11-30");
}

fn day_row(day: &str, views: u64) -> (String, i64, i64, i64, i64, i64) {
    (day.to_string(), 1, 10, 0, 2, views as i64)
}

#[test]
fn day_series_is_oldest_to_newest_and_zero_fills_missing_days() {
    let daily = vec![day_row("2026-11-27", 500), day_row("2026-11-29", 900)];
    let series = day_series(&daily, "2026-11-29", 14);
    assert_eq!(series.len(), 14, "every day gets a bar, even zero days");
    assert_eq!(series[13].day, "2026-11-29", "newest last");
    assert_eq!(series[13].views, 900);
    assert_eq!(series[12].day, "2026-11-28", "missing day is zero-filled");
    assert_eq!(series[12].views, 0);
    assert_eq!(series[0].day, "2026-11-16", "oldest first, 13 days back");
    assert_eq!(series[0].views, 0);
}

#[test]
fn day_series_caps_at_the_requested_window() {
    let daily: Vec<_> = (0..40)
        .map(|n| day_row(&format!("2026-11-{n:02}"), 100))
        .collect();
    assert_eq!(day_series(&daily, "2026-12-05", 14).len(), 14);
}

#[test]
fn day_series_never_repeats_a_day() {
    let daily = vec![day_row("2026-11-29", 100), day_row("2026-11-29", 200)];
    let series = day_series(&daily, "2026-11-29", 14);
    let mut seen = std::collections::HashSet::new();
    for day in &series {
        assert!(seen.insert(day.day.clone()), "duplicate day {}", day.day);
    }
}
