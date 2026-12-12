//! House Hub Museum viral synthesis:
//! - `@stanleybystan` 100 Viral Tweet Formats (L92, Dec 2 2026 reference)
//! - `@benmathew` Dec 2026 X signal weights (L88)
//! - `@VibeMarketer_` 0.25s attention formula & 8 studies (L86)
//! - Shahriar `Data -> Context -> Tension -> Insight -> Action` arc (L74)
//! - Smidstrup crisp question & <15w opener rules (L83) + Pascio 50/25/25 mix (L84)
//! - Early reply-window opportunity scoring for viral X threads (`@ryangrowthh`, L79/L81).

use std::cell::RefCell;
use std::fmt::Write as _;

use super::domain::SourcePost;

thread_local! {
    static ACTIVE_REPLY_CONTEXT: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub struct ReplyContextGuard;

impl Drop for ReplyContextGuard {
    fn drop(&mut self) {
        ACTIVE_REPLY_CONTEXT.with(|slot| slot.borrow_mut().take());
    }
}

/// Bind live reply-window & watchlist context for background take generation so
/// `cli_take_prompt` and `reply_prompt` optimize for early-window mutual replies
/// without breaking existing prompt signatures.
pub fn bind_take_reply_context(
    post: &SourcePost,
    is_watchlist: bool,
    now_unix: i64,
    tone: &str,
) -> ReplyContextGuard {
    let age = post_age_secs(post, now_unix);
    let block = reply_rules_block(tone, age, post.replies, post.likes, is_watchlist);
    ACTIVE_REPLY_CONTEXT.with(|slot| {
        *slot.borrow_mut() = Some(block);
    });
    ReplyContextGuard
}

pub fn active_reply_context() -> Option<String> {
    ACTIVE_REPLY_CONTEXT.with(|slot| slot.borrow().clone())
}

/// Provenance tag so reference stats from external studies are never presented as
/// this account's measured analytics.
pub const STANLEY_REF_LABEL: &str =
    "@stanleybystan (Dec 2 ref, 20M+ impr.) — pick 3 formats matching your voice";

/// Maximum opener word count matching `@VibeMarketer_` Study 1 (0.25s scroll test).
pub const VIBE_OPENER_WORDS: usize = 12;

/// Primary distribution goal for an original post (`@stanleybystan`, L92).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormatBucket {
    #[default]
    Any,
    GetSaved,
    StartConversation,
    Spread,
}

impl FormatBucket {
    pub const ALL: &'static [Self] = &[
        Self::Any,
        Self::GetSaved,
        Self::StartConversation,
        Self::Spread,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::GetSaved => "save",
            Self::StartConversation => "conversation",
            Self::Spread => "spread",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Any => "Any Goal",
            Self::GetSaved => "Get Saved",
            Self::StartConversation => "Conversations",
            Self::Spread => "Spread",
        }
    }

    pub fn ref_benchmark(self) -> &'static str {
        match self {
            Self::Any => "Mix Get Saved + Conversations + Spread around 3 repeatable formats",
            Self::GetSaved => {
                "Target: Bookmarks + Copy-link (Stanley Dec 2 ref >= 6 saves / 1k impressions)"
            }
            Self::StartConversation => {
                "Target: Replies + Mutual Reply ~28.25x (Stanley Dec 2 ref >= 1 reply / 1k)"
            }
            Self::Spread => {
                "Target: Quote-reposts + DM Shares ~7.06x (Stanley Dec 2 ref 100k+ spread)"
            }
        }
    }

    pub fn prompt_guidance(self) -> &'static str {
        match self {
            Self::Any => {
                "Optimize for both saves (concrete actionable steps or checklist) and replies (clear open tension or sharp question peers answer)."
            }
            Self::GetSaved => {
                "Optimize for Bookmarks & Copy-link: deliver a compact, self-contained checklist, workflow, numbered steps, or contrast that readers want to pull back up later."
            }
            Self::StartConversation => {
                "Optimize for Replies & Mutual Reply (~28.25x a Like): take one crisp falsifiable stance and pair it with an open practitioner question under 15 words."
            }
            Self::Spread => {
                "Optimize for Quote-reposts & DM Shares (~7.06x a Like): present a shareable workflow/stack contrast, non-obvious mechanism, or complete before/after shift."
            }
        }
    }
}

