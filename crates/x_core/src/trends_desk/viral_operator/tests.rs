use super::*;

fn board_with_context() -> OperatorBoard {
    let mut board = OperatorBoard::default();
    board.profile.niche = "desk tools".into();
    board.profile.offer = "a calmer way to post".into();
    board.profile.audience = "Sam, who posts daily and hates planning".into();
    board
}

fn fill_watchlist(board: &mut OperatorBoard) {
    for index in 0..WATCHLIST_TARGET {
        board
            .add_watch(
                &format!("acct{index}"),
                "X",
                &format!("https://x.com/acct{index}"),
            )
            .unwrap();
    }
}

#[test]
fn draft_only_and_the_roi_line_is_not_a_reading() {
    assert!(DRAFT_ONLY);
    assert!(ROI_RULE.contains("not a measured"));
    assert!(APPROVAL_LINE.contains("Draft only"));
    assert_eq!(STEPS.len(), 7);
    assert_eq!(STEPS[0].index, 1);
    assert_eq!(STEPS[6].index, 7);
}

#[test]
fn empty_board_asks_for_context_before_anything_else() {
    let action = next_action(&OperatorBoard::default());
    assert_eq!(action.step, 1);
    assert!(action.line.contains("one person"));
    assert!(!step_ready(&OperatorBoard::default(), 1));
}

#[test]
fn next_action_walks_the_seven_steps() {
    let mut board = board_with_context();
    let action = next_action(&board);
    assert_eq!(action.step, 2);
    assert!(action.line.contains("0/10"));
    fill_watchlist(&mut board);
    assert_eq!(next_action(&board).step, 1);
    assert!(next_action(&board).line.contains("primary"));
    let x = board.add_channel("X").unwrap();
    board.set_primary(x, true).unwrap();
    assert!(next_action(&board).line.contains("hand"));
    board.mark_hand_run().unwrap();
    assert!(next_action(&board).line.contains("Sunday"));
    board.allow_weekly().unwrap();
    assert_eq!(next_action(&board).step, 3);
    let angle = board
        .add_angle(
            "shipping weekly",
            "I build the desk",
            ProofMode::BuildInPublic,
            FunnelJob::TofReach,
            AngleShape::HowTo,
        )
        .unwrap();
    assert_eq!(next_action(&board).step, 4);
    board.ensure_package(&angle).unwrap();
    {
        let package = board.package_mut(&angle).unwrap();
        package.titles[0] = "Ship the weekly post".into();
        package.hooks[0] = "Open the desk. Write one post.".into();
        package.image_brief = "One post this week".into();
        package.promise = "You leave with a draft.".into();
        package.cta = "Write yours today.".into();
        package.triggers.novelty = true;
        package.triggers.self_interest = true;
    }
    assert!(board.packages[0].is_ready());
    assert_eq!(next_action(&board).step, 5);
    board.package_mut(&angle).unwrap().presentation = Presentation {
        easy: true,
        no_waste: true,
        mobile: true,
        scrolling: true,
        sound_off: true,
    };
    assert_eq!(next_action(&board).step, 7);
    assert!(next_action(&board).line.contains("measured"));
}

#[test]
fn primary_cap_and_format_gaps() {
    let mut board = OperatorBoard::default();
    let x = board.add_channel("X").unwrap();
    let yt = board.add_channel("YouTube").unwrap();
    let blog = board.add_channel("Blog").unwrap();
    board.set_primary(x, true).unwrap();
    board.set_primary(yt, true).unwrap();
    assert!(board.set_primary(blog, true).is_err());
    assert_eq!(board.primary_count(), 2);
    board.toggle_format(x, FormatKind::ShortWritten);
    board.toggle_format(yt, FormatKind::LongVideo);
    let gaps = format_gaps(&board.channels);
    assert_eq!(gaps, vec![FormatKind::ShortVideo, FormatKind::LongWritten]);
    assert!(format_gaps(&[]).is_empty());
    assert_eq!(board.channels[yt].role, ChannelRole::OwnedTrust);
    assert_eq!(board.channels[x].role, ChannelRole::RentedReach);
}

