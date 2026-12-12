//! @benmathew's Dec 1, 2026 X signal-weight table.
//!
//! These numbers are a published reference. They are not a reading from the
//! signed-in account, and nothing here posts or replies.

/// Where the table came from. Keep this next to every rendering of the numbers.
pub const SOURCE_LABEL: &str =
    "@benmathew reference weights, Dec 1 2026. Not a reading from your account.";

pub const SOURCE_URL: &str = "https://x.com/benmathew/status/2127869969627336994";

/// A reply younger than this is treated as instantaneous. The cutoff is a
/// guardrail, not one of the reference weights. Unknown age never trips it.
pub const INSTANT_REPLY_UNDER_SECS: i64 = 20;

pub const PRE_POST_QUESTIONS: [&str; 4] = [
    "Worth copying or DMing to someone?",
    "Sparks a real reply or quote?",
    "Original info, research, or a guide, rather than noise?",
    "Would a mutual actually engage?",
];

pub const VIDEO_NOTES: [&str; 4] = [
    "Vertical 9:16.",
    "15 to 60 seconds: a demo, a breakdown, or a case study.",
    "The opening hook is the first 1 or 2 seconds.",
    "Square and horizontal still belong in the normal feed.",
];

/// Thousandths, so 28.25 is 28250 and -0.028 is -28. Display strings are the
/// source of truth for what we show; the integer is only for ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefSignal {
    pub name: &'static str,
    pub display: &'static str,
    pub milli: i64,
    pub penalty: bool,
}

pub const POSITIVE: &[RefSignal] = &[
    RefSignal {
        name: "Copy link",
        display: "28.25",
        milli: 28_250,
        penalty: false,
    },
    RefSignal {
        name: "Mutual follower reply",
        display: "28.25",
        milli: 28_250,
        penalty: false,
    },
    RefSignal {
        name: "Reply",
        display: "7.06",
        milli: 7_060,
        penalty: false,
    },
    RefSignal {
        name: "Quote",
        display: "7.06",
        milli: 7_060,
        penalty: false,
    },
    RefSignal {
        name: "DM share",
        display: "7.06",
        milli: 7_060,
        penalty: false,
    },
    RefSignal {
        name: "Follow",
        display: "5.65",
        milli: 5_650,
        penalty: false,
    },
    RefSignal {
        name: "General share",
        display: "2.99",
        milli: 2_990,
        penalty: false,
    },
    RefSignal {
        name: "Repost",
        display: "1.41",
        milli: 1_410,
        penalty: false,
    },
    RefSignal {
        name: "Like",
        display: "1.0",
        milli: 1_000,
        penalty: false,
    },
    RefSignal {
        name: "Post click",
        display: "0.39",
        milli: 390,
        penalty: false,
    },
    RefSignal {
        name: "External link click",
        display: "0.28",
        milli: 280,
        penalty: false,
    },
];

pub const PENALTIES: &[RefSignal] = &[
    RefSignal {
        name: "Report",
        display: "-330.51",
        milli: -330_510,
        penalty: true,
    },
    RefSignal {
        name: "Mute",
        display: "-83.05",
        milli: -83_050,
        penalty: true,
    },
    RefSignal {
        name: "Not interested",
        display: "-74.96",
        milli: -74_960,
        penalty: true,
    },
    RefSignal {
        name: "Block",
        display: "-44.07",
        milli: -44_070,
        penalty: true,
    },
    RefSignal {
        name: "Not dwelled",
        display: "-0.028",
        milli: -28,
        penalty: true,
    },
];

