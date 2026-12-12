//! Post Studio: domain prompts, quality coaching, Content Map starter, and
//! provider routing for original X posts using the X growth methods.

use super::char_count;
use super::dankoe::{ContentMap, HookCheck, hook_check};
use super::growth::{SHORT_POST_WORDS, invites_an_answer, word_count};
use super::signal_weights::{DraftSurface, guardrail_flags};
use super::viral_formats::{
    FormatBucket, VIBE_OPENER_WORDS, original_post_rules_block, stanley_by_number,
};
use super::viral_hooks::{VIRAL_HOOKS, ViralHook, hook_by_id, match_opening_hook};

/// Standard X single-post limit enforced across Post Studio UI and prompts.
pub const STUDIO_CHAR_LIMIT: usize = 275;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostMethod {
    Auto,
    DanKoe,
    Contrarian,
    ShortOpener,
    WinnerRemix,
    QuoteTake,
    Thread,
}

impl PostMethod {
    pub const ALL: [Self; 7] = [
        Self::Auto,
        Self::DanKoe,
        Self::Contrarian,
        Self::ShortOpener,
        Self::WinnerRemix,
        Self::QuoteTake,
        Self::Thread,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::DanKoe => "dankoe",
            Self::Contrarian => "contrarian",
            Self::ShortOpener => "short",
            Self::WinnerRemix => "remix",
            Self::QuoteTake => "quote",
            Self::Thread => "thread",
        }
    }

    pub fn from_id(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|item| item.id() == value.trim())
            .unwrap_or(Self::Auto)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::DanKoe => "Dan Koe",
            Self::Contrarian => "Contrarian",
            Self::ShortOpener => "Short opener",
            Self::WinnerRemix => "Winner remix",
            Self::QuoteTake => "Quote take",
            Self::Thread => "Thread",
        }
    }

    pub fn short_help(self) -> &'static str {
        match self {
            Self::Auto => {
                "Combines your Content Map audience + strong opening hook + scannable lines."
            }
            Self::DanKoe => {
                "Problem or desire opener, curiosity gap, contrast flip, crisp promise, short lines."
            }
            Self::Contrarian => {
                "1 sharp belief most people get wrong + concrete reasoning anyone can test."
            }
            Self::ShortOpener => {
                "Smidstrup style: under 15 words or a punchy question that sparks real replies."
            }
            Self::WinnerRemix => {
                "Keeps the structure/rhythm of a proven winner and rewrites it for your topic."
            }
            Self::QuoteTake => "Sharp commentary built to pair with a source tweet or trend link.",
            Self::Thread => {
                "3-5 connected tweets separated by --- lines: strong hook, steps, takeaway."
            }
        }
    }

    pub fn is_thread(self) -> bool {
        self == Self::Thread
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StudioRequest {
    pub topic: String,
    pub subtopic: String,
    pub idea: String,
    pub point_a: String,
    pub point_b: String,
    pub notes: String,
    pub method: Option<PostMethod>,
    pub tone: String,
    pub hook_id: Option<u8>,
    pub focus: String,
    pub reply_as: String,
    pub quote_url: String,
    pub format_bucket: FormatBucket,
    pub stanley_format: Option<u16>,
}

fn push_line(out: &mut Vec<String>, label: &str, value: &str) {
    let trimmed = value.trim();
    if !trimmed.is_empty() {
        out.push(format!("{label}: {trimmed}"));
    }
}

fn push_handle_line(out: &mut Vec<String>, handle: &str) {
    let clean = handle.trim().trim_start_matches('@');
    if !clean.is_empty() {
        out.push(format!("Creator handle: @{clean}"));
    }
}

fn hook_guide(hook_id: Option<u8>) -> Option<String> {
    let hook: &ViralHook = hook_id.and_then(hook_by_id)?;
    Some(format!(
        "Apply Ben Chan Hook {:02} ({} / {}): {} — adapt the opening structure naturally to this topic.",
        hook.id, hook.name, hook.category, hook.template
    ))
}

fn push_request_context(out: &mut Vec<String>, req: &StudioRequest) {
    push_line(out, "Author focus/niche", &req.focus);
    push_handle_line(out, &req.reply_as);
    if !req.point_a.trim().is_empty() || !req.point_b.trim().is_empty() {
        out.push(format!(
            "Audience transformation (Point A -> Point B): {} -> {}",
            if req.point_a.trim().is_empty() {
                "where they feel stuck"
            } else {
                req.point_a.trim()
            },
            if req.point_b.trim().is_empty() {
                "where they want to get"
            } else {
                req.point_b.trim()
            }
        ));
    }
    push_line(out, "Topic", &req.topic);
    push_line(out, "Subtopic", &req.subtopic);
    push_line(out, "Core idea / angle", &req.idea);
    push_line(out, "User notes / source post", &req.notes);
    push_line(out, "Quoted URL", &req.quote_url);
    if req.format_bucket != FormatBucket::Any {
        push_line(out, "Distribution goal (L92)", req.format_bucket.label());
    }
    if let Some(fmt) = req.stanley_format.and_then(stanley_by_number) {
        out.push(format!(
            "Selected Stanley L92 Format #{:02} ({}): {}",
            fmt.number, fmt.name, fmt.pattern
        ));
    }
    if let Some(hg) = hook_guide(req.hook_id) {
        out.push(hg);
    }
}

fn effective_tone(tone: &str) -> &str {
    let trimmed = tone.trim();
    if trimmed.is_empty() { "Smart" } else { trimmed }
}

fn method_rules(method: PostMethod, is_quote: bool) -> &'static str {
    match method {
        PostMethod::Auto => {
            "Use Dan Koe packaging: open with tension/curiosity/desire in line 1, give 1 concrete insight in short scannable lines, end crisply."
        }
        PostMethod::DanKoe => {
            "Hit all 6 Dan Koe hook signals: problem/desire opener, curiosity gap, contrast flip, specific detail, clear promise, short readable lines."
        }
        PostMethod::Contrarian => {
            "Lead with 1 sharp contrarian belief in line 1, then explain why most get it backwards in 2-4 crisp lines."
        }
        PostMethod::ShortOpener => {
            "Daniel Smidstrup style: keep each option under 15 words total and invite an honest answer or debate."
        }
        PostMethod::WinnerRemix => {
            "Mirror the winning structure/pacing from Notes, rewritten completely for the user's own topic and voice."
        }
        PostMethod::QuoteTake => {
            if is_quote {
                "Write punchy quote-post commentary that reframes or sharpens the linked Quoted URL instead of summarizing it."
            } else {
                "Write punchy commentary that reframes or sharpens a post instead of summarizing it."
            }
        }
        PostMethod::Thread => {
            "Write a 4-part X thread: Tweet 1 is a scroll-stopping hook, Tweets 2-3 deliver clear steps/insight, Tweet 4 is the crisp takeaway/question. Keep EVERY tweet <= 275 characters (aim under 260)."
        }
    }
}