#[test]
fn counts_reject_shorthand_and_guesses() {
    assert_eq!(parse_count("1,200"), Some(1200));
    assert_eq!(parse_count("1_200"), Some(1200));
    assert_eq!(parse_count("12k"), None);
    assert_eq!(parse_count("about 10"), None);
    assert_eq!(parse_count("12.4"), None);
    assert_eq!(parse_count(""), None);
    let mut board = OperatorBoard::default();
    assert!(board.set_hours_text("six").is_err());
    assert!(board.set_hours_text("200").is_err());
    board.set_hours_text("6").unwrap();
    assert_eq!(board.profile.hours_per_week, Some(6));
    board.set_hours_text("").unwrap();
    assert_eq!(board.profile.hours_per_week, None);
    let index = board.add_channel("X").unwrap();
    assert!(board.set_followers_text(index, "about 1000").is_err());
    assert!(board.channels[index].followers.is_none());
    board.set_followers_text(index, "1,200").unwrap();
    assert_eq!(
        board.channels[index]
            .followers
            .as_ref()
            .unwrap()
            .as_measured(),
        Some(1200)
    );
}

#[test]
fn outliers_need_a_real_link_and_a_measured_baseline() {
    assert!(is_real_link("https://x.com/alice/status/1"));
    assert!(!is_real_link("x.com/alice/status/1"));
    assert!(!is_real_link("javascript:alert(1)"));
    assert!(!is_real_link("https://localhost/post"));
    let mut board = OperatorBoard::default();
    assert!(
        board
            .add_outlier("https://x.com/alice/status/1", "shipping", "", "100")
            .is_err()
    );
    let read = board
        .add_outlier("https://x.com/alice/status/1", "shipping", "9000", "")
        .unwrap();
    assert!(!read.flagged);
    assert!(read.multiple.is_none());
    assert!(read.reason.contains("Not flagged"));
    board.set_outlier_usual(0, "3000").unwrap();
    let read = read_outlier(&board.outliers[0]);
    assert!(read.flagged);
    assert!((read.multiple.unwrap() - 3.0).abs() < 0.001);
    board.set_outlier_usual(0, "4000").unwrap();
    let read = read_outlier(&board.outliers[0]);
    assert!(!read.flagged);
    assert!(read.multiple.unwrap() < OUTLIER_MULTIPLE);
    board.outliers[0].account_usual = Some(Figure {
        kind: FigureKind::Guess,
        value: 10,
        source: "guess".into(),
    });
    let read = read_outlier(&board.outliers[0]);
    assert!(!read.flagged);
    assert!(read.multiple.is_none());
    board.outliers[0].account_usual = Some(Figure::measured(0, "typed by you"));
    assert!(!read_outlier(&board.outliers[0]).flagged);
}

#[test]
fn topics_group_only_flagged_posts_with_a_name() {
    let mut board = OperatorBoard::default();
    board
        .add_outlier(
            "https://x.com/a/status/1",
            "Shipping weekly",
            "9000",
            "2000",
        )
        .unwrap();
    board
        .add_outlier(
            "https://x.com/b/status/2",
            "shipping weekly",
            "1000",
            "2000",
        )
        .unwrap();
    board
        .add_outlier("https://x.com/c/status/3", "", "9000", "2000")
        .unwrap();
    let groups = group_topics(&board.outliers);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].count, 1);
    assert_eq!(groups[0].topic, "Shipping weekly");
    assert_eq!(board.flagged_count(), 2);
}

#[test]
fn packaging_rules_and_trigger_stack() {
    assert!(!image_brief_ok(""));
    assert!(image_brief_ok("One calm weekly desk"));
    assert!(!image_brief_ok("one two three four five six"));
    let mut triggers = Triggers::default();
    assert!(!triggers.ready());
    triggers.toggle("novelty");
    assert!(!triggers.ready());
    triggers.toggle("emotion");
    assert!(triggers.ready());
    assert_eq!(triggers.stacked(), 2);
    let mut presentation = Presentation::default();
    assert!(!presentation.ready());
    for key in ["easy", "no_waste", "mobile", "scrolling", "sound_off"] {
        presentation.toggle(key);
    }
    assert!(presentation.ready());
}