const LIKE_MILLI: i64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftSurface {
    Post,
    Reply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardKind {
    Bait,
    LowEffort,
    SpamRisk,
    InstantReply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardFlag {
    pub kind: GuardKind,
    pub line: &'static str,
}

/// How many times a like the reference weight is, from the integers, so the
/// sentence cannot drift from the table.
pub fn times_a_like(milli: i64) -> Option<String> {
    if milli <= 0 {
        return None;
    }
    let whole = milli / LIKE_MILLI;
    let frac = milli % LIKE_MILLI;
    let text = if frac == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{frac:03}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    Some(text)
}

pub fn like_gap_line() -> String {
    let copy = times_a_like(28_250).unwrap_or_default();
    let reply = times_a_like(7_060).unwrap_or_default();
    format!(
        "On this reference table a like is 1.0. A copy link or a mutual-follower reply is 28.25, which is {copy} times a like. A reply, a quote, or a DM share is 7.06, which is {reply} times a like. A like barely moves the table. Report, mute, not interested, and block are the large penalties. {SOURCE_LABEL}"
    )
}

pub fn mutual_reply_line() -> String {
    "If they follow you back, a real reply sits at the 28.25 reference weight, the same slot as a copy link. If you do not know they follow you back, do not assume it. Add a number you actually have, a counter-angle, or a specific example so the reply can turn into a thread. A one-liner does not. This is not a reading from your account.".into()
}

pub fn signal_rows() -> Vec<String> {
    let mut lines = vec![SOURCE_LABEL.to_string(), SOURCE_URL.to_string()];
    lines.push("Positive reference weights:".into());
    for signal in POSITIVE {
        lines.push(format!("{} {}", signal.name, signal.display));
    }
    lines.push("Penalty reference weights:".into());
    for signal in PENALTIES {
        lines.push(format!("{} {}", signal.name, signal.display));
    }
    lines.push(like_gap_line());
    lines
}

pub fn looks_like_video(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".mp4", ".mov", ".webm", ".m4v"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

const BAIT: &[&str] = &[
    "like if you agree",
    "like if ",
    "like and share",
    "like this if",
    "rt if",
    "repost if",
    "share if you",
    "tag a friend",
    "tag someone",
    "follow for more",
    "smash that",
    "drop a like",
    "comment yes",
    "type yes if",
];

const LOW_EFFORT: &[&str] = &[
    "nice",
    "gm",
    "gn",
    "good morning",
    "good night",
    "this",
    "so true",
    "facts",
    "love this",
    "great post",
    "amazing",
    "well said",
    "100",
    "agreed",
    "lol",
    "lmao",
    "fire",
    "goated",
    "based",
    "wow",
    "cool",
    "congrats",
    "congratulations",
    "nice one",
    "well done",
    "love it",
    "so good",
    "this is it",
];

fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|ch: char| !ch.is_ascii_alphanumeric())
        .to_ascii_lowercase()
}

pub fn guardrail_flags(text: &str, age_secs: Option<i64>, surface: DraftSurface) -> Vec<GuardFlag> {
    let mut flags = Vec::new();
    let raw = text.trim();
    if raw.is_empty() {
        return flags;
    }
    let lower = raw.to_ascii_lowercase();
    if BAIT.iter().any(|phrase| lower.contains(phrase)) {
        flags.push(GuardFlag {
            kind: GuardKind::Bait,
            line: "Engagement bait. \"Like if you agree\" style lines ask for the 1.0 signal and can read as spam. Non-blocking.",
        });
    }
    if surface == DraftSurface::Reply {
        let flat = normalized(raw);
        if LOW_EFFORT.contains(&flat.as_str()) {
            flags.push(GuardFlag {
                kind: GuardKind::LowEffort,
                line: "Generic reply. A one-word \"nice\" or \"gm\" does not carry the reply weight. Add a real detail. Non-blocking.",
            });
        }
    }
    let links = lower.matches("http://").count() + lower.matches("https://").count();
    let hashes = lower
        .split_whitespace()
        .filter(|word| word.starts_with('#') && word.chars().count() > 1)
        .count();
    if links >= 3
        || hashes >= 4
        || lower.contains("follow me")
        || lower.contains("follow for")
        || lower.contains("link in bio")
        || lower.contains("check my bio")
        || lower.contains("free followers")
    {
        flags.push(GuardFlag {
            kind: GuardKind::SpamRisk,
            line: "Spam pattern. Follow-for-follow, bio links, piles of tags, or several links are how posts pick up mutes and reports. Those penalties dwarf a like. Non-blocking.",
        });
    }
    if surface == DraftSurface::Reply
        && let Some(age) = age_secs
        && (0..INSTANT_REPLY_UNDER_SECS).contains(&age)
    {
        flags.push(GuardFlag {
            kind: GuardKind::InstantReply,
            line: "Instant reply. This post is only seconds old. Replying the moment it appears can read as automated. Wait, then add something specific. Non-blocking.",
        });
    }
    flags
}

/// Extra coaching for a reply that is still a one-liner but not on the
/// generic list. Empty when the draft already has some substance.
pub fn reply_coaching(text: &str) -> Option<&'static str> {
    let raw = text.trim();
    if raw.is_empty() {
        return None;
    }
    let words = raw.split_whitespace().count();
    let has_digit = raw.chars().any(|ch| ch.is_ascii_digit());
    if words < 12 && !has_digit && !LOW_EFFORT.contains(&normalized(raw).as_str()) {
        Some(
            "Short reply. Add a number you actually have, a counter-angle, or one specific example if you want a thread instead of a one-liner.",
        )
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn milli_from_display(display: &str) -> i64 {
        let negative = display.starts_with('-');
        let body = display.trim_start_matches('-');
        let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
        let mut padded = frac.to_string();
        while padded.len() < 3 {
            padded.push('0');
        }
        let value = whole.parse::<i64>().unwrap() * 1000 + padded.parse::<i64>().unwrap();
        if negative { -value } else { value }
    }

    #[test]
    fn table_matches_the_dec_2026_reference_and_stays_labeled() {
        assert!(SOURCE_LABEL.contains("@benmathew"));
        assert!(SOURCE_LABEL.contains("Not a reading"));
        assert!(SOURCE_URL.contains("2127869969627336994"));
        assert_eq!(POSITIVE.len(), 11);
        assert_eq!(PENALTIES.len(), 5);
        for signal in POSITIVE.iter().chain(PENALTIES) {
            assert_eq!(
                signal.milli,
                milli_from_display(signal.display),
                "{}",
                signal.name
            );
        }
        assert!(
            POSITIVE
                .windows(2)
                .all(|pair| pair[0].milli >= pair[1].milli)
        );
        assert!(
            PENALTIES
                .windows(2)
                .all(|pair| pair[0].milli <= pair[1].milli)
        );
        assert_eq!(POSITIVE[0].display, "28.25");
        assert_eq!(POSITIVE[2].display, "7.06");
        assert_eq!(POSITIVE[8].name, "Like");
        assert_eq!(PENALTIES[0].display, "-330.51");
        assert_eq!(PENALTIES[4].display, "-0.028");
    }

    #[test]
    fn a_like_is_about_28_times_smaller_than_a_copy_link() {
        assert_eq!(times_a_like(28_250).as_deref(), Some("28.25"));
        assert_eq!(times_a_like(7_060).as_deref(), Some("7.06"));
        assert_eq!(times_a_like(1_000).as_deref(), Some("1"));
        assert_eq!(times_a_like(-330_510), None);
        let line = like_gap_line();
        assert!(line.contains("28.25 times a like"));
        assert!(line.contains("7.06 times a like"));
        assert!(line.contains("Not a reading from your account"));
        assert!(!line.contains("your views"));
    }

    #[test]
    fn reference_rows_are_not_a_measured_week() {
        let rows = signal_rows().join("\n");
        assert!(rows.contains("Positive reference weights"));
        assert!(rows.contains("Penalty reference weights"));
        assert!(!rows.contains("views yesterday"));
        assert!(!rows.contains("No reading yet"));
    }

    #[test]
    fn bait_and_spam_flag_without_blocking_a_real_draft() {
        let bait = guardrail_flags(
            "Like if you agree with this take.",
            None,
            DraftSurface::Post,
        );
        assert!(bait.iter().any(|flag| flag.kind == GuardKind::Bait));
        assert!(bait.iter().all(|flag| flag.line.contains("Non-blocking")));
        let real = guardrail_flags(
            "The 12 minute cut is the part I would copy. Here is the step that changed it.",
            None,
            DraftSurface::Post,
        );
        assert!(real.is_empty(), "{real:?}");
        let spam = guardrail_flags(
            "Follow me and check my bio for free followers",
            None,
            DraftSurface::Post,
        );
        assert!(spam.iter().any(|flag| flag.kind == GuardKind::SpamRisk));
    }

    #[test]
    fn generic_replies_flag_and_a_specific_short_reply_gets_coaching_instead() {
        let nice = guardrail_flags("Nice!", None, DraftSurface::Reply);
        assert!(nice.iter().any(|flag| flag.kind == GuardKind::LowEffort));
        assert!(
            guardrail_flags("Nice!", None, DraftSurface::Post)
                .iter()
                .all(|flag| flag.kind != GuardKind::LowEffort)
        );
        let specific = "The sponge trick";
        assert!(guardrail_flags(specific, None, DraftSurface::Reply).is_empty());
        assert!(
            reply_coaching(specific)
                .unwrap()
                .contains("specific example")
        );
        assert!(reply_coaching("The 12 minute cut is the one I would send.").is_none());
        assert!(mutual_reply_line().contains("28.25"));
        assert!(mutual_reply_line().contains("do not assume"));
    }

    #[test]
    fn instant_reply_needs_a_real_age_and_does_not_invent_one() {
        assert!(
            guardrail_flags(
                "Here is the counter-example from last Tuesday.",
                None,
                DraftSurface::Reply
            )
            .is_empty()
        );
        let fast = guardrail_flags(
            "Here is the counter-example from last Tuesday.",
            Some(5),
            DraftSurface::Reply,
        );
        assert!(fast.iter().any(|flag| flag.kind == GuardKind::InstantReply));
        let later = guardrail_flags(
            "Here is the counter-example from last Tuesday.",
            Some(90),
            DraftSurface::Reply,
        );
        assert!(
            later
                .iter()
                .all(|flag| flag.kind != GuardKind::InstantReply)
        );
        assert!(
            guardrail_flags("post", Some(2), DraftSurface::Post)
                .iter()
                .all(|flag| flag.kind != GuardKind::InstantReply)
        );
    }

    #[test]
    fn video_notes_name_the_frame_the_length_and_the_hook() {
        let notes = VIDEO_NOTES.join(" ");
        assert!(notes.contains("9:16"));
        assert!(notes.contains("15 to 60"));
        assert!(notes.contains("1 or 2 seconds"));
        assert!(notes.contains("Square and horizontal"));
        assert!(looks_like_video("clip.MP4"));
        assert!(!looks_like_video("frame.png"));
        assert_eq!(PRE_POST_QUESTIONS.len(), 4);
    }
}
