//! Attention principles from @VibeMarketer_'s Dec 1, 2026 sheet.
//!
//! The study numbers live on the study cards and stay labeled as study
//! findings. A cue read from a draft never turns those numbers into the
//! user's likes, clicks, or shares. Nothing here posts.

pub const SOURCE_LABEL: &str = "@VibeMarketer_ reference principles, Dec 1 2026. Study numbers are from the cited papers, not from your account.";

pub const SOURCE_URL: &str = "https://x.com/VibeMarketer_/status/2127767442130944446";

/// First line at or under this many words can be taken in at a glance.
/// The 0.25 second finding stays on study 1. This cutoff is only a drafting cue.
pub const BLINK_WORDS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttentionStudy {
    pub index: u8,
    pub title: &'static str,
    pub citation: &'static str,
    pub finding: &'static str,
    pub action: &'static str,
}

pub const STUDIES: &[AttentionStudy] = &[
    AttentionStudy {
        index: 1,
        title: "You get a quarter of a second",
        citation: "Fors Marsh for Facebook and Twitter, 2016",
        finding: "Study finding: people remembered mobile-feed posts after about 0.25 seconds. The sheet says the average post was seen for about 1.7 seconds.",
        action: "Make the first line, and the image, make sense in one blink.",
    },
    AttentionStudy {
        index: 2,
        title: "Put a face in it",
        citation: "Bakhshi et al., 2014, 1.1 million photos",
        finding: "Study finding: Instagram photos with a human face drew more likes and comments in that paper, after follower count was accounted for.",
        action: "Put a face in the visual, even a small one in the corner.",
    },
    AttentionStudy {
        index: 3,
        title: "People look where the face looks",
        citation: "Sajjacholapunt and Ball, 2014, eye-tracking",
        finding: "Study finding: a face looking sideways pulled attention toward the text and the product. A face staring at the camera held attention on the face.",
        action: "Turn the person in the image toward the headline.",
    },
    AttentionStudy {
        index: 4,
        title: "Bad news wins",
        citation: "Robertson et al., Nature Human Behaviour, 2023",
        finding: "Study finding: across that paper's headlines, each extra negative word was associated with more clicks, and positive words with fewer.",
        action: "Lead with the problem.",
    },
    AttentionStudy {
        index: 5,
        title: "Name a common enemy",
        citation: "Rathje et al., PNAS, 2021, 2.7 million posts",
        finding: "Study finding: posts about the other side were shared more often in that paper. People share to show which side they are on.",
        action: "Name a practice you stand against, not a person.",
    },
    AttentionStudy {
        index: 6,
        title: "Make them feel something loud",
        citation: "Berger and Milkman, Wharton, 2012",
        finding: "Study finding: New York Times pieces that sparked high-energy feelings were shared more. Pieces that made people sad were shared less.",
        action: "Aim for wow or unfair. A flat line gets scrolled.",
    },
    AttentionStudy {
        index: 7,
        title: "Weird numbers stop the scroll",
        citation: "Santos, Leve and Pratkanis, 1994",
        finding: "Study finding: people gave more often when asked for an odd amount than for a round one. The sheet's examples are the sheet's, not yours.",
        action: "Use an exact figure you can stand behind. Leave it out if you would have to invent it.",
    },
    AttentionStudy {
        index: 8,
        title: "Repeat yourself",
        citation: "Fazio et al., Vanderbilt and Duke, 2015",
        finding: "Study finding: statements felt more true after people had seen them before, even when they knew the right answer.",
        action: "Say the one idea again, on purpose. Repetition is not a metric.",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookFrame {
    pub name: &'static str,
    pub study: u8,
    /// A blank the person fills. No sample dollar amount and no sample count.
    pub frame: &'static str,
}

pub const HOOK_FRAMES: &[HookFrame] = &[
    HookFrame {
        name: "One blink",
        study: 1,
        frame: "____. (one line a stranger gets in a blink)",
    },
    HookFrame {
        name: "The mistake",
        study: 4,
        frame: "The mistake: ____.",
    },
    HookFrame {
        name: "Against",
        study: 5,
        frame: "I am against ____. (a practice, not a person)",
    },
    HookFrame {
        name: "Unfair",
        study: 6,
        frame: "The unfair part: ____.",
    },
    HookFrame {
        name: "Exact figure",
        study: 7,
        frame: "____. (an exact figure you can stand behind)",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionCue {
    pub study: u8,
    pub hit: bool,
    /// Shown next to the draft. Must not repeat a study percentage as if it
    /// were this account's result.
    pub line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numbers {
    None,
    OnlyRound,
    Specific,
}

pub fn attention_cues(text: &str, image_brief: &str) -> Vec<AttentionCue> {
    let first = first_line(text);
    let brief = image_brief.to_ascii_lowercase();
    let body = text.to_ascii_lowercase();
    let mut cues = Vec::with_capacity(7);
    let words = first.split_whitespace().count();
    if first.is_empty() {
        cues.push(miss(
            1,
            "First line is empty. One blink needs a line that already makes sense.",
        ));
    } else if words <= BLINK_WORDS {
        cues.push(hit(
            1,
            format!("First line is {words} words. Short enough to catch in one blink."),
        ));
    } else {
        cues.push(miss(
            1,
            format!("First line is {words} words. Cut it until one blink is enough."),
        ));
    }
    let face = brief_has_face(&brief);
    if image_brief.trim().is_empty() {
        cues.push(miss(
            2,
            "Image line is empty. A face is a reference cue, not a like count.",
        ));
    } else if face {
        cues.push(hit(2, "Image line names a face."));
    } else {
        cues.push(miss(2, "Image line does not mention a face."));
    }
    if face && brief_looks_at_words(&brief) {
        cues.push(hit(3, "The face is turned toward the words."));
    } else if face {
        cues.push(miss(
            3,
            "A face is named. Point it at the headline so the eye moves to the words.",
        ));
    } else {
        cues.push(miss(3, "No face to aim at the headline yet."));
    }
    if leads_with_problem(first) {
        cues.push(hit(4, "The first line leads with a problem."));
    } else {
        cues.push(miss(4, "The first line does not lead with a problem."));
    }
    if stands_against_a_practice(&body) {
        cues.push(hit(5, "The draft names a practice it stands against."));
    } else {
        cues.push(miss(5, "Name a practice you stand against, not a person."));
    }
    cues.push(energy_cue(&body));
    cues.push(number_cue(text));
    cues
}

pub fn repetition_note() -> &'static str {
    "Repetition is not scored from one draft. Say the one idea again on purpose. Familiar is not a metric."
}

pub fn cues_covered(cues: &[AttentionCue]) -> (usize, usize) {
    let hit = cues.iter().filter(|cue| cue.hit).count();
    (hit, cues.len())
}

pub fn image_attention_line(image_brief: &str) -> String {
    let brief = image_brief.to_ascii_lowercase();
    if image_brief.trim().is_empty() {
        "Reference cue, not a result: a face, even small, turned toward the headline.".into()
    } else if brief_has_face(&brief) && brief_looks_at_words(&brief) {
        "Image line names a face turned toward the words. Reference cue, not a result.".into()
    } else if brief_has_face(&brief) {
        "Image line names a face. Point it at the headline. Reference cue, not a result.".into()
    } else {
        "Image line has no face yet. Reference cue, not a result.".into()
    }
}

fn hit(study: u8, line: impl Into<String>) -> AttentionCue {
    AttentionCue {
        study,
        hit: true,
        line: line.into(),
    }
}

fn miss(study: u8, line: impl Into<String>) -> AttentionCue {
    AttentionCue {
        study,
        hit: false,
        line: line.into(),
    }
}

fn first_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

fn brief_has_face(brief: &str) -> bool {
    ["face", "person", "portrait", "selfie", "headshot"]
        .iter()
        .any(|word| brief.contains(word))
}

fn brief_looks_at_words(brief: &str) -> bool {
    ["look", "gaze", "toward", "headline", "at the"]
        .iter()
        .any(|word| brief.contains(word))
}

fn leads_with_problem(first: &str) -> bool {
    let lower = first.to_ascii_lowercase();
    [
        "mistake", "wrong", "fail", "kill", "broken", "waste", "problem", "error", "stop",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn stands_against_a_practice(body: &str) -> bool {
    body.contains("against ") || body.contains("instead of") || body.contains("not another")
}

fn energy_cue(body: &str) -> AttentionCue {
    const HIGH: &[&str] = &[
        "wow", "unfair", "awe", "angry", "anger", "outrage", "wild", "shock", "anxious", "anxiety",
        "stunning", "furious",
    ];
    const SAD: &[&str] = &[
        "sad",
        "sadness",
        "depressing",
        "hopeless",
        "miserable",
        "grief",
    ];
    let high = HIGH.iter().any(|word| contains_word(body, word));
    let sad = SAD.iter().any(|word| contains_word(body, word));
    if high {
        hit(
            6,
            "A high-energy word is in the draft (wow, unfair, anger, awe).",
        )
    } else if sad {
        miss(
            6,
            "The draft leans sad. The 2012 study found sadness traveled less than awe or anger. This is not your share count.",
        )
    } else {
        miss(
            6,
            "No high-energy word yet. Wow or unfair, not a flat line.",
        )
    }
}

fn contains_word(text: &str, word: &str) -> bool {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .any(|token| token == word)
}

fn number_cue(text: &str) -> AttentionCue {
    match classify_numbers(text) {
        Numbers::Specific => hit(
            7,
            "An exact figure is in the draft. Only keep it if you can stand behind it.",
        ),
        Numbers::OnlyRound => miss(
            7,
            "The only figures are round. An odd, exact number you really have is harder to skip.",
        ),
        Numbers::None => miss(
            7,
            "No exact figure yet. Leave it out rather than invent one.",
        ),
    }
}

fn classify_numbers(text: &str) -> Numbers {
    let lower = text.to_ascii_lowercase();
    let mut saw_round = ["quarter", "half", "dozen"]
        .iter()
        .any(|word| contains_word(&lower, word));
    let mut saw_specific = false;
    let bytes = lower.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit() {
            let start = index;
            while index < bytes.len()
                && (bytes[index].is_ascii_digit()
                    || (matches!(bytes[index], b',' | b'.')
                        && index + 1 < bytes.len()
                        && bytes[index + 1].is_ascii_digit()))
            {
                index += 1;
            }
            let token = &lower[start..index];
            match classify_token(token) {
                Numbers::Specific => saw_specific = true,
                Numbers::OnlyRound => saw_round = true,
                Numbers::None => {}
            }
        } else {
            index += 1;
        }
    }
    if saw_specific {
        Numbers::Specific
    } else if saw_round {
        Numbers::OnlyRound
    } else {
        Numbers::None
    }
}

fn classify_token(token: &str) -> Numbers {
    let cleaned: String = token.chars().filter(|ch| *ch != ',').collect();
    if cleaned.contains('.') {
        let Ok(value) = cleaned.parse::<f64>() else {
            return Numbers::None;
        };
        if !value.is_finite() {
            return Numbers::None;
        }
        let frac = cleaned.split('.').nth(1).unwrap_or("");
        if frac.is_empty()
            || frac.chars().all(|ch| ch == '0')
            || frac == "5"
            || frac == "25"
            || frac == "50"
        {
            Numbers::OnlyRound
        } else {
            Numbers::Specific
        }
    } else {
        let Ok(value) = cleaned.parse::<u64>() else {
            return Numbers::None;
        };
        if (1900..=2099).contains(&value) {
            Numbers::None
        } else if value == 0 || value % 10 == 0 || matches!(value, 5 | 12 | 24 | 25 | 50 | 60) {
            Numbers::OnlyRound
        } else {
            Numbers::Specific
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_studies_keep_their_citations_and_the_source_label() {
        assert_eq!(STUDIES.len(), 8);
        assert_eq!(STUDIES[0].index, 1);
        assert_eq!(STUDIES[7].index, 8);
        assert!(SOURCE_LABEL.contains("@VibeMarketer_"));
        assert!(SOURCE_LABEL.contains("not from your account"));
        assert!(SOURCE_URL.contains("2127767442130944446"));
        assert!(STUDIES[1].finding.contains("likes"));
        assert!(STUDIES[3].action.contains("problem"));
        assert!(STUDIES[4].action.contains("not a person"));
        assert!(STUDIES[6].action.contains("invent"));
        for study in STUDIES {
            assert!(!study.citation.is_empty());
            assert!(!study.finding.is_empty());
            assert!(!study.action.is_empty());
        }
    }

    #[test]
    fn cue_lines_do_not_borrow_study_percentages_as_the_users_results() {
        let cues = attention_cues(
            "The mistake killing the calm draft.\nI am against bloated funnels. The unfair part is the wait. I spent $4,312.",
            "face looking toward the headline",
        );
        let blob = cues
            .iter()
            .map(|cue| cue.line.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for banned in [
            "+38%",
            "+32%",
            "2.3%",
            "2x shares",
            "+67%",
            "1.7 seconds",
            "0.25",
        ] {
            assert!(!blob.contains(banned), "{banned} leaked into a cue: {blob}");
        }
        assert!(cues.iter().all(|cue| cue.hit), "{cues:?}");
        assert_eq!(cues_covered(&cues), (7, 7));
        assert!(repetition_note().contains("not a metric"));
    }

    #[test]
    fn an_empty_draft_misses_without_inventing_a_number() {
        let cues = attention_cues("", "");
        assert!(cues.iter().all(|cue| !cue.hit));
        let number = cues.iter().find(|cue| cue.study == 7).unwrap();
        assert!(number.line.contains("invent") || number.line.contains("Leave it out"));
        assert!(image_attention_line("").contains("not a result"));
    }

    #[test]
    fn round_figures_and_years_are_not_treated_as_an_exact_amount() {
        let round = attention_cues("About 100 people, a quarter of the list.", "diagram");
        assert!(!round.iter().find(|cue| cue.study == 7).unwrap().hit);
        let year = attention_cues("In 2016 the feed changed.", "diagram");
        assert!(
            year.iter()
                .find(|cue| cue.study == 7)
                .unwrap()
                .line
                .contains("Leave it out")
        );
        let exact = attention_cues("In 2016 I spent $17 on the test.", "diagram");
        assert!(exact.iter().find(|cue| cue.study == 7).unwrap().hit);
    }

    #[test]
    fn sadness_is_called_out_and_a_face_without_a_gaze_is_only_half_done() {
        let sad = attention_cues("A sad, hopeless week.", "a portrait");
        assert!(!sad.iter().find(|cue| cue.study == 6).unwrap().hit);
        assert!(
            sad.iter()
                .find(|cue| cue.study == 6)
                .unwrap()
                .line
                .contains("not your share count")
        );
        assert!(sad.iter().find(|cue| cue.study == 2).unwrap().hit);
        assert!(!sad.iter().find(|cue| cue.study == 3).unwrap().hit);
        let aimed = image_attention_line("small face looking at the headline");
        assert!(aimed.contains("turned toward"));
        assert!(aimed.contains("not a result"));
    }

    #[test]
    fn hook_frames_are_blanks_and_name_their_study() {
        assert_eq!(HOOK_FRAMES.len(), 5);
        for frame in HOOK_FRAMES {
            assert!(frame.frame.contains("____"));
            assert!(STUDIES.iter().any(|study| study.index == frame.study));
            assert!(!frame.frame.chars().any(|ch| ch == '$'));
            assert!(!frame.frame.chars().any(|ch| ch.is_ascii_digit()));
        }
    }
}