#[test]
fn sunday_math_for_the_known_week() {
    assert!(is_sunday("2026-11-29"));
    assert!(!is_sunday("2026-12-02"));
    assert_eq!(week_ending_sunday("2026-12-02"), "2026-12-06");
    assert_eq!(week_ending_sunday("2026-11-29"), "2026-11-29");
    assert_eq!(operator_columns(3440.0), 3);
    assert_eq!(operator_columns(1920.0), 2);
    assert_eq!(operator_columns(800.0), 1);
}

#[test]
fn review_uses_only_the_last_seven_measured_days() {
    let mut days = Vec::new();
    for index in 0..10 {
        days.push(DayReading {
            day: format!("2026-11-{index:02}"),
            posts: 1,
            views: 1,
            likes: 0,
        });
    }
    for offset in 0..7 {
        days.push(DayReading {
            day: format!("2026-11-{:02}", 10 + offset),
            posts: 1,
            views: 10,
            likes: 2,
        });
    }
    let week = review_from_days(&days, Some(9), "2026-12-02");
    assert_eq!(week.days_read, 7);
    assert_eq!(week.views, 70);
    assert!((week.daily_avg_views.unwrap() - 10.0).abs() < 0.001);
    assert_eq!(week.latest_vs_avg_pct.unwrap().round() as i64, 0);
    assert_eq!(week.best_hour, Some(9));
    assert_eq!(week.week_ending, "2026-12-06");
    let quiet = review_from_days(&[], Some(30), "2026-12-02");
    assert_eq!(quiet.days_read, 0);
    assert!(quiet.daily_avg_views.is_none());
    assert!(quiet.latest_vs_avg_pct.is_none());
    assert!(quiet.best_hour.is_none());
    assert_eq!(
        measured_summary(&quiet),
        vec!["No reading yet.".to_string()]
    );
    let zeros = vec![DayReading {
        day: "2026-12-01".into(),
        posts: 0,
        views: 0,
        likes: 0,
    }];
    let flat = review_from_days(&zeros, None, "2026-12-02");
    assert!(flat.latest_vs_avg_pct.is_none());
    assert!(
        measured_summary(&flat)
            .iter()
            .any(|line| line.contains("Nothing to compare"))
    );
}

#[test]
fn latest_day_versus_a_real_average() {
    let days = vec![
        DayReading {
            day: "2026-11-30".into(),
            posts: 0,
            views: 0,
            likes: 0,
        },
        DayReading {
            day: "2026-12-01".into(),
            posts: 1,
            views: 100,
            likes: 10,
        },
        DayReading {
            day: "2026-12-02".into(),
            posts: 1,
            views: 300,
            likes: 20,
        },
    ];
    let week = review_from_days(&days, None, "2026-12-02");
    assert_eq!(week.posts, 2);
    assert_eq!(week.views, 400);
    assert!((week.daily_avg_views.unwrap() - (400.0 / 3.0)).abs() < 0.001);
    let pct = week.latest_vs_avg_pct.unwrap();
    assert!((pct - 125.0).abs() < 0.2, "{pct}");
    assert_eq!(week.best_day.as_deref(), Some("2026-12-02"));
    let tie = vec![
        DayReading {
            day: "2026-12-01".into(),
            posts: 1,
            views: 300,
            likes: 1,
        },
        DayReading {
            day: "2026-12-02".into(),
            posts: 1,
            views: 300,
            likes: 1,
        },
    ];
    let tied = review_from_days(&tie, None, "2026-12-02");
    assert_eq!(tied.best_day.as_deref(), Some("2026-12-02"));
}