/// One structure from `@stanleybystan`'s 100 Viral Tweet Formats (L92), using abstract
/// pattern instructions rather than copy-paste bracket templates.
#[derive(Debug, Clone, Copy)]
pub struct StanleyFormat {
    pub number: u16,
    pub bucket: FormatBucket,
    pub name: &'static str,
    pub pattern: &'static str,
    pub why_it_works: &'static str,
    pub tones: &'static [&'static str],
}

pub const STANLEY_FORMATS: &[StanleyFormat] = &[
    StanleyFormat {
        number: 5,
        bucket: FormatBucket::GetSaved,
        name: "Steal This Workflow / Prompt",
        pattern: "State the real test/outcome first -> 'steal the exact steps/checklist I used:' -> tight numbered breakdown.",
        why_it_works: "Immediate utility triggers Bookmarks and Copy-link saves.",
        tones: &["smart", "supportive"],
    },
    StanleyFormat {
        number: 7,
        bucket: FormatBucket::GetSaved,
        name: "Compressed Playbook",
        pattern: "Open with real time spent in the craft -> distill the hard-won playbook you would hand yourself on day 1.",
        why_it_works: "Compresses years of trial-and-error into high-save bullets.",
        tones: &["smart", "spicy"],
    },
    StanleyFormat {
        number: 8,
        bucket: FormatBucket::GetSaved,
        name: "Exact Repeatable Workflow",
        pattern: "Name the concrete output without common friction -> lay out the repeatable step-by-step flow.",
        why_it_works: "Actionable systems get bookmarked and DM-shared to teammates.",
        tones: &["smart"],
    },
    StanleyFormat {
        number: 20,
        bucket: FormatBucket::GetSaved,
        name: "System Behind the Result",
        pattern: "Open with an honest real ship or observation -> unpack the hidden system/constraint behind it.",
        why_it_works: "Turns an outcome into a reusable mental model.",
        tones: &["smart", "spicy"],
    },
    StanleyFormat {
        number: 23,
        bucket: FormatBucket::GetSaved,
        name: "Before / After Tool Shift",
        pattern: "Name the exact bottleneck removed -> contrast old slow path vs new concrete workflow cleanly.",
        why_it_works: "Sharp before/after delta earns high dwell, saves, and quotes.",
        tones: &["smart"],
    },
    StanleyFormat {
        number: 44,
        bucket: FormatBucket::GetSaved,
        name: "Milestone & Cuts",
        pattern: "Share a real milestone -> list what genuinely moved the needle and what turned out to be wasted effort.",
        why_it_works: "Honest cuts and wins build credibility without hype.",
        tones: &["smart", "supportive"],
    },
    StanleyFormat {
        number: 54,
        bucket: FormatBucket::StartConversation,
        name: "Unseen Craft Truth",
        pattern: "Call out the unglamorous constraint nobody mentions in threads -> invite how other builders handle it.",
        why_it_works: "Experienced peers jump into the replies with war stories.",
        tones: &["spicy", "smart", "question"],
    },
    StanleyFormat {
        number: 58,
        bucket: FormatBucket::StartConversation,
        name: "Practitioner Trade-Off",
        pattern: "Frame two concrete options -> name where most picks break -> ask which trade-off readers choose.",
        why_it_works: "Clear A-vs-B tension invites fast, opinionated replies.",
        tones: &["question", "spicy", "smart"],
    },
    StanleyFormat {
        number: 63,
        bucket: FormatBucket::StartConversation,
        name: "Falsifiable Claim + Question",
        pattern: "One punchy falsifiable observation <=12 words -> one sharp open question under 15 words.",
        why_it_works: "Low reading friction + high mutual-reply pull (~28.25x Like ref).",
        tones: &["question", "funny"],
    },
    StanleyFormat {
        number: 70,
        bucket: FormatBucket::Spread,
        name: "Setup vs Single Tool",
        pattern: "Challenge comparing isolated tools -> contrast the full end-to-end setup and how pieces interlock.",
        why_it_works: "Reframes a noisy debate into a quote-worthy takeaway.",
        tones: &["spicy", "smart"],
    },
    StanleyFormat {
        number: 90,
        bucket: FormatBucket::Spread,
        name: "Whole Stack Audit",
        pattern: "Lay out every piece in a real stack/workflow, what each owns, and what got dropped.",
        why_it_works: "Complete audits travel well in DMs and Quote-reposts.",
        tones: &["smart", "supportive"],
    },
    StanleyFormat {
        number: 91,
        bucket: FormatBucket::Spread,
        name: "Nonlinear Combo Leverage",
        pattern: "Show why one isolated habit/tool scales slowly -> show how pairing two specific levers changes the curve.",
        why_it_works: "Crisp A + B leverage insights trigger shares and bookmarks.",
        tones: &["smart", "spicy"],
    },
];