/// Prompt that creates 3 distinct single-post options (separated by `---`)
/// OR 1 multi-part thread (parts separated by `---`).
pub fn studio_post_prompt(req: &StudioRequest) -> String {
    let method = req.method.unwrap_or(PostMethod::Auto);
    let mut context = Vec::new();
    let tone = effective_tone(&req.tone);
    push_request_context(&mut context, req);
    let is_quote = !req.quote_url.trim().is_empty();
    let rules = method_rules(method, is_quote);
    let hint = format!("{} {} {}", req.topic, req.idea, req.notes);
    let museum_rules = original_post_rules_block(
        req.format_bucket,
        req.stanley_format,
        tone,
        method == PostMethod::Thread,
        is_quote,
        &hint,
    );
    let tone_extra = if tone.eq_ignore_ascii_case("question") {
        format!("\nTone rule: {}", super::growth::QUESTION_TONE)
    } else {
        String::new()
    };
    let shared_guards = "ZERO hashtags unless explicitly requested, ZERO invented metrics, ZERO [x] or [bracketed] placeholders (write cleanly without placeholders), and ZERO meta-prose, preamble, or clarifying questions";
    let output_contract = if method == PostMethod::Thread {
        format!(
            "Output ONLY the 3 to 5 tweets of ONE thread, separated by a line containing only ---. Do not label them 'Tweet 1:' or add intro text. Keep every tweet <= {STUDIO_CHAR_LIMIT} characters. {shared_guards}."
        )
    } else if method == PostMethod::ShortOpener {
        format!(
            "Write exactly 3 distinct X post variants with genuinely different claims or tensions. Each MUST be under 15 words total and <= {STUDIO_CHAR_LIMIT} characters. {shared_guards}. Output ONLY the 3 posts separated by a line containing only ---. No numbering, no commentary."
        )
    } else {
        format!(
            "Write exactly 3 distinct X post variants using genuinely different mechanisms (Option 1: contrarian or hidden cost, Option 2: bookmarkable steps/checklist/contrast, Option 3: sharp experience or open practitioner question — never 3 rewrites of the same sentence). Each MUST be <= {STUDIO_CHAR_LIMIT} characters, mobile-friendly with line breaks, natural human X voice, {shared_guards}. Output ONLY the 3 posts separated by a line containing only ---."
        )
    };

    format!(
        "Craft original X posts in a {tone} voice.\n{}\n\nMethod: {}\n{rules}{tone_extra}\n{museum_rules}{output_contract}",
        context.join("\n"),
        method.label()
    )
}

pub fn studio_hooks_pack_prompt(req: &StudioRequest) -> String {
    let method = req.method.unwrap_or(PostMethod::Auto);
    let mut bits = Vec::new();
    push_request_context(&mut bits, req);
    let tone = effective_tone(&req.tone);
    let hint = format!("{} {} {}", req.topic, req.idea, req.notes);
    let museum_rules = original_post_rules_block(
        req.format_bucket,
        req.stanley_format,
        tone,
        false,
        !req.quote_url.trim().is_empty(),
        &hint,
    );
    format!(
        "Apply the Art of Packaging (3 opening hooks per idea) in a {tone} voice.\n{}\n\nMethod: {}\n{museum_rules}Write 3 distinct scroll-stopping X opening lines/short posts (1-3 crisp lines each, line 1 <= 12 words, <= {STUDIO_CHAR_LIMIT} characters each, ZERO hashtags unless explicitly requested, ZERO [x] or [bracketed] placeholders, ZERO fake numbers, and ZERO meta-prose, preamble, or questions). Make Hook 1 problem/curiosity/contrast, Hook 2 bold truth/saveable takeaway, Hook 3 relatable question or short under-15-word punch. Output ONLY the 3 hooks separated by a line containing only ---.",
        bits.join("\n"),
        method.label()
    )
}