#[test]
fn guesses_stay_out_of_the_measured_lines_and_survive_a_reread() {
    let mut board = OperatorBoard::default();
    let week = review_from_days(
        &[DayReading {
            day: "2026-12-02".into(),
            posts: 1,
            views: 50,
            likes: 3,
        }],
        Some(9),
        "2026-12-02",
    );
    board.record_measured(week);
    let ending = board.latest_review().unwrap().week_ending.clone();
    board
        .add_guess(&ending, "views will hit 99999 next week")
        .unwrap();
    board.set_winning_topic(&ending, "shipping");
    let review = board.latest_review().unwrap();
    let measured = measured_summary(&review.measured).join("\n");
    let guesses = guess_summary(review).join("\n");
    assert!(!measured.contains("99999"));
    assert!(!measured.contains("shipping"));
    assert!(!measured.to_lowercase().contains("guess"));
    assert!(guesses.contains("99999"));
    assert!(guesses.contains("your call"));
    let again = review_from_days(
        &[DayReading {
            day: "2026-12-02".into(),
            posts: 2,
            views: 80,
            likes: 4,
        }],
        Some(9),
        "2026-12-02",
    );
    board.record_measured(again);
    let review = board.latest_review().unwrap();
    assert_eq!(review.measured.views, 80);
    assert_eq!(review.guesses.len(), 1);
    assert_eq!(review.winning_topic, "shipping");
}

#[test]
fn versions_copy_the_users_words_and_invent_no_digits() {
    let package = Package {
        id: "p1".into(),
        angle_id: "a1".into(),
        titles: vec![
            "Ship the weekly post".into(),
            String::new(),
            String::new(),
            String::new(),
            "A calmer Friday draft".into(),
        ],
        image_brief: "One post".into(),
        hooks: vec![
            "Open the desk.".into(),
            "Write one post.".into(),
            "Stop at the draft.".into(),
        ],
        promise: "You leave with a draft.".into(),
        cta: "Write yours.".into(),
        triggers: Triggers::default(),
        presentation: Presentation::default(),
    };
    let versions = draft_winner_versions(&package, "shipping");
    assert_eq!(versions.len(), WINNER_VERSIONS);
    let blob = versions.join("\n");
    assert!(!blob.chars().any(|ch| ch.is_ascii_digit()));
    assert!(blob.contains("Ship the weekly post"));
    assert!(blob.contains("Open the desk."));
    for banned in ["unlock", "delve", "leverage", "game-changer", "as an ai"] {
        assert!(!blob.to_lowercase().contains(banned), "{banned}");
    }
    let empty = Package {
        id: "p".into(),
        angle_id: "a".into(),
        titles: vec![String::new(); 5],
        image_brief: String::new(),
        hooks: vec![String::new(); 3],
        promise: String::new(),
        cta: String::new(),
        triggers: Triggers::default(),
        presentation: Presentation::default(),
    };
    let blanks = draft_winner_versions(&empty, "");
    assert!(
        blanks
            .iter()
            .all(|line| !line.chars().any(|ch| ch.is_ascii_digit()))
    );
    assert!(blanks[0].contains("first title is empty"));
}

#[test]
fn hand_run_blocks_until_the_inputs_exist_and_weekly_waits() {
    let mut board = board_with_context();
    assert!(board.mark_hand_run().is_err());
    fill_watchlist(&mut board);
    assert!(board.mark_hand_run().is_err());
    let index = board.add_channel("X").unwrap();
    board.set_primary(index, true).unwrap();
    board.mark_hand_run().unwrap();
    assert!(board.allow_weekly().is_ok());
    board.hand_run = false;
    board.normalize();
    assert!(!board.weekly_ok);
    assert!(board.allow_weekly().is_err());
}