/// Pascio 50 / 25 / 25 weekly content mix target (L84).
#[derive(Debug, Clone, Copy)]
pub struct MixTarget {
    pub pillar: &'static str,
    pub share_pct: u8,
    pub goal: &'static str,
}

pub const PASCIO_MIX: [MixTarget; 3] = [
    MixTarget {
        pillar: "Niche authority (workflows, teardowns, checklists)",
        share_pct: 50,
        goal: "Get Saved & Bookmarked",
    },
    MixTarget {
        pillar: "Personal build stories & shipped lessons",
        share_pct: 25,
        goal: "Spread via Quotes & DMs",
    },
    MixTarget {
        pillar: "Playful punchlines & sharp questions",
        share_pct: 25,
        goal: "Start Conversations & Mutual Replies",
    },
];

pub fn stanley_by_number(number: u16) -> Option<&'static StanleyFormat> {
    STANLEY_FORMATS.iter().find(|f| f.number == number)
}

pub fn stanley_for_bucket(bucket: FormatBucket) -> Vec<&'static StanleyFormat> {
    STANLEY_FORMATS
        .iter()
        .filter(|f| bucket == FormatBucket::Any || f.bucket == bucket)
        .collect()
}

pub fn pick_stanley_format(bucket: FormatBucket, tone: &str, hint: &str) -> &'static StanleyFormat {
    let lower_tone = tone.trim().to_ascii_lowercase();
    let pool = stanley_for_bucket(bucket);
    let tone_matches: Vec<&'static StanleyFormat> = pool
        .iter()
        .copied()
        .filter(|f| f.tones.iter().any(|t| *t == lower_tone))
        .collect();
    let chosen_pool = if tone_matches.is_empty() {
        pool
    } else {
        tone_matches
    };
    let hash: usize = hint.bytes().fold(0usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(b as usize)
    });
    chosen_pool[hash % chosen_pool.len()]
}

pub fn cycle_stanley_format(bucket: FormatBucket, current: Option<u16>, delta: i32) -> Option<u16> {
    let pool = stanley_for_bucket(bucket);
    if pool.is_empty() {
        return None;
    }
    let ids: Vec<u16> = pool.iter().map(|f| f.number).collect();
    match current.and_then(|num| ids.iter().position(|id| *id == num)) {
        None => {
            if delta >= 0 {
                ids.first().copied()
            } else {
                ids.last().copied()
            }
        }
        Some(pos) => {
            let next = pos as isize + delta as isize;
            if next < 0 || next >= ids.len() as isize {
                None
            } else {
                Some(ids[next as usize])
            }
        }
    }
}

pub fn stanley_row_label(bucket: FormatBucket, number: Option<u16>) -> String {
    match number.and_then(stanley_by_number) {
        Some(fmt) if bucket == FormatBucket::Any || fmt.bucket == bucket => {
            format!("L92 #{}: {}", fmt.number, fmt.name)
        }
        _ => match bucket {
            FormatBucket::Any => "Format: Auto (L92)".into(),
            _ => format!("Format: Auto ({})", bucket.label()),
        },
    }
}

/// Recommend a balanced 3-format starter kit (one per Stanley bucket: Get Saved,
/// Start Conversation, Spread) matching L92 "pick 3 formats in your voice".
pub fn recommend_three_formats(focus: &str) -> [&'static StanleyFormat; 3] {
    let f = focus.to_ascii_lowercase();
    let save_num = if f.contains("law") || f.contains("policy") {
        20
    } else {
        5
    };
    let convo_num = if f.contains("ai") || f.contains("code") || f.contains("dev") {
        58
    } else {
        54
    };
    let spread_num = if f.contains("ai") || f.contains("tool") {
        90
    } else {
        70
    };
    [
        stanley_by_number(save_num).unwrap_or(&STANLEY_FORMATS[0]),
        stanley_by_number(convo_num).unwrap_or(&STANLEY_FORMATS[6]),
        stanley_by_number(spread_num).unwrap_or(&STANLEY_FORMATS[9]),
    ]
}

