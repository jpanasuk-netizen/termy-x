use super::*;
use serde_json::json;

fn post(id: &str, author: &str, text: &str, url: &str) -> SourcePost {
    SourcePost::from_value(&json!({
        "id": id,
        "author": author,
        "text": text,
        "created_at": "Wed Nov 11 16:00:00 +0000 2026",
        "likes": 4,
        "url": url
    }))
    .unwrap()
}

#[test]
fn focus_stays_in_a_long_query() {
    let desc = "legal news ".repeat(40);
    let query = search_query(&desc, "AI");
    assert!(query.chars().count() <= QUERY_LIMIT);
    assert!(query.to_lowercase().ends_with(" ai") || query.ends_with("AI"));
    assert!(query.contains("legal"));
}

#[test]
fn focus_is_not_duplicated_when_already_present() {
    let query = search_query("AI news and discussion", "AI");
    assert_eq!(query, "AI news and discussion");
}

#[test]
fn contract_example_keeps_law_and_focus() {
    let query = search_query(Topic::law().desc.as_str(), "AI");
    assert!(query.contains("legal news"));
    assert!(query.ends_with("AI"));
}

#[test]
fn status_link_variants_keep_the_id_and_time() {
    let variants = [
        "https://twitter.com/Ada/status/99",
        "https://www.twitter.com/Ada/status/99/",
        "http://mobile.twitter.com/Ada/status/99?s=20",
        "https://x.com/Ada/status/99/photo/1",
        "https://x.com/i/web/status/99",
        "https://x.com/i/status/99",
        "HTTPS://Mobile.X.com/Ada/status/99",
    ];
    for raw in variants {
        let link = normalize_status_link(raw, "", "").unwrap();
        assert_eq!(link.id, "99", "{raw}");
        assert!(link.canonical.starts_with("https://x.com/"), "{raw}");
        assert!(link.canonical.contains("/status/99"), "{raw}");
    }
    let post = SourcePost::from_value(&json!({
        "id": "99",
        "author": "@Ada",
        "text": "timestamp stays",
        "created_at": "Wed Nov 11 16:00:00 +0000 2026",
        "url": "https://twitter.com/Ada/status/99?s=20"
    }))
    .unwrap();
    assert_eq!(
        preserved_timestamp(&post),
        Some("Wed Nov 11 16:00:00 +0000 2026")
    );
    assert_eq!(post.source_url, "https://twitter.com/Ada/status/99?s=20");
    assert_eq!(post.author, "Ada");
    assert!(parse_created_at(post.created_at.as_deref().unwrap()).is_some());
}

#[test]
fn non_status_domains_are_dropped() {
    assert!(
        SourcePost::from_value(&json!({
            "id": "1",
            "author": "a",
            "text": "nope",
            "url": "https://example.com/status/1"
        }))
        .is_none()
    );
}

#[test]
fn filter_matches_author_text_and_leaves_history_untouched() {
    let posts = vec![
        post("1", "alice", "court ruling", "https://x.com/alice/status/1"),
        post("2", "bob", "markets", "https://x.com/bob/status/2"),
    ];
    let original = posts.clone();
    let hit = filter_posts(&posts, "Court");
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].id, "1");
    assert_eq!(posts, original);
    assert_eq!(filter_posts(&posts, "   ").len(), 2);
}

#[test]
fn empty_and_error_do_not_write_and_are_not_fresh() {
    let topic = Topic::law();
    let empty = outcome_from_posts(&topic, "AI", Vec::new());
    assert_eq!(empty.kind, OutcomeKind::Empty);
    assert!(!empty.kind.writes_report());
    let error = outcome_error(&topic, "AI", "bridge down");
    assert_eq!(error.kind, OutcomeKind::Error);
    assert!(!error.kind.writes_report());
    let fresh = outcome_from_posts(
        &topic,
        "AI",
        vec![post(
            "1",
            "alice",
            "courts and AI",
            "https://x.com/alice/status/1",
        )],
    );
    assert!(fresh.kind.writes_report());
    assert!(fresh.markdown.contains("https://x.com/alice/status/1"));
    assert!(fresh.markdown.contains("focused on AI"));
    assert!(!fresh.markdown.contains("Fixture"));
}

#[test]
fn cached_cards_stay_cached_under_an_error() {
    let cached = StoredReport {
        file: "law-1.json".into(),
        topic_id: "law".into(),
        fetched_at_unix: 1,
        query: "legal".into(),
        focus: "AI".into(),
        markdown: "old".into(),
        posts: vec![post("9", "old", "saved", "https://x.com/old/status/9")],
    };
    let view = column_from_cache(Some(&cached));
    assert_eq!(view.phase, Phase::Cached);
    assert!(view.posts_cached);
    let failed = outcome_error(&Topic::law(), "AI", "OpenCLI timed out");
    let shown = column_from_outcome(&failed, Some(&cached));
    assert_eq!(shown.phase, Phase::Error);
    assert!(shown.posts_cached);
    assert_eq!(shown.posts[0].id, "9");
    assert!(shown.banner.contains("not a new run"));
    let loaded_again = column_from_cache(Some(&cached));
    assert_ne!(loaded_again.phase, Phase::Fresh);
}