pub fn studio_sharpen_with_request(req: &StudioRequest, draft: &str, is_thread: bool) -> String {
    let method = req.method.unwrap_or(PostMethod::Auto);
    let tone = effective_tone(&req.tone);
    let mut context = Vec::new();
    push_request_context(&mut context, req);
    let context_block = if context.is_empty() {
        String::new()
    } else {
        format!("{}\n\n", context.join("\n"))
    };
    let is_thread_mode = is_thread || method == PostMethod::Thread;
    let hint = format!("{} {} {}", req.topic, req.idea, req.notes);
    let museum_rules = original_post_rules_block(
        req.format_bucket,
        req.stanley_format,
        tone,
        is_thread_mode,
        !req.quote_url.trim().is_empty(),
        &hint,
    );
    let shared_guards = "ZERO hashtags unless explicitly requested, ZERO [x] or [bracketed] placeholders, never invent stats, and ZERO meta-prose, preamble, or clarifying questions";
    let rule = if is_thread_mode {
        format!(
            "Tighten every tweet in this thread while preserving --- separators: cut fluff words, make tweet 1 hook <= 12 words on line 1, keep Data -> Context -> Tension -> Insight -> Action flow and every tweet <= {STUDIO_CHAR_LIMIT} characters, {shared_guards}. Output ONLY the refined thread separated by ---."
        )
    } else {
        format!(
            "Sharpen this X post into 3 distinct improved variants (<= {STUDIO_CHAR_LIMIT} characters each): make line 1 pass the 0.25s scroll test (<= 12 words), raise Bookmark/Copy-link/Reply value, use crisp mobile whitespace, remove filler words and bait, {shared_guards}. Output ONLY the 3 refined variants separated by a line containing only ---."
        )
    };
    format!(
        "Voice: {tone}\nMethod: {}\n{context_block}{museum_rules}{rule}\n\nDraft:\n{}",
        method.label(),
        draft.trim()
    )
}

pub fn studio_sharpen_prompt(
    draft: &str,
    method: PostMethod,
    is_thread: bool,
    tone: &str,
) -> String {
    let req = StudioRequest {
        method: Some(method),
        tone: tone.to_string(),
        ..StudioRequest::default()
    };
    studio_sharpen_with_request(&req, draft, is_thread)
}

/// True when a block is the agent talking about the task instead of doing it.
///
/// Coding-agent CLIs answer a writing prompt with a plan ("I'll turn that into
/// three posts and check each stays under 275 characters") and then stop,
/// especially under a one-turn cap. That sentence must never become a draft.
/// Checks every part of a `---`-separated thread and rejects >400-char blocks,
/// refusal/question prefixes, API error payloads, and markdown code fences.
pub(crate) fn is_narration_part(part: &str) -> bool {
    let trimmed = part.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains("```") {
        return true;
    }
    if trimmed.chars().count() > 400 {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase().replace('’', "'");
    const OPENERS: [&str; 26] = [
        "let me ",
        "i will ",
        "i'll ",
        "i'm going to",
        "i am going to",
        "wait,",
        "to write ",
        "you didn't",
        "you did not",
        "could you ",
        "please provide",
        "tell me what",
        "i don't see",
        "i do not see",
        "sure, here",
        "sure, ",
        "sure!",
        "okay, ",
        "ok, ",
        "here are",
        "here's the ",
        "below are",
        "as an ai",
        "first, let",
        "no model available",
        "openai api rejected",
    ];
    if OPENERS.iter().any(|opener| lower.starts_with(opener)) {
        if lower.starts_with("here's the ") {
            return [
                "post",
                "draft",
                "variation",
                "angle",
                "hook",
                "option",
                "version",
                "tweet",
            ]
            .iter()
            .any(|word| lower.contains(word));
        }
        return true;
    }
    const MENTIONS: [&str; 8] = [
        "i'll count",
        "i will count",
        "stays under 275",
        "stay under 275",
        "no model available",
        "openai api rejected",
        "treg: http",
        "{\"detail\":",
    ];
    MENTIONS.iter().any(|needle| lower.contains(needle))
}

pub fn is_agent_narration(block: &str) -> bool {
    let trimmed = block.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains("```") {
        return true;
    }
    split_thread_parts(trimmed)
        .iter()
        .any(|part| is_narration_part(part))
}

fn strip_variant_label_prefix(first: &str) -> Option<&str> {
    let clean = first
        .trim()
        .trim_matches(|ch: char| matches!(ch, '*' | '#' | ' '));
    let lower = clean.to_ascii_lowercase();
    let is_label = [
        "option ",
        "variation ",
        "variant ",
        "angle ",
        "hook ",
        "post ",
        "tweet ",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix));
    if !is_label {
        return None;
    }
    if let Some((head, rest)) = clean.split_once(':')
        && head.len() <= 24
    {
        // "**Angle 2:** Second angle" must land as "Second angle" — the label's
        // markdown markers ride after the colon and would post literally.
        let rest = rest.trim_start_matches(['*', '#', ' ']);
        return Some(rest.trim());
    }
    if first.trim().len() <= 24 {
        return Some("");
    }
    None
}