/// Prompt-ready House Hub Museum rules for original X posts & threads.
pub fn original_post_rules_block(
    bucket: FormatBucket,
    format_num: Option<u16>,
    tone: &str,
    is_thread: bool,
    quote_mode: bool,
    hint: &str,
) -> String {
    let mut out = String::new();
    let fmt = format_num
        .and_then(stanley_by_number)
        .filter(|f| bucket == FormatBucket::Any || f.bucket == bucket)
        .unwrap_or_else(|| pick_stanley_format(bucket, tone, hint));

    let _ = writeln!(
        out,
        "HOUSE HUB VIRAL OPTIMIZATION (@benmathew + @VibeMarketer_ + @stanleybystan L92):"
    );
    let _ = writeln!(out, "- Goal direction: {}", bucket.prompt_guidance());
    let _ = writeln!(
        out,
        "- Structure cue (L92 #{} {}): {}",
        fmt.number, fmt.name, fmt.pattern
    );
    let _ = writeln!(
        out,
        "- 0.25s attention rule: line 1 MUST be <= 12 words, concrete, zero greeting/backstory/disclaimer."
    );
    let _ = writeln!(
        out,
        "- Problem & bad-practice contrast: lead with the real cost, bottleneck, or practice you oppose (attack broken workflows, not people)."
    );
    let _ = writeln!(
        out,
        "- High-weight X signals: craft standalone save/bookmark value + DM-share clarity + honest reply pull. ZERO engagement bait ('like if you agree', 'comment X for link', 'bookmark this'), ZERO hashtags, ZERO emojis unless genuinely warranted."
    );
    let _ = writeln!(
        out,
        "- Honest specifics rule: ONLY use exact numbers, dates, tools, or milestones actually present in Topic/Idea/Notes/Map above. Never copy reference figures or invent numbers, and NEVER emit [placeholder] brackets."
    );
    if is_thread {
        let _ = writeln!(
            out,
            "- Thread arc (L74 Shahriar): Tweet 1 = sharp hook + stakes; body tweets walk Data -> Context -> Tension -> Insight -> Action cleanly, separated by lines containing only ---."
        );
    }
    if quote_mode {
        let _ = writeln!(
            out,
            "- Quote-tweet edge: do not merely summarize the linked post; sharpen its blind spot, real-world trade-off, or concrete takeaway so people quote/save YOUR angle."
        );
    }
    if tone.trim().eq_ignore_ascii_case("question") || bucket == FormatBucket::StartConversation {
        let _ = writeln!(
            out,
            "- Conversation pull (L83 Smidstrup): keep to <=15 words OR one punchy claim + one specific open practitioner question (max 1-2 question marks)."
        );
    }
    out
}

/// Prompt-ready House Hub Museum guidance for replies to viral X posts.
pub fn reply_rules_block(
    tone: &str,
    age_secs: Option<i64>,
    replies: u64,
    likes: u64,
    is_watchlist: bool,
) -> String {
    let window_note = match age_secs {
        Some(age) if age <= 7200 && replies <= 45 => {
            "EARLY RISING WINDOW: thread is still young (<2h, low replies) — open with a punchy <=10-word observation or smart peer question that can anchor near the top."
        }
        Some(age) if age <= 14400 && replies <= 80 => {
            "OPEN WINDOW: conversation is active — bring a concrete contrast, missed edge case, or concise peer take."
        }
        _ if replies >= 120 => {
            "CROWDED THREAD: hundreds of replies exist — avoid generic echoes; take a sharper angle or crisp counter-mechanism."
        }
        _ => "Bring an immediately clear angle on line 1.",
    };
    let watch_note = if is_watchlist {
        " WATCHLIST CREATOR: match their level as a serious builder — aim for a mutual reply (~28.25x weight)."
    } else {
        ""
    };
    let tone_note = if tone.trim().eq_ignore_ascii_case("question") {
        " Ask 1 crisp specific question under 15 words about an edge case in their claim."
    } else {
        ""
    };
    format!(
        "REPLY OPTIMIZATION (@benmathew Mutual-Reply 28.25x + @VibeMarketer_ 0.25s + L79 Early Window): Post currently shows {likes} likes, {replies} replies. {window_note}{watch_note}{tone_note} Rules: punchy line 1, name exact mechanism or trade-off from their post, high energy, zero sycophancy ('great post', 'so true'), zero invented numbers, zero [brackets], zero hashtags."
    )
}

/// Early reply-window classification and opportunity score for viral X posts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReplyWindowInfo {
    pub score: f64,
    pub badge: &'static str,
    pub is_early: bool,
    pub is_watchlist: bool,
    pub age_secs: Option<i64>,
    pub outlier_multiple: Option<f64>,
}