#[test]
fn vault_import_keeps_real_numbers_and_does_not_flag() {
    let mut board = OperatorBoard::default();
    let report = board.import_vault(&[
        VaultImport {
            author: "alice".into(),
            url: "not a link".into(),
            views: 10,
            likes: 1,
            reposts: 0,
            replies: 0,
        },
        VaultImport {
            author: "bob".into(),
            url: "https://x.com/bob/status/2".into(),
            views: 0,
            likes: 0,
            reposts: 0,
            replies: 0,
        },
        VaultImport {
            author: "cara".into(),
            url: "https://x.com/cara/status/3".into(),
            views: 0,
            likes: 4,
            reposts: 1,
            replies: 2,
        },
        VaultImport {
            author: "cara".into(),
            url: "https://x.com/cara/status/3".into(),
            views: 20,
            likes: 1,
            reposts: 0,
            replies: 0,
        },
    ]);
    assert_eq!(report.added, 1);
    assert_eq!(report.skipped_link, 1);
    assert_eq!(report.skipped_numbers, 1);
    assert_eq!(report.skipped_duplicate, 1);
    assert_eq!(board.flagged_count(), 0);
    assert_eq!(board.outliers[0].post_count.as_ref().unwrap().value, 8);
    assert!(board.outliers[0].account_usual.is_none());
    assert!(report.line().contains("None are flagged"));
    assert_eq!(
        board.import_vault(&[]).line(),
        "The swipe file is empty. Nothing was added."
    );
}

#[test]
fn presentation_read_catches_audio_and_filler() {
    let empty = presentation_read("  ");
    assert!(!empty.easy);
    assert!(empty.line(true).contains("sound off"));
    let quiet = presentation_read("Open the desk.\nWrite one post.");
    assert!(quiet.sound_off);
    assert!(quiet.no_waste);
    assert!(quiet.mobile);
    let loud = presentation_read("Unmute this. Sound on for the story.");
    assert!(!loud.sound_off);
    let filler = presentation_read("Let me explain the whole system in this thread I will cover.");
    assert!(!filler.no_waste);
}

#[test]
fn board_round_trips_and_repairs_a_weekly_flag_without_a_hand_run() {
    let dir = tempfile::tempdir().unwrap();
    let mut board = board_with_context();
    fill_watchlist(&mut board);
    let index = board.add_channel("Newsletter").unwrap();
    board.set_primary(index, true).unwrap();
    board.mark_hand_run().unwrap();
    board.allow_weekly().unwrap();
    board.cycle_skill(SkillKind::Copywriting);
    let angle = board
        .add_angle(
            "ops",
            "I run the desk",
            ProofMode::Proof,
            FunnelJob::BofConvert,
            AngleShape::StepByStep,
        )
        .unwrap();
    board.ensure_package(&angle).unwrap();
    save_operator(dir.path(), &board).unwrap();
    let loaded = load_operator(dir.path());
    assert_eq!(loaded.profile.audience, board.profile.audience);
    assert!(loaded.weekly_ok);
    assert!(loaded.team_checked);
    assert_eq!(loaded.packages[0].titles.len(), TITLE_SLOTS);
    assert_eq!(loaded.packages[0].hooks.len(), HOOK_SLOTS);
    assert_eq!(loaded.skills.len(), 4);
    assert_eq!(loaded.skills[0].plan, SkillPlan::Hire);
    let mut tampered = loaded;
    tampered.hand_run = false;
    tampered.weekly_ok = true;
    tampered.normalize();
    assert!(!tampered.weekly_ok);
    assert_eq!(
        load_operator(&dir.path().join("missing")),
        OperatorBoard::default()
    );
}

#[test]
fn studio_seed_uses_the_package_words() {
    let angle = Angle {
        id: "a".into(),
        topic: "shipping".into(),
        only_i: "I build it".into(),
        proof: ProofMode::BuildInPublic,
        funnel: FunnelJob::TofReach,
        shape: AngleShape::HowTo,
    };
    assert_eq!(studio_seed(&angle, None), "How-to: shipping");
    let package = Package {
        id: "p".into(),
        angle_id: "a".into(),
        titles: vec!["Title".into()],
        image_brief: String::new(),
        hooks: vec!["Open the desk.".into()],
        promise: "A draft.".into(),
        cta: "Write it.".into(),
        triggers: Triggers::default(),
        presentation: Presentation::default(),
    };
    let seed = studio_seed(&angle, Some(&package));
    assert!(seed.starts_with("Open the desk."));
    assert!(seed.contains("A draft."));
    assert!(!seed.chars().any(|ch| ch.is_ascii_digit()));
}