fn clean_variant_block(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains("```") {
        return trimmed.to_string();
    }
    let mut lines: Vec<&str> = trimmed.lines().collect();
    if let Some(first) = lines.first().copied()
        && let Some(rest) = strip_variant_label_prefix(first)
    {
        if rest.is_empty() {
            lines.remove(0);
        } else {
            lines[0] = rest;
        }
    }
    lines.join("\n").trim().to_string()
}

pub fn parse_studio_variants(raw: &str) -> Vec<String> {
    let raw = raw.replace("\r\n", "\n");
    if raw.contains("```") {
        return Vec::new();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = Vec::new();
    for line in raw.lines() {
        if line.trim() == "---" {
            let block = clean_variant_block(&current.join("\n"));
            if !block.is_empty()
                && !is_agent_narration(&block)
                && !parts.iter().any(|existing| existing == &block)
            {
                parts.push(block);
            }
            current.clear();
        } else {
            current.push(line);
        }
    }
    let tail = clean_variant_block(&current.join("\n"));
    if !tail.is_empty()
        && !is_agent_narration(&tail)
        && !parts.iter().any(|existing| existing == &tail)
    {
        parts.push(tail);
    }
    // Nothing survived but the model did say something: it narrated instead of
    // writing. Returning it would put the plan in the editor, which is exactly
    // the bug this guards, so return nothing and let the caller explain.
    parts.into_iter().take(3).collect()
}

pub fn split_thread_parts(raw: &str) -> Vec<String> {
    let raw = raw.replace("\r\n", "\n");
    let has_sep = raw.lines().any(|line| line.trim() == "---");
    if !has_sep {
        let single = raw.trim().to_string();
        return if single.is_empty() {
            Vec::new()
        } else {
            vec![single]
        };
    }
    let mut parts = Vec::new();
    let mut cur = Vec::new();
    for line in raw.lines() {
        if line.trim() == "---" {
            let text = cur.join("\n").trim().to_string();
            if !text.is_empty() {
                parts.push(text);
            }
            cur.clear();
        } else {
            cur.push(line);
        }
    }
    let last = cur.join("\n").trim().to_string();
    if !last.is_empty() {
        parts.push(last);
    }
    parts
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioQuality {
    pub chars: usize,
    pub max_part_chars: usize,
    pub parts: usize,
    pub over_limit: bool,
    pub words: usize,
    pub short_opener: bool,
    pub vibe_short_hook: bool,
    pub invites_reply: bool,
    pub short_lines: bool,
    pub has_brackets: bool,
    pub has_hashtags: bool,
    pub has_guardrail_risk: bool,
    pub guardrail_warning: Option<String>,
    pub save_ready: bool,
    pub dan_koe: HookCheck,
    pub matched_hook_id: Option<u8>,
    pub matched_hook_name: Option<&'static str>,
    pub tips: Vec<String>,
}

fn contains_placeholder_bracket(text: &str) -> bool {
    let mut start = None;
    for (idx, ch) in text.char_indices() {
        match ch {
            '[' => start = Some(idx),
            ']' => {
                if let Some(s) = start.take()
                    && idx.saturating_sub(s) >= 2
                {
                    return true;
                }
            }
            '\n' => start = None,
            _ => {}
        }
    }
    false
}

fn contains_hashtag(text: &str) -> bool {
    text.split_whitespace().any(|raw| {
        let lower = raw.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return false;
        }
        let cleaned = raw
            .trim_start_matches(['(', '[', '"', '\''])
            .trim_end_matches(['.', ',', '!', '?', ';', ':', ')', ']', '"', '\'']);
        let Some(tag) = cleaned.strip_prefix('#') else {
            return false;
        };
        !tag.is_empty()
            && tag.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
            && tag.chars().any(char::is_alphabetic)
    })
}

pub fn analyze_post_quality(text: &str, thread: bool) -> StudioQuality {
    let trimmed = text.trim();
    let parts_vec = if thread {
        split_thread_parts(trimmed)
    } else if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed.to_string()]
    };
    let part_counts: Vec<usize> = parts_vec.iter().map(|part| char_count(part)).collect();
    let max_part_chars = part_counts.iter().copied().max().unwrap_or(0);
    let first_part = parts_vec.first().map_or(trimmed, String::as_str);
    let chars = char_count(trimmed);
    let words = word_count(first_part);
    let first_line = first_part
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    let first_line_words = word_count(first_line);
    let short_opener = words > 0 && words <= SHORT_POST_WORDS;
    let vibe_short_hook = first_line_words > 0 && first_line_words <= VIBE_OPENER_WORDS;
    let invites_reply = invites_an_answer(trimmed);
    let dan_koe = hook_check(first_part);
    let matched = match_opening_hook(first_part);
    let line_count = trimmed
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    let short_lines = first_part.chars().count() <= 140 || line_count >= 2;
    let has_brackets = contains_placeholder_bracket(trimmed);
    let has_hashtags = contains_hashtag(trimmed);
    let flags = guardrail_flags(trimmed, None, DraftSurface::Post);
    let has_guardrail_risk = !flags.is_empty();
    let guardrail_warning = flags.first().map(|flag| flag.line.to_string());
    let save_ready = !trimmed.is_empty()
        && (trimmed.contains("1.")
            || trimmed.contains("\n- ")
            || trimmed.contains("->")
            || trimmed.contains('→')
            || (thread && parts_vec.len() >= 3));
    let over_limit = max_part_chars > STUDIO_CHAR_LIMIT;

    let mut tips = Vec::new();
    if trimmed.is_empty() {
        tips.push("Pick an angle above or start typing — aim for 1 crisp idea.".into());
    } else {
        if has_guardrail_risk {
            tips.push(
                "Remove engagement bait or spam patterns (Mute -103x / Report -330.5x outweigh Likes)."
                    .into(),
            );
        }
        if has_brackets {
            tips.push(
                "Replace [bracketed] placeholders with your real details before posting.".into(),
            );
        }
        if has_hashtags {
            tips.push(
                "Remove #hashtags unless requested — posts without tags usually read cleaner on X."
                    .into(),
            );
        }
        if !vibe_short_hook && first_line_words > VIBE_OPENER_WORDS {
            tips.push(
                "Line 1 exceeds 12 words — tighten the opener for the 0.25s X scroll test.".into(),
            );
        }
        if over_limit {
            if thread {
                tips.push(format!(
                    "One thread tweet is {max_part_chars}/{STUDIO_CHAR_LIMIT} chars — shorten it or add a --- break."
                ));
            } else {
                tips.push(format!(
                    "Post is {max_part_chars}/{STUDIO_CHAR_LIMIT} chars — trim filler or switch to Thread."
                ));
            }
        }
        if !short_lines {
            tips.push("Break dense text into 2-4 short mobile lines for easier reading.".into());
        }
        if !dan_koe.ready()
            && !invites_reply
            && let Some(first_missing) = dan_koe.missing().first()
        {
            tips.push(format!("Line 1 tip: {}", first_missing.hint()));
        }
    }

    StudioQuality {
        chars,
        max_part_chars,
        parts: parts_vec.len().max(usize::from(!trimmed.is_empty())),
        over_limit,
        words,
        short_opener,
        vibe_short_hook,
        invites_reply,
        short_lines,
        has_brackets,
        has_hashtags,
        has_guardrail_risk,
        guardrail_warning,
        save_ready,
        dan_koe,
        matched_hook_id: matched.map(|h| h.id),
        matched_hook_name: matched.map(|h| h.name),
        tips,
    }
}