/// Evaluate how favorable a post's reply window currently is (`@ryangrowthh` / Growth Archive).
pub fn reply_window_multiplier(age_secs: Option<i64>, replies: u64) -> (f64, &'static str, bool) {
    match age_secs {
        Some(age) if age <= 3600 && replies <= 20 => (1.55, "PRIME WINDOW", true),
        Some(age) if age <= 7200 && replies <= 45 => (1.35, "EARLY WINDOW", true),
        Some(age) if age <= 14400 && replies <= 80 => (1.12, "OPEN WINDOW", true),
        _ if replies >= 200 => (0.55, "CROWDED", false),
        _ if replies >= 100 => (0.75, "BUSY", false),
        Some(age) if age <= 21600 => (1.0, "ACTIVE", true),
        _ => (0.85, "OLDER", false),
    }
}

/// Weighted engagement emphasizing reposts & replies (DM/Quote/Reply class ~7.06x)
/// over passive likes (`@benmathew` Dec 2026 signal ratios).
pub fn reply_weighted_engagement(post: &SourcePost) -> f64 {
    post.likes as f64
        + post.reposts as f64 * 3.0
        + post.replies as f64 * 2.0
        + post.views as f64 / 150.0
}

pub fn post_age_secs(post: &SourcePost, now_unix: i64) -> Option<i64> {
    let created = crate::time::parse_created_at(post.created_at.as_deref()?)?;
    let age = now_unix - created;
    (age >= 0).then_some(age)
}

pub fn matches_watchlist(author: &str, watchlist_handles: &[String]) -> bool {
    let target = author.trim().trim_start_matches('@');
    if target.is_empty() {
        return false;
    }
    watchlist_handles.iter().any(|h| {
        h.trim()
            .trim_start_matches('@')
            .eq_ignore_ascii_case(target)
    })
}

/// Compute an honest, transparent reply-opportunity score combining velocity,
/// freshness, early reply window, watchlist match, and optional outlier ratio.
pub fn reply_opportunity_score(
    post: &SourcePost,
    now_unix: i64,
    is_watchlist: bool,
    baseline_likes: Option<u64>,
) -> ReplyWindowInfo {
    let age_secs = post_age_secs(post, now_unix);
    let engagement = reply_weighted_engagement(post);
    let (velocity, freshness) = match age_secs {
        Some(age) => {
            let hours = (age as f64 / 3600.0).max(1.0 / 60.0);
            let decay = (2.0 / (hours + 1.0)).clamp(0.18, 1.35);
            (engagement / hours, decay)
        }
        None => (engagement * 0.25, 0.55),
    };
    let (win_mult, badge, is_early) = reply_window_multiplier(age_secs, post.replies);
    let watch_mult = if is_watchlist { 1.35 } else { 1.0 };
    let outlier_multiple = baseline_likes
        .filter(|b| *b >= 10)
        .map(|b| post.likes as f64 / b as f64);
    let outlier_mult = match outlier_multiple {
        Some(m) if m >= 3.0 => 1.30,
        Some(m) if m >= 2.0 => 1.15,
        _ => 1.0,
    };
    let score = velocity * freshness * win_mult * watch_mult * outlier_mult;
    ReplyWindowInfo {
        score,
        badge,
        is_early,
        is_watchlist,
        age_secs,
        outlier_multiple,
    }
}

/// Rank topic posts for reply opportunity while keeping stable order on equal scores.
pub fn rank_posts_for_replies(
    mut posts: Vec<SourcePost>,
    now_unix: i64,
    watchlist_handles: &[String],
    cap: Option<usize>,
) -> Vec<SourcePost> {
    posts.sort_by(|a, b| {
        let wa = matches_watchlist(&a.author, watchlist_handles);
        let wb = matches_watchlist(&b.author, watchlist_handles);
        let sa = reply_opportunity_score(a, now_unix, wa, None).score;
        let sb = reply_opportunity_score(b, now_unix, wb, None).score;
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });
    if let Some(limit) = cap {
        posts.truncate(limit);
    }
    posts
}

/// Return sorted post IDs by reply opportunity for column UI rendering.
pub fn sort_ids_for_replies(
    posts: &[&SourcePost],
    now_unix: i64,
    watchlist_handles: &[String],
) -> Vec<String> {
    let mut rows: Vec<(String, f64)> = posts
        .iter()
        .map(|post| {
            let watch = matches_watchlist(&post.author, watchlist_handles);
            let score = reply_opportunity_score(post, now_unix, watch, None).score;
            (post.id.clone(), score)
        })
        .collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    rows.into_iter().map(|(id, _)| id).collect()
}