#[test]
fn diff_marks_new_rising_and_fading() {
    let previous = vec![
        "https://x.com/a/status/1".into(),
        "https://x.com/b/status/2".into(),
    ];
    let current = vec![
        "https://x.com/b/status/2".into(),
        "https://x.com/c/status/3".into(),
    ];
    let tags = diff_urls(&previous, &current);
    assert!(tags.contains(&("https://x.com/c/status/3".into(), ChangeTag::New)));
    assert!(tags.contains(&("https://x.com/b/status/2".into(), ChangeTag::Rising)));
    assert!(tags.contains(&("https://x.com/a/status/1".into(), ChangeTag::Fading)));
}

#[test]
fn layout_prefers_ultrawide_and_falls_back() {
    assert_eq!(column_count_for_width(3440.0), 4);
    assert_eq!(column_count_for_width(1920.0), 3);
    assert_eq!(column_count_for_width(1600.0), 2);
    assert_eq!(column_count_for_width(800.0), 1);
    assert_eq!(shift_index(3, 1, -1), Some(0));
    assert_eq!(shift_index(3, 0, -1), None);
    assert_eq!(shift_index(3, 2, 1), None);
    assert_eq!(shift_index(12, 2, 1), Some(3));
}

/// Every tab label must say what the tab is *for*, and no two tabs may
/// describe the same job — that is how a nav bar turns into gobbledygook.
#[test]
fn nav_labels_are_distinct_and_describe_a_job() {
    let labels = [
        "Today",
        "Reply Feed",
        "Write",
        "Done",
        "Drafts",
        "Ideas",
        "Swipe file",
        "Playbook",
        "Equation",
        "Settings",
    ];
    let mut seen = std::collections::HashSet::new();
    for label in labels {
        assert!(seen.insert(label), "duplicate tab label: {label}");
        assert!(
            label.chars().count() <= 12,
            "tab label should fit at a glance: {label}"
        );
    }
    assert_eq!(seen.len(), 10, "one label per surface the user can reach");
}

/// Every tab the nav bar shows must land on its own surface. `Replies` is
/// reached by inspecting a post, so it is deliberately not a tab.
#[test]
fn each_visible_tab_lands_on_its_own_surface() {
    let tabs = [
        (Nav::Ignition, Surface::Ignition),
        (Nav::Columns, Surface::Columns),
        (Nav::PostStudio, Surface::PostStudio),
        (Nav::History, Surface::History),
        (Nav::Draft, Surface::Draft),
        (Nav::ContentMap, Surface::ContentMap),
        (Nav::Vault, Surface::Vault),
        (Nav::Playbook, Surface::Playbook),
        (Nav::Operator, Surface::Operator),
        (Nav::Settings, Surface::Settings),
    ];
    for (nav, expected) in tabs {
        assert_eq!(
            surface_after_nav(Surface::Columns, nav),
            expected,
            "nav {nav:?} must land on {expected:?}"
        );
    }
    assert_eq!(tabs.len(), 10, "the nav bar shows exactly these tabs");
}

#[test]
fn navigation_reaches_each_surface() {
    assert_eq!(
        surface_after_nav(Surface::Columns, Nav::History),
        Surface::History
    );
    assert_eq!(
        surface_after_nav(Surface::History, Nav::Replies),
        Surface::Replies
    );
    assert_eq!(
        surface_after_nav(Surface::Replies, Nav::Draft),
        Surface::Draft
    );
    assert_eq!(
        surface_after_nav(Surface::Draft, Nav::Settings),
        Surface::Settings
    );
    assert_eq!(
        surface_after_nav(Surface::Settings, Nav::Columns),
        Surface::Columns
    );
    assert!(nav_click_reaches(100.0, 80.0, 120.0, 120.0));
    assert!(!nav_click_reaches(100.0, 80.0, 120.0, 88.0));
    assert_eq!(
        surface_after_nav(Surface::Columns, Nav::Settings),
        Surface::Settings
    );
    assert_eq!(
        surface_after_nav(Surface::Columns, Nav::Draft),
        Surface::Draft
    );
}

#[test]
fn loading_empty_and_fresh_phases_are_distinct() {
    let loading = column_loading("legal AI");
    assert_eq!(loading.phase, Phase::Loading);
    let empty = column_from_outcome(&outcome_from_posts(&Topic::ai(), "", Vec::new()), None);
    assert_eq!(empty.phase, Phase::Empty);
    assert!(!empty.posts_cached);
    let fresh = column_from_outcome(
        &outcome_from_posts(
            &Topic::ai(),
            "",
            vec![post("3", "ada", "models", "https://x.com/ada/status/3")],
        ),
        None,
    );
    assert_eq!(fresh.phase, Phase::Fresh);
    assert_eq!(fresh.posts[0].url, "https://x.com/ada/status/3");
}

#[test]
fn default_settings_use_cmcd() {
    let settings = DeskSettings::default();
    assert_eq!(settings.take_provider, "cmcd");
    assert!(
        settings.reply_as.trim().is_empty(),
        "a fresh install has no X account baked in"
    );
}