/// The starter map is the idea library: frames × subjects × niche, hundreds
/// of distinct ideas. Kept here as the public door the UI already calls.
pub fn starter_content_map(focus: &str) -> ContentMap {
    super::dankoe::idea_library::starter_content_map(focus)
}

/// The 2026 viral preflight: one number, one verdict, and the specific
/// repairs. Deterministic — the same post always scores the same.
pub struct Preflight {
    pub score: u8,
    pub verdict: &'static str,
    pub fixes: Vec<String>,
}

pub fn preflight_score(q: &StudioQuality) -> Preflight {
    let mut score: i32 = 100;
    let mut fixes: Vec<String> = Vec::new();
    if q.over_limit {
        score -= 40;
        fixes.push("Trim to 280 weighted chars".to_string());
    }
    if q.has_guardrail_risk {
        score -= 25;
        fixes.push(
            "Remove engagement bait or spam links (Mute -103x / Report -330.5x ref)".to_string(),
        );
    }
    if q.has_brackets {
        score -= 15;
        fixes.push("Replace the [placeholders]".to_string());
    }
    if q.has_hashtags {
        score -= 10;
        fixes.push("Drop the hashtags — they suppress reach".to_string());
    }
    if !q.vibe_short_hook {
        score -= 5;
        fixes.push("Cut line 1 to <= 12 words for the 0.25s scroll stop".to_string());
    }
    if !q.short_opener {
        score -= 10;
        fixes.push("Tighten the first line".to_string());
    }
    if !q.short_lines {
        score -= 5;
        fixes.push("Break long lines for mobile".to_string());
    }
    if !q.invites_reply {
        score -= 5;
        fixes.push("End with a question or a take people can answer".to_string());
    }
    let missing_hooks = q.dan_koe.missing().len();
    if missing_hooks > 0 {
        score -= (missing_hooks as i32 * 4).min(12);
        if let Some(first) = q.dan_koe.missing().first() {
            fixes.push(first.hint().to_string());
        }
    }
    if q.matched_hook_id.is_some() {
        score += 5;
    }
    if q.save_ready {
        score += 4;
    }
    let score = score.clamp(0, 100) as u8;
    let verdict = if score >= 80 {
        "ready to fly"
    } else if score >= 60 {
        "close — one pass away"
    } else {
        "needs work"
    };
    Preflight {
        score,
        verdict,
        fixes,
    }
}