pub fn format_short_age(age_secs: i64) -> String {
    if age_secs < 60 {
        format!("{age_secs}s")
    } else if age_secs < 3600 {
        format!("{}m", age_secs / 60)
    } else {
        format!("{}h", age_secs / 3600)
    }
}

/// Concise, honest opportunity badge for Reply Feed cards & Today rows.
pub fn card_opportunity_badge(
    post: &SourcePost,
    now_unix: i64,
    watchlist_handles: &[String],
) -> Option<String> {
    let is_watch = matches_watchlist(&post.author, watchlist_handles);
    let info = reply_opportunity_score(post, now_unix, is_watch, None);
    if info.score <= 0.0 && !is_watch {
        return None;
    }
    let mut parts = Vec::new();
    if is_watch {
        parts.push("WATCHLIST".to_string());
    }
    if info.is_early || post.replies >= 100 {
        parts.push(info.badge.to_string());
    }
    if let Some(age) = info.age_secs {
        parts.push(format_short_age(age));
    }
    if post.replies > 0 {
        parts.push(format!("{}r", post.replies));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_post(id: &str, author: &str, mins_ago: i64, likes: u64, replies: u64) -> SourcePost {
        let now = 1_700_000_000i64;
        let ts = now - mins_ago * 60;
        SourcePost {
            id: id.into(),
            author: author.into(),
            text: "Testing viral reply opportunity ranking".into(),
            created_at: Some(ts.to_string()),
            url: format!("https://x.com/{author}/status/{id}"),
            source_url: String::new(),
            likes,
            reposts: likes / 5,
            views: likes * 50,
            replies,
            author_name: author.into(),
            media: Vec::new(),
            media_items: Vec::new(),
            quoted: None,
            verified: false,
            lang: "en".into(),
            in_reply_to: None,
            reposted_by: None,
        }
    }

    #[test]
    fn stanley_catalog_covers_all_three_buckets_and_cycles() {
        assert!(!stanley_for_bucket(FormatBucket::GetSaved).is_empty());
        assert!(!stanley_for_bucket(FormatBucket::StartConversation).is_empty());
        assert!(!stanley_for_bucket(FormatBucket::Spread).is_empty());

        let three = recommend_three_formats("AI agents");
        assert_eq!(three[0].bucket, FormatBucket::GetSaved);
        assert_eq!(three[1].bucket, FormatBucket::StartConversation);
        assert_eq!(three[2].bucket, FormatBucket::Spread);

        let first = cycle_stanley_format(FormatBucket::GetSaved, None, 1);
        assert_eq!(first, Some(5));
        let wrapped = cycle_stanley_format(FormatBucket::GetSaved, first, -1);
        assert_eq!(wrapped, None);
    }

    #[test]
    fn original_post_rules_enforce_museum_principles_and_no_placeholders() {
        let prompt = original_post_rules_block(
            FormatBucket::StartConversation,
            Some(58),
            "Question",
            true,
            true,
            "ai",
        );
        assert!(prompt.contains("@benmathew"));
        assert!(prompt.contains("@VibeMarketer_"));
        assert!(prompt.contains("L92 #58"));
        assert!(prompt.contains("Data -> Context -> Tension -> Insight -> Action"));
        assert!(prompt.contains("NEVER emit [placeholder] brackets"));
        assert!(prompt.contains("Conversation pull"));
    }

    #[test]
    fn early_rising_post_beats_stale_crowded_post_for_replies() {
        let now = 1_700_000_000i64;
        let fresh_rising = sample_post("fresh", "alice", 20, 120, 8);
        let stale_crowded = sample_post("old", "bob", 600, 900, 320);
        let watch_rising = sample_post("watch", "karpathy", 25, 110, 9);

        let ranked = rank_posts_for_replies(
            vec![stale_crowded, fresh_rising, watch_rising.clone()],
            now,
            &["@Karpathy".into()],
            None,
        );
        assert_eq!(ranked[0].id, "watch");
        assert_eq!(ranked[1].id, "fresh");
        assert_eq!(ranked[2].id, "old");

        let badge = card_opportunity_badge(&watch_rising, now, &["karpathy".into()]).unwrap();
        assert!(badge.contains("WATCHLIST"));
        assert!(badge.contains("PRIME WINDOW"));
    }
}