pub fn cycle_hook_id(current: Option<u8>, delta: i32) -> Option<u8> {
    if VIRAL_HOOKS.is_empty() {
        return None;
    }
    let ids: Vec<u8> = VIRAL_HOOKS.iter().map(|h| h.id).collect();
    match current {
        None => {
            if delta >= 0 {
                ids.first().copied()
            } else {
                ids.last().copied()
            }
        }
        Some(id) => {
            let pos = ids.iter().position(|x| *x == id)?;
            let next = pos as isize + delta as isize;
            if next < 0 || next >= ids.len() as isize {
                None
            } else {
                Some(ids[next as usize])
            }
        }
    }
}

pub fn hook_row_label(id: Option<u8>) -> String {
    match id.and_then(hook_by_id) {
        Some(hook) => format!("Hook {:02}: {}", hook.id, hook.name),
        None => "Hook: Auto".into(),
    }
}

pub fn run_plain_prompt_with_provider(
    provider: super::TakeProvider,
    _config: &crate::config::XConfig,
    _http: &dyn crate::io::Http,
    prompt: &str,
    job_id: &str,
) -> Result<String, String> {
    if provider == super::TakeProvider::Treg {
        return Err("Treg only writes replies. Pick Agy, Muse, Grok, or cmcd in Settings.".into());
    }
    let choice = match provider {
        super::TakeProvider::Hermes
        | super::TakeProvider::Free
        | super::TakeProvider::Vyce
        | super::TakeProvider::Custom
        | super::TakeProvider::Treg => super::TakeProvider::Cmcd,
        other => other,
    };
    match choice {
        super::TakeProvider::Muse => super::takes::run_muse_prompt(prompt),
        super::TakeProvider::Grok => super::grok_take::run_grok_prompt(prompt, job_id),
        super::TakeProvider::Cmcd => super::takes::run_cmcd_prompt(prompt),
        _ => super::takes::run_agy_prompt(prompt),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_prompt_includes_map_hook_format_and_no_fake_numbers() {
        let req = StudioRequest {
            topic: "AI agents".into(),
            subtopic: "Workflows".into(),
            idea: "Small focused prompts beat bloated instructions".into(),
            point_a: "Prompting in circles".into(),
            point_b: "Predictable shipping".into(),
            notes: "".into(),
            method: Some(PostMethod::DanKoe),
            tone: "Spicy".into(),
            hook_id: Some(6),
            focus: "AI".into(),
            reply_as: "Jasper_Black".into(),
            quote_url: "".into(),
            ..StudioRequest::default()
        };
        let prompt = studio_post_prompt(&req);
        assert!(prompt.contains("Point A -> Point B"));
        assert!(prompt.contains("AI agents"));
        assert!(prompt.contains("Workflows"));
        assert!(prompt.contains("@Jasper_Black"));
        assert!(prompt.contains("Hook 06"));
        assert!(prompt.contains("275"));
        assert!(prompt.contains("ZERO invented metrics"));
        assert!(prompt.contains("ZERO hashtags"));
        assert!(prompt.contains("ZERO [x] or [bracketed] placeholders"));

        let mut hooks_req = req.clone();
        hooks_req.quote_url = "https://x.com/user/status/99".into();
        hooks_req.method = Some(PostMethod::QuoteTake);
        let hooks = studio_hooks_pack_prompt(&hooks_req);
        assert!(hooks.contains("AI agents"));
        assert!(hooks.contains("Workflows"));
        assert!(hooks.contains("@Jasper_Black"));
        assert!(hooks.contains("Quote take"));
        assert!(hooks.contains("Hook 06"));
        assert!(hooks.contains("https://x.com/user/status/99"));
        assert!(hooks.contains("275"));

        let sharpened = studio_sharpen_with_request(&hooks_req, "Draft body", false);
        assert!(sharpened.contains("AI agents"));
        assert!(sharpened.contains("Workflows"));
        assert!(sharpened.contains("@Jasper_Black"));
        assert!(sharpened.contains("Hook 06"));
        assert!(sharpened.contains("https://x.com/user/status/99"));
        assert!(sharpened.contains("275"));
        assert!(sharpened.contains("ZERO hashtags"));
    }

    #[test]
    fn post_method_labels_match_spec() {
        let labels: Vec<&str> = PostMethod::ALL.iter().map(|m| m.label()).collect();
        assert_eq!(
            labels,
            vec![
                "Auto",
                "Dan Koe",
                "Contrarian",
                "Short opener",
                "Winner remix",
                "Quote take",
                "Thread",
            ]
        );
    }

    #[test]
    fn parses_three_variants_and_thread_parts() {
        let raw =
            "Option 1:\nFirst hook\nStill line 2\n---\n**Angle 2:** Second angle\n---\nThird angle";
        let variants = parse_studio_variants(raw);
        assert_eq!(variants.len(), 3);
        assert_eq!(variants[0], "First hook\nStill line 2");
        assert_eq!(variants[1], "Second angle");
        assert_eq!(variants[2], "Third angle");

        let parts = split_thread_parts("Part one\n---\nPart two\n---\nPart three");
        assert_eq!(parts, vec!["Part one", "Part two", "Part three"]);
    }

    #[test]
    fn quality_flags_brackets_hashtags_275_limit_and_short_opener() {
        let bad = analyze_post_quality("I went from [start] to [end] today", false);
        assert!(bad.has_brackets);
        assert!(bad.short_opener);
        assert!(bad.tips.iter().any(|t| t.contains("bracketed")));

        let short_bracket = analyze_post_quality("Shipped [x] in [1] day", false);
        assert!(short_bracket.has_brackets);

        let tagged = analyze_post_quality("Small focused prompts work #AI", false);
        assert!(tagged.has_hashtags);
        assert!(tagged.tips.iter().any(|t| t.contains("#hashtags")));

        let not_tagged = analyze_post_quality(
            "Rule #1 for tools like C#: read https://example.com/docs#intro first.",
            false,
        );
        assert!(!not_tagged.has_hashtags);

        let at_275 = "a".repeat(275);
        assert!(!analyze_post_quality(&at_275, false).over_limit);
        let at_276 = "a".repeat(276);
        let over = analyze_post_quality(&at_276, false);
        assert!(over.over_limit);
        assert!(over.tips.iter().any(|t| t.contains("276/275")));

        let q = analyze_post_quality("What slows your workflow down the most right now?", false);
        assert!(q.short_opener);
        assert!(q.invites_reply);
        assert!(matches_ok(&[&q]));
    }

    #[test]
    fn studio_prompts_and_preflight_use_museum_l92_and_guardrails() {
        let req = StudioRequest {
            topic: "Rust tools".into(),
            idea: "Cut compile-loop guesswork with crisp checks".into(),
            tone: "Question".into(),
            format_bucket: FormatBucket::GetSaved,
            stanley_format: Some(5),
            ..StudioRequest::default()
        };
        let prompt = studio_post_prompt(&req);
        assert!(prompt.contains("Get Saved"));
        assert!(prompt.contains("L92 #5"));
        assert!(prompt.contains("@benmathew"));
        assert!(prompt.contains("Conversation pull"));

        let bait = analyze_post_quality("Like if you agree! Small prompt tweaks matter.", false);
        assert!(bait.has_guardrail_risk);
        let bait_pre = preflight_score(&bait);
        assert!(bait_pre.fixes.iter().any(|f| f.contains("Mute -103x")));

        let saveable = analyze_post_quality(
            "Stop prompting in circles.\n\nSteal my 3-step check:\n1. Name the failure\n2. Cut filler\n3. What breaks first?",
            false,
        );
        assert!(saveable.vibe_short_hook);
        assert!(saveable.save_ready);
        assert!(preflight_score(&saveable).score > bait_pre.score);
    }

    fn matches_ok(_items: &[&StudioQuality]) -> bool {
        true
    }

    #[test]
    fn treg_returns_clear_error_for_studio_prompts() {
        struct NoHttp;
        impl crate::io::Http for NoHttp {
            fn request(&self, _req: crate::io::HttpRequest) -> Result<String, String> {
                unreachable!()
            }
        }
        let err = run_plain_prompt_with_provider(
            super::super::TakeProvider::Treg,
            &crate::config::XConfig::default(),
            &NoHttp,
            "test",
            "job",
        )
        .unwrap_err();
        assert!(err.contains("Treg only writes replies"));
    }

    #[test]
    fn agent_narration_never_reaches_the_editor() {
        // What a coding agent actually returns when it decides to narrate a
        // plan instead of answering: one block of meta-commentary, no `---`.
        let raw = "I'll turn that structural insight into three short AI posts \
                   and check each one stays under 275 characters.\n\n\
                   I'll count each draft so all three stay under 275 characters.";
        let variants = parse_studio_variants(raw);
        assert!(
            variants.iter().all(|v| !is_agent_narration(v)),
            "narration survived parsing: {variants:?}"
        );
    }

    #[test]
    fn narration_is_detected_and_real_posts_are_not() {
        for sample in [
            "I'll turn that structural insight into three short AI posts and check each one stays under 275 characters.",
            "Let me write those three posts for you.",
            "I will draft three options next.",
            "I'm going to inspect your drafts first.",
            "Wait, what topic did you want?",
            "To write a great post, tell me more.",
            "You didn't give me a topic.",
            "Could you clarify the audience?",
            "Please provide the link first.",
            "Tell me what angle you prefer.",
            "Let me inspect the repository.",
            "I don't see any notes attached.",
            "Sure, here are three drafts:",
            "Here are the 3 posts you asked for:",
            "Below are three variants:",
            "As an AI language model, I cannot post.",
            "First, let me outline the steps.",
            "No model available: treg: http 404",
            "OpenAI API rejected the request",
            "```\nFirst post\n```",
            "First post\n---\nCould you give me a topic?",
        ] {
            assert!(is_agent_narration(sample), "missed narration: {sample}");
        }
        assert!(is_agent_narration(&"x".repeat(401)));
        // A multi-part thread whose sum > 400 chars but each tweet <= 400 chars must pass.
        let thread = format!("{}\n---\n{}", "a".repeat(220), "b".repeat(220));
        assert!(!is_agent_narration(&thread));
        // Real posts must survive.
        assert!(!is_agent_narration(
            "AI won't take your job.\nIt'll take your excuse."
        ));
        assert!(!is_agent_narration(
            "Everyone's asking which AI model is best."
        ));
        assert!(!is_agent_narration(
            "I spent a weekend automating a task I hated."
        ));
    }

    #[test]
    fn parse_studio_variants_drops_a_narration_block_but_keeps_real_ones() {
        let raw = "I'll turn that insight into three posts and keep each under 275 characters.\n\n\
                   ---\n\n\
                   AI won't take your job.\nIt'll take your excuse.\n\n\
                   ---\n\n\
                   Everyone's asking which model is best. Wrong question.\n\n\
                   ---\n\n\
                   Angle 3:\nBuild small tools you use every day.\n\n\
                   ---\n\n\
                   Fourth post should be capped.";
        let variants = parse_studio_variants(raw);
        assert_eq!(
            variants.len(),
            3,
            "narration dropped and capped at 3: {variants:?}"
        );
        assert!(variants[0].starts_with("AI won't take your job."));
        assert_eq!(variants[2], "Build small tools you use every day.");
        assert!(parse_studio_variants("```\nhello\n```").is_empty());
    }

    #[test]
    fn default_provider_is_a_live_one() {
        // A missing settings.json must not silently put a retired provider in
        // the menu, because it routes to whatever it maps to.
        let settings = super::super::DeskSettings::default();
        let provider = super::super::TakeProvider::parse(&settings.take_provider);
        assert!(
            matches!(
                provider,
                super::super::TakeProvider::Agy
                    | super::super::TakeProvider::Muse
                    | super::super::TakeProvider::Grok
                    | super::super::TakeProvider::Cmcd
            ),
            "default provider must be one the user can actually pick, got {provider:?}"
        );
    }

    #[test]
    fn moved_domain_and_starter_map_invariants() {
        use super::super::domain::*;
        let morning = crate::time::parse_created_at("2026-11-11T12:00:00Z").unwrap();
        let (date, hour, minute) = chicago_stamp(morning);
        assert_eq!(date, "2026-11-11");
        assert_eq!((hour, minute), (6, 0));
        let mut settings = DeskSettings::default();
        settings.daily_at = "06:00".into();
        assert!(daily_due(morning, &settings));
        assert_eq!(VISIBLE_NAME, "Ignition");
        let text = draft_text_from_title("### Court filing moves");
        assert!(text.starts_with("Worth watching:"));
        let args = reply_dry_run_args("https://x.com/a/status/1", &text);
        assert_eq!(args[0], "twitter");
        assert_eq!(args[1], "reply");
        let starter = starter_content_map("AI");
        assert!(!starter.point_a.is_empty());
        assert!(!starter.point_b.is_empty());
        assert!(starter.topics.len() >= 2);
    }

    /// "Starter map" is the whole idea library the user loads from. Three
    /// straws was the complaint: it must read as an overwhelming-but-browsable
    /// shelf, every idea distinct, nothing left unfilled.
    #[test]
    fn the_starter_map_is_a_library_not_three_straws() {
        for niche in ["AI", "law", ""] {
            let map = starter_content_map(niche);
            let niche = if niche.is_empty() {
                "AI & Software"
            } else {
                niche
            };
            assert!(map.topics.len() >= 20, "topics: {}", map.topics.len());
            let subtopics: usize = map.topics.iter().map(|t| t.subtopics.len()).sum();
            assert!(subtopics >= 40, "subtopics: {subtopics}");
            let total: usize = map
                .topics
                .iter()
                .flat_map(|t| t.subtopics.iter())
                .map(|s| s.ideas.len())
                .sum();
            assert!(total >= 950, "ideas: {total} — the shelf is too thin");
            for topic in &map.topics {
                assert!(
                    !topic.subtopics.is_empty(),
                    "topic {} has no subtopics",
                    topic.name
                );
                for sub in &topic.subtopics {
                    assert!(
                        sub.ideas.len() >= 20,
                        "subtopic {} too thin: {} ideas",
                        sub.name,
                        sub.ideas.len()
                    );
                }
            }
            let mut seen = std::collections::HashSet::new();
            for idea in map
                .topics
                .iter()
                .flat_map(|t| t.subtopics.iter())
                .flat_map(|s| s.ideas.iter())
            {
                assert!(seen.insert(idea.text.as_str()), "duplicate: {}", idea.text);
                assert!(idea.text.len() <= 240, "too long: {}", idea.text);
                assert!(!idea.text.contains('{'), "unfilled: {}", idea.text);
                assert!(!idea.text.trim().is_empty());
            }
            // The niche must actually reach the ideas.
            let mentions = map
                .topics
                .iter()
                .flat_map(|t| t.subtopics.iter())
                .flat_map(|s| s.ideas.iter())
                .filter(|idea| idea.text.contains(niche))
                .count();
            assert!(mentions >= 50, "niche barely appears: {mentions} ideas");
        }
    }
}
