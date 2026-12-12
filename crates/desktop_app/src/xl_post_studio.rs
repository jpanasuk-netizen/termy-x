//! Guided Create Post / Post Studio in Ignition powered by Dan Koe's
//! Content Map & 6-Part Hook Check, Ben Chan's 44 Viral Hooks, Wiz's 15
//! Content Formats, and Smidstrup's crisp conversation opener rules.

use std::path::PathBuf;

use gpui_kit::{Context, KeyDownEvent, Styled, div, px, rgb};
use termy_x::draft_edit::{Motion, ReplyEditor, ReplyLayout};
use termy_x::trends_desk::{
    FormatBucket, PostMethod, SourcePost, StudioRequest, Surface, TakeProvider, VaultEntry,
    analyze_post_quality, detect_opencli_handle, normalize_status_target, parse_studio_variants,
    post_quote_opencli, post_tweet_opencli, run_plain_prompt_with_provider, split_thread_parts,
    studio_hooks_pack_prompt, studio_post_prompt, studio_sharpen_with_request,
    within_termy_x_config,
};

use super::design::*;
use super::{Field, TrendsDesk};

#[path = "xl_studio_view.rs"]
mod studio_view;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StudioGenMode {
    Angles,
    Hooks,
    Sharpen,
    Punchier,
    DeSlop,
    SparkReplies,
    ThreadToLong,
    LongToThread,
}

impl StudioGenMode {
    /// The one-click rewrites operate on the editor's text and produce one
    /// output, unlike Angles/Hooks which draft from scratch.
    pub(crate) fn rewrite_kind(self) -> Option<termy_x::trends_desk::rewrite::RewriteKind> {
        use termy_x::trends_desk::rewrite::RewriteKind;
        match self {
            Self::Punchier => Some(RewriteKind::Punchier),
            Self::DeSlop => Some(RewriteKind::DeSlop),
            Self::SparkReplies => Some(RewriteKind::SparkReplies),
            Self::ThreadToLong => Some(RewriteKind::ThreadToLong),
            Self::LongToThread => Some(RewriteKind::LongToThread),
            Self::Angles | Self::Hooks | Self::Sharpen => None,
        }
    }

    /// Rewrites (and Sharpen) need text in the editor; drafting from an idea
    /// does not.
    pub(crate) fn needs_body(self) -> bool {
        self == Self::Sharpen || self.rewrite_kind().is_some()
    }
}

#[derive(Clone)]
pub(crate) struct StudioUi {
    pub(crate) topic: String,
    pub(crate) subtopic: String,
    pub(crate) idea: String,
    pub(crate) notes: String,
    pub(crate) quote_url: String,
    pub(crate) method: PostMethod,
    pub(crate) tone: String,
    pub(crate) hook_id: Option<u8>,
    pub(crate) format_bucket: FormatBucket,
    pub(crate) stanley_format: Option<u16>,
    pub(crate) editor: ReplyEditor,
    pub(crate) layout: ReplyLayout,
    pub(crate) dragging: bool,
    pub(crate) variants: Vec<String>,
    pub(crate) active_variant: usize,
    pub(crate) media: Vec<PathBuf>,
    pub(crate) generating: bool,
    pub(crate) publishing: bool,
    pub(crate) picking_media: bool,
    pub(crate) confirm_publish: bool,
    pub(crate) status: String,
    pub(crate) published_url: Option<String>,
    pub(crate) generation: u64,
    /// When the current publish started, so the status line can show real
    /// elapsed time instead of a frozen "Publishing…".
    pub(crate) publish_started: Option<std::time::Instant>,
    /// Method, tone, hook and topic chips stay folded until asked for. The
    /// main loop is type or press Draft.
    pub(crate) show_options: bool,
    /// The four pre-post questions. Your call, not a score, and not saved.
    pub(crate) pre_post: [bool; 4],
    pub(crate) show_signal_table: bool,
    pub(crate) video_notes: bool,
}

impl Default for StudioUi {
    fn default() -> Self {
        Self {
            topic: String::new(),
            subtopic: String::new(),
            idea: String::new(),
            notes: String::new(),
            quote_url: String::new(),
            method: PostMethod::Auto,
            tone: "Smart".into(),
            hook_id: None,
            format_bucket: FormatBucket::Any,
            stanley_format: None,
            editor: ReplyEditor::new(""),
            layout: ReplyLayout::default(),
            dragging: false,
            variants: Vec::new(),
            active_variant: 0,
            media: Vec::new(),
            generating: false,
            publishing: false,
            picking_media: false,
            confirm_publish: false,
            status: String::new(),
            published_url: None,
            generation: 0,
            publish_started: None,
            show_options: false,
            pre_post: [false; 4],
            show_signal_table: false,
            video_notes: false,
        }
    }
}

fn studio_clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        format!(
            "{}…",
            flat.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

fn section_box() -> gpui_kit::Div {
    div()
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BD_FOCUS))
        .flex()
        .flex_col()
        .gap(px(8.0))
}

fn studio_motion(key: &str, command: bool) -> Option<Motion> {
    Some(match (key, command) {
        ("left", false) => Motion::Left,
        ("right", false) => Motion::Right,
        ("left", true) => Motion::WordLeft,
        ("right", true) => Motion::WordRight,
        ("up", _) => Motion::Up,
        ("down", _) => Motion::Down,
        ("home", false) => Motion::Home,
        ("end", false) => Motion::End,
        ("home", true) => Motion::DocStart,
        ("end", true) => Motion::DocEnd,
        _ => return None,
    })
}

/// Whether Draft can run, and from what. An explicit idea always wins; with
/// nothing typed, the draft runs off the account's niche — Draft should never
/// dead-end just because the user skipped the form.
pub(crate) fn draft_source(
    topic: &str,
    idea: &str,
    notes: &str,
    focus: &str,
) -> Result<&'static str, String> {
    if !topic.trim().is_empty() || !idea.trim().is_empty() || !notes.trim().is_empty() {
        return Ok("your idea");
    }
    if !focus.trim().is_empty() {
        return Ok("your niche");
    }
    Err(
        "Set your niche once in Settings → WHAT YOU WRITE ABOUT, and Draft works from anywhere."
            .to_string(),
    )
}

/// What the status line says while a publish runs. OpenCLI drives Chrome and
/// can honestly take up to three minutes; a frozen "Publishing…" reads as
/// broken, so the line escalates with elapsed time and what to check.
pub(crate) fn publish_status_line(elapsed_secs: u64) -> String {
    if elapsed_secs < 20 {
        format!("Publishing to X… {elapsed_secs}s")
    } else if elapsed_secs < 75 {
        format!(
            "Publishing to X… {elapsed_secs}s. This usually takes 20-60 seconds — OpenCLI is driving Chrome."
        )
    } else {
        format!(
            "Still publishing… {elapsed_secs}s. If your desk Chrome window shows a login or permission prompt, finish it there. X publishing gives up at 3 minutes and reports why."
        )
    }
}

/// X quietly refuses repeat text and fast retries. When a failure looks like
/// that, say it in the same breath as the error, not in a docs page.
pub(crate) fn publish_failure_hint(error: &str) -> String {
    let lower = error.to_lowercase();
    if lower.contains("selector not found") || lower.contains("tweettextarea") {
        return " OpenCLI never found X's compose box — it already retried once automatically. If this repeats, check the Ignition Chrome window for a stuck dialog, or update OpenCLI (a v2.0 is available).".to_string();
    }
    let rejected = [
        "duplicate",
        "rate limit",
        "blocked",
        "spam",
        "too many",
        "try again",
        "not authorized",
    ]
    .iter()
    .any(|word| lower.contains(word));
    if rejected {
        " X often blocks repeat or rapid posts — change a few words, wait a minute, then send again.".to_string()
    } else {
        String::new()
    }
}

impl TrendsDesk {
    /// Active provider and isolated config without falling back silently.
    pub(crate) fn apply_provider_config(
        &self,
    ) -> (termy_x::trends_desk::TakeProvider, termy_x::XConfig) {
        let saved = &self.settings.take_provider;
        let provider = termy_x::trends_desk::provider_kind(saved);
        (provider, self.config.clone())
    }

    pub(crate) fn studio_request(&self) -> StudioRequest {
        StudioRequest {
            topic: self.studio.topic.clone(),
            subtopic: self.studio.subtopic.clone(),
            idea: self.studio.idea.clone(),
            point_a: self.dk.map.point_a.clone(),
            point_b: self.dk.map.point_b.clone(),
            notes: self.studio.notes.clone(),
            method: Some(self.studio.method),
            tone: self.studio.tone.clone(),
            hook_id: self.studio.hook_id,
            focus: self.settings.focus.clone(),
            reply_as: self.settings.reply_as.clone(),
            quote_url: self.studio.quote_url.clone(),
            format_bucket: self.studio.format_bucket,
            stanley_format: self.studio.stanley_format,
        }
    }

    pub(crate) fn open_studio_from_idea(
        &mut self,
        t: usize,
        s: usize,
        i: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(topic) = self.dk.map.topics.get(t)
            && let Some(sub) = topic.subtopics.get(s)
            && let Some(idea) = sub.ideas.get(i)
        {
            self.studio.topic = topic.name.clone();
            self.studio.subtopic = sub.name.clone();
            self.studio.idea = idea.text.clone();
            self.studio.quote_url.clear();
            self.studio.confirm_publish = false;
            self.studio.published_url = None;
            self.studio.status = format!(
                "Loaded Content Map idea into Studio ({} › {}).",
                topic.name, sub.name
            );
            self.surface = Surface::PostStudio;
            cx.notify();
        }
    }

    pub(crate) fn open_studio_remix_vault(&mut self, entry: &VaultEntry, cx: &mut Context<Self>) {
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        let reasons = entry.reasons.join("; ");
        self.studio.idea = format!(
            "Write a fresh post using this winner's angle about {}",
            if self.studio.topic.trim().is_empty() {
                "my niche"
            } else {
                self.studio.topic.trim()
            }
        );
        self.studio.notes = format!(
            "Winning reference (@{}, {} likes):\n{}\nWhy it worked: {reasons}",
            entry.author.trim_start_matches('@'),
            entry.likes,
            entry.text.trim()
        );
        self.studio.method = PostMethod::WinnerRemix;
        self.studio.quote_url.clear();
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = format!(
            "Loaded @{} winner to remix cleanly into your own words.",
            entry.author.trim_start_matches('@')
        );
        self.surface = Surface::PostStudio;
        cx.notify();
    }

    pub(crate) fn open_studio_from_post(
        &mut self,
        post: &SourcePost,
        as_quote: bool,
        seed_draft: &str,
        cx: &mut Context<Self>,
    ) {
        self.close_popout();
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        let author = post.author.trim().trim_start_matches('@');
        if as_quote {
            self.studio.method = PostMethod::QuoteTake;
            self.studio.quote_url = post.url.clone();
            self.studio.idea = format!("Sharp angle on @{author}'s post");
        } else {
            self.studio.method = PostMethod::Auto;
            self.studio.quote_url.clear();
            self.studio.idea = "Turn this insight into a standalone original post".into();
        }
        self.studio.notes = format!("@{author}: {}", post.text.trim());
        if !seed_draft.trim().is_empty() && !termy_x::trends_desk::reply_needs_a_take(seed_draft) {
            self.studio.editor = ReplyEditor::new(seed_draft.trim());
        }
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = "Loaded into Create Post. Click Draft 3 Angles or edit freely.".into();
        self.surface = Surface::PostStudio;
        self.field = Some(Field::StudioBody);
        cx.notify();
    }

    pub(crate) fn open_studio_from_playbook(
        &mut self,
        step_index: u8,
        title: &str,
        summary: &str,
        cx: &mut Context<Self>,
    ) {
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        self.studio.method = if step_index <= 2 {
            PostMethod::Contrarian
        } else {
            PostMethod::DanKoe
        };
        self.studio.idea = format!("Playbook step {step_index}: {title}");
        self.studio.notes = summary.to_string();
        self.studio.quote_url.clear();
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = format!("Started a post from Playbook step {step_index}.");
        self.surface = Surface::PostStudio;
        cx.notify();
    }

    pub(crate) fn open_studio_with_text(&mut self, text: &str, tag: &str, cx: &mut Context<Self>) {
        self.studio.editor = ReplyEditor::new(text);
        self.studio.variants.clear();
        self.studio.active_variant = 0;
        if !tag.trim().is_empty() {
            self.studio.topic = tag.to_string();
        }
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = "Opened draft in Create Post for hook polish or publishing.".into();
        self.surface = Surface::PostStudio;
        self.field = Some(Field::StudioBody);
        cx.notify();
    }

    pub(crate) fn studio_generate(&mut self, mode: StudioGenMode, cx: &mut Context<Self>) {
        if self.studio.generating {
            self.studio.status = "Already drafting in Studio…".into();
            cx.notify();
            return;
        }
        let req = self.studio_request();
        let current_body = self.studio.editor.text.clone();
        if mode.needs_body() && current_body.trim().is_empty() {
            self.studio.status =
                "Type or draft something first — rewrites work on the text in the box.".into();
            cx.notify();
            return;
        }
        // Rewrites run on the editor's text alone; drafting needs an idea or
        // the niche to aim at.
        let source = if mode.needs_body() {
            "your draft"
        } else {
            match draft_source(&req.topic, &req.idea, &req.notes, &self.settings.focus) {
                Ok(source) => source,
                Err(help) => {
                    self.studio.status = help;
                    cx.notify();
                    return;
                }
            }
        };
        let prompt = match mode {
            StudioGenMode::Angles => studio_post_prompt(&req),
            StudioGenMode::Hooks => studio_hooks_pack_prompt(&req),
            StudioGenMode::Sharpen => {
                studio_sharpen_with_request(&req, &current_body, self.studio.method.is_thread())
            }
            _ => termy_x::trends_desk::rewrite::rewrite_prompt(
                mode.rewrite_kind()
                    .expect("non-drafting modes all map to a rewrite"),
                &current_body,
                &self.studio.tone,
                &self.settings.focus,
            ),
        };
        let (provider, config) = self.apply_provider_config();
        let grok_model = termy_x::trends_desk::provider_model(&self.settings.take_provider);
        self.studio.generation = self.studio.generation.wrapping_add(1);
        let seq = self.studio.generation;
        self.studio.generating = true;
        self.studio.confirm_publish = false;
        let who = termy_x::trends_desk::provider_label(&self.settings.take_provider);
        self.studio.status = format!("Drafting {source} with {who}…");
        let is_thread = self.studio.method.is_thread()
            && mode != StudioGenMode::Hooks
            && mode.rewrite_kind().is_none();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _model = termy_x::trends_desk::bind_grok_model(grok_model);
                    let limit = if provider == TakeProvider::Grok {
                        termy_x::trends_desk::GROK_TAKE_TIMEOUT
                    } else {
                        termy_x::trends_desk::HERMES_TAKE_TIMEOUT
                    };
                    let http = termy_x::io::UreqHttp::with_timeout(limit);
                    let job = format!("studio-{seq}");
                    run_plain_prompt_with_provider(provider, &config, &http, &prompt, &job)
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                if desk.studio.generation != seq {
                    return;
                }
                desk.studio.generating = false;
                match result {
                    Ok(raw) => {
                        if let Some(kind) = mode.rewrite_kind() {
                            // A rewrite is one text, sometimes longer than the
                            // variant cap allows — clean it as a single output.
                            match termy_x::trends_desk::rewrite::clean_single_output(&raw) {
                                Some(text) => {
                                    desk.studio.variants = vec![text.clone()];
                                    desk.studio.active_variant = 0;
                                    desk.studio.editor = ReplyEditor::new(&text);
                                    desk.studio.status = format!(
                                        "Rewritten with {who} — {} done. Review, then publish.",
                                        kind.label()
                                    );
                                }
                                None => {
                                    desk.studio.status = format!(
                                        "{who} narrated instead of rewriting. Check Settings → MODEL, then try again."
                                    );
                                }
                            }
                        } else if is_thread {
                            let parts = split_thread_parts(&raw);
                            let joined = if parts.is_empty() {
                                raw.trim().to_string()
                            } else {
                                parts.join("\n---\n")
                            };
                            desk.studio.variants = vec![joined.clone()];
                            desk.studio.active_variant = 0;
                            desk.studio.editor = ReplyEditor::new(&joined);
                            desk.studio.status = format!("Drafted {}-part thread with {who}. Review & edit before publishing.", parts.len().max(1));
                        } else {
                            let variants = parse_studio_variants(&raw);
                            if let Some(first) = variants.first().cloned() {
                                desk.studio.variants = variants;
                                desk.studio.active_variant = 0;
                                desk.studio.editor = ReplyEditor::new(&first);
                                desk.studio.status = format!("Drafted {} opening angles with {who}. Pick & refine your favorite.", desk.studio.variants.len());
                            } else {
                                desk.studio.status = format!(
                                    "{who} answered with status text, not a post — usually a model or sign-in problem. Check Settings → MODEL, then press Draft again."
                                );
                            }
                        }
                    }
                    Err(error) => {
                        desk.studio.status = termy_x::trends_desk::redact_log(&error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn studio_save_draft(&mut self, cx: &mut Context<Self>) {
        let body = self.studio.editor.text.trim().to_string();
        if body.is_empty() {
            self.studio.status = "Write or draft a post first before saving.".into();
            cx.notify();
            return;
        }
        let path = termy_x::trends_desk::drafts_file(&self.data_root);
        if !self.writable || within_termy_x_config(&path) {
            self.studio.status = "Drafts folder is read-only; nothing saved.".into();
            cx.notify();
            return;
        }
        let is_quote =
            self.studio.method == PostMethod::QuoteTake && !self.studio.quote_url.trim().is_empty();
        let quote_target = is_quote.then(|| normalize_status_target(&self.studio.quote_url));
        let label = if is_quote {
            if !self.studio.topic.trim().is_empty() && !self.studio.subtopic.trim().is_empty() {
                format!(
                    "Studio · Quote take · {} › {}",
                    self.studio.topic.trim(),
                    self.studio.subtopic.trim()
                )
            } else {
                "Studio · Quote take".to_string()
            }
        } else if !self.studio.topic.trim().is_empty() && !self.studio.subtopic.trim().is_empty() {
            format!(
                "Studio · {} › {}",
                self.studio.topic.trim(),
                self.studio.subtopic.trim()
            )
        } else {
            format!("Studio · {}", self.studio.method.label())
        };
        let draft = termy_x::model::Draft {
            id: termy_x::drafts::new_id(),
            text: body,
            tone: Some(label),
            source: "termy-xl-studio".into(),
            created_at: termy_x::drafts::timestamp(),
            reply_to: quote_target,
        };
        let id = draft.id.clone();
        match termy_x::drafts::upsert_drafts(&path, vec![draft]) {
            Ok(all) => {
                self.draft_count = all.len();
                let wanted_path = format!(
                    "{} › {}",
                    self.studio.topic.trim(),
                    self.studio.subtopic.trim()
                );
                if self
                    .dk
                    .map
                    .subtopic_paths()
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case(&wanted_path))
                {
                    self.dk.map.set_tag(&id, Some(wanted_path));
                    self.save_map();
                }
                self.studio.status = "Saved to Drafts ✓".into();
                self.action_note = "Saved Studio post to Drafts.".into();
            }
            Err(error) => {
                self.studio.status = format!("Could not save draft: {error}");
            }
        }
        cx.notify();
    }

    pub(crate) fn studio_pick_images(&mut self, cx: &mut Context<Self>) {
        if self.studio.picking_media {
            return;
        }
        self.studio.picking_media = true;
        self.studio.status = "Pick up to 4 images (JPG/PNG/GIF/WEBP)…".into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let paths = cx
                .background_executor()
                .spawn(async move {
                    rfd::FileDialog::new()
                        .set_title("Attach images to post")
                        .add_filter("Images", &["jpg", "jpeg", "png", "gif", "webp"])
                        .pick_files()
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.studio.picking_media = false;
                if !paths.is_empty() {
                    desk.studio.media = paths.into_iter().take(4).collect();
                    desk.studio.status = format!(
                        "Attached {} image(s). Ready when you publish.",
                        desk.studio.media.len()
                    );
                } else {
                    desk.studio.status = "Image picker cancelled.".into();
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn studio_publish_click(&mut self, cx: &mut Context<Self>) {
        if self.studio.publishing {
            self.studio.status = "Publishing in progress…".into();
            cx.notify();
            return;
        }
        let body = self.studio.editor.text.trim().to_string();
        let is_thread =
            self.studio.method.is_thread() || body.lines().any(|line| line.trim() == "---");
        let quality = analyze_post_quality(&body, is_thread);
        if body.is_empty() {
            self.studio.status = "Write a post before publishing. Nothing was posted.".into();
            self.studio.confirm_publish = false;
            cx.notify();
            return;
        }
        if quality.over_limit {
            self.studio.status = format!(
                "Part exceeds 280 weighted chars ({}/280). Trim or add a --- break before publishing.",
                quality.max_part_chars
            );
            self.studio.confirm_publish = false;
            cx.notify();
            return;
        }
        // Duplicate guard: X blocks repeat text, and posting it again just
        // burns the attempt. Published posts and drafts are both checked.
        let existing: Vec<(String, String)> =
            termy_x::trends_desk::mc_schema::published_since(&self.data_root, 0)
                .into_iter()
                .map(|(_, _, text, _)| (text, "published".to_string()))
                .chain(
                    termy_x::drafts::load_drafts(&termy_x::trends_desk::drafts_file(
                        &self.data_root,
                    ))
                    .into_iter()
                    .map(|draft| (draft.text, "drafted".to_string())),
                )
                .collect();
        if let Some(where_seen) = termy_x::trends_desk::rewrite::find_duplicate(&body, &existing) {
            self.studio.confirm_publish = false;
            self.studio.status = format!(
                "Duplicate guard: this text is already {where_seen}. X blocks repeat posts — change a few words, or check Done for the original."
            );
            cx.notify();
            return;
        }
        let is_quote =
            self.studio.method == PostMethod::QuoteTake && !self.studio.quote_url.trim().is_empty();
        let quote_target = if is_quote {
            let normalized = normalize_status_target(&self.studio.quote_url);
            if !normalized.contains("/status/") {
                self.studio.status =
                    "Quote URL must be a valid X post link (or clear Quote URL to post normally)."
                        .into();
                self.studio.confirm_publish = false;
                cx.notify();
                return;
            }
            if is_thread {
                self.studio.status =
                    "Quote tweet sends a single post; remove --- breaks or pick Thread.".into();
                self.studio.confirm_publish = false;
                cx.notify();
                return;
            }
            if self.studio.media.len() > 1 {
                self.studio.status =
                    "OpenCLI quote tweets support at most 1 image; remove extra image(s).".into();
                self.studio.confirm_publish = false;
                cx.notify();
                return;
            }
            Some(normalized)
        } else {
            None
        };
        if !self.studio.confirm_publish {
            self.studio.confirm_publish = true;
            self.studio.status = if quality.has_brackets {
                "Notice: [bracketed] text detected! Replace placeholders or click 'Confirm Publish Now' if intentional.".into()
            } else if let Some(target) = &quote_target {
                format!(
                    "Ready to quote-tweet {target} via OpenCLI. Click 'Confirm Publish Now' to send live."
                )
            } else if is_thread {
                format!(
                    "Ready to post a {}-part thread to X. Click 'Confirm Publish Now' to send.",
                    quality.parts
                )
            } else {
                "Ready to post to X via OpenCLI. Click 'Confirm Publish Now' to send live.".into()
            };
            cx.notify();
            return;
        }
        self.studio.confirm_publish = false;
        self.studio.publishing = true;
        self.studio.published_url = None;
        self.studio.publish_started = Some(std::time::Instant::now());
        self.studio.status = if quote_target.is_some() {
            "Publishing quote tweet to X via OpenCLI…".into()
        } else {
            "Publishing to X via OpenCLI…".into()
        };
        let parts = if is_thread {
            split_thread_parts(&body)
        } else {
            vec![body.clone()]
        };
        let media = self.studio.media.clone();
        termy_x::trends_desk::append_desk_log(
            &self.data_root,
            &format!(
                "publish: start parts={} quote={} media={} chars={}",
                parts.len(),
                quote_target.is_some(),
                media.len(),
                parts.iter().map(|part| part.len()).sum::<usize>(),
            ),
        );
        let bin = self.config.opencli_bin.clone();
        let published_text = parts.join("\n---\n");
        let quote_body = body;
        let quote_media = media.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if let Some(target) = quote_target {
                        post_quote_opencli(
                            &bin,
                            &termy_x::io::SystemRunner,
                            &target,
                            &quote_body,
                            &quote_media,
                        )
                    } else {
                        post_tweet_opencli(&bin, &termy_x::io::SystemRunner, &parts, &media)
                    }
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.studio.publishing = false;
                let elapsed = desk
                    .studio
                    .publish_started
                    .take()
                    .map(|started| started.elapsed().as_secs())
                    .unwrap_or(0);
                match result {
                    Ok(receipt) => {
                        let url = termy_x::trends_desk::reply_link(&receipt);
                        desk.studio.published_url = url.clone();
                        // Durable record: this is what the streak and the
                        // growth charts read. A post can succeed without a
                        // parseable link; it still counts, so give it an id.
                        let card_id = url
                            .as_deref()
                            .and_then(termy_x::trends_desk::status_id_from_url)
                            .filter(|id| !id.is_empty())
                            .unwrap_or_else(|| format!("studio-{}", termy_x::time::unix_now()));
                        termy_x::trends_desk::mc_schema::record_published(
                            &desk.data_root,
                            &card_id,
                            &desk.settings.reply_as,
                            &published_text,
                            url.as_deref().unwrap_or_default(),
                            "studio",
                            termy_x::time::unix_now(),
                        );
                        // The send leaves the composer: a full box reads as
                        // "not sent". The text is safe in Done, with its link
                        // right below in the Live row.
                        desk.studio.editor = termy_x::draft_edit::ReplyEditor::new("");
                        desk.studio.variants.clear();
                        desk.studio.active_variant = 0;
                        desk.studio.media.clear();
                        desk.studio.quote_url.clear();
                        desk.studio.confirm_publish = false;
                        desk.refresh_ignition(cx);
                        desk.studio.status =
                            "Published to X ✓ — your post is saved in Done. The box is clear for your next one.".into();
                        desk.action_note = "Published to X ✓".into();
                        termy_x::trends_desk::append_desk_log(
                            &desk.data_root,
                            &format!("publish: ok after {elapsed}s"),
                        );
                    }
                    Err(error) => {
                        let hint = publish_failure_hint(&error);
                        desk.studio.status =
                            format!("Publish failed after {elapsed}s: {error}{hint}");
                        desk.action_note = desk.studio.status.clone();
                        let one_line = termy_x::trends_desk::redact_log(&error);
                        let one_line: String = one_line
                            .chars()
                            .map(|ch| if ch == '\n' || ch == '\r' { ' ' } else { ch })
                            .collect();
                        termy_x::trends_desk::append_desk_log(
                            &desk.data_root,
                            &format!("publish: failed after {elapsed}s: {one_line}"),
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Pull the first replies under the quoted link into Notes, as rewrite
    /// material. Paste a link (x.com or pro.x.com) into Quote URL, press
    /// this, get the replies.
    pub(crate) fn studio_pull_replies(&mut self, cx: &mut Context<Self>) {
        let url = termy_x::trends_desk::normalize_status_link(&self.studio.quote_url);
        let Some(status_id) = termy_x::trends_desk::status_id_from_url(&url) else {
            self.studio.status =
                "Paste an x.com post link into Quote URL first, then pull replies.".into();
            cx.notify();
            return;
        };
        self.studio.status = "Pulling replies…".into();
        cx.notify();
        let config = self.config.clone();
        let cancel = self.cancel.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    termy_x::trends_desk::OpenCliDesk::new(
                        &config,
                        std::sync::Arc::new(termy_x::io::SystemRunner),
                    )
                    .fetch_first_replies(&status_id, &cancel)
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                match result {
                    Ok(rows) if rows.is_empty() => {
                        desk.studio.status = "No replies found under that post yet.".into();
                    }
                    Ok(rows) => {
                        let pulled = rows
                            .iter()
                            .map(|row| format!("• @{}: {}", row.author, row.text.trim()))
                            .collect::<Vec<_>>()
                            .join("\n");
                        let existing = desk.studio.notes.trim().to_string();
                        desk.studio.notes = if existing.is_empty() {
                            format!("Replies worth answering:\n{pulled}")
                        } else {
                            format!("{existing}\n\nReplies worth answering:\n{pulled}")
                        };
                        desk.studio.status = format!(
                            "Pulled {} replies into Notes — write back to the best one.",
                            rows.len()
                        );
                    }
                    Err(error) => {
                        desk.studio.status = format!("Could not pull replies: {error}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Connect to the configured MCP server: initialize, then list tools.
    /// The bearer token comes from the env var named in Settings, so it
    /// never touches disk.
    pub(crate) fn mcp_connect(&mut self, cx: &mut Context<Self>) {
        if self.mcp_connecting {
            return;
        }
        let token = std::env::var(&self.settings.mcp_token_env).unwrap_or_default();
        if token.trim().is_empty() {
            self.mcp_status = format!(
                "No token. Set the {} environment variable to your manicule access token, then press Connect again.",
                self.settings.mcp_token_env
            );
            cx.notify();
            return;
        }
        self.mcp_connecting = true;
        self.mcp_status = "Connecting to MCP…".into();
        let url = self.settings.mcp_url.clone();
        cx.spawn(async move |this, cx| {
            let http = termy_x::io::UreqHttp::with_timeout(std::time::Duration::from_secs(30));
            let result = cx
                .background_executor()
                .spawn(async move {
                    termy_x::trends_desk::mcp::connect_and_list_tools(&http, &url, token.trim())
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.mcp_connecting = false;
                match result {
                    Ok(tools) => {
                        desk.mcp_tools = tools.clone();
                        desk.mcp_status = if tools.is_empty() {
                            "MCP connected — the server lists no tools.".into()
                        } else {
                            format!(
                                "MCP connected · {} tools: {}",
                                tools.len(),
                                tools.join(", ")
                            )
                        };
                    }
                    Err(error) => {
                        desk.mcp_tools.clear();
                        desk.mcp_status = format!("MCP failed: {error}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn studio_body_key(
        &mut self,
        key: &str,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        self.note_editor_typing();
        let mods = &event.keystroke.modifiers;
        let command = mods.control || mods.platform;
        if command && key == "a" {
            self.studio.editor.select_all();
        } else if command && key == "c" {
            self.copy_text(&self.studio.editor.copy_text(), cx);
            self.studio.status = termy_x::trends_desk::copied_mark().into();
            cx.notify();
            return;
        } else if command && key == "x" {
            let cut = self.studio.editor.cut();
            if !cut.is_empty() {
                self.copy_text(&cut, cx);
                self.studio.status = termy_x::trends_desk::copied_mark().into();
            }
            self.studio.confirm_publish = false;
        } else if command && key == "v" {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                self.studio.editor.paste(text.as_ref());
                self.studio.confirm_publish = false;
            }
        } else if command && key == "z" {
            self.studio.editor.undo();
            self.studio.confirm_publish = false;
        } else if key == "backspace" && command {
            self.studio.editor.delete_word_backward();
            self.studio.confirm_publish = false;
        } else if key == "backspace" {
            self.studio.editor.backspace();
            self.studio.confirm_publish = false;
        } else if key == "delete" {
            self.studio.editor.delete();
            self.studio.confirm_publish = false;
        } else if let Some(motion) = studio_motion(key, command) {
            let lines = self.studio.layout.lines_for(&self.studio.editor.text);
            self.studio.editor.move_in(&lines, motion, mods.shift);
            cx.notify();
            return;
        } else if key == "enter" {
            self.studio.editor.insert("\n");
            self.studio.confirm_publish = false;
        } else if let Some(ch) = event.keystroke.key_char.as_deref()
            && !command
            && !ch.is_empty()
        {
            self.studio.editor.insert(ch);
            self.studio.confirm_publish = false;
        } else {
            return;
        }
        cx.notify();
    }

    pub fn is_focused(&self, window: &gpui_kit::Window) -> bool {
        self.focus_handle.is_focused(window) || self.search_focus.is_focused(window)
    }

    pub fn owns_edit_keys(&self) -> bool {
        self.field.is_some()
            || self.popout.as_ref().is_some_and(|pop| pop.open)
            || (self.surface == Surface::Draft
                && self
                    .list_pick
                    .as_deref()
                    .is_some_and(|pick| pick.starts_with("draft:")))
    }

    pub(crate) fn active_field_value(&self, field: Field) -> Option<&str> {
        Some(match field {
            Field::Focus => &self.focus_text,
            Field::ReplyAs => &self.settings.reply_as,
            Field::McpUrl => &self.settings.mcp_url,
            Field::McpTokenEnv => &self.settings.mcp_token_env,
            Field::Filter => &self.filter_text,
            Field::TopicName => &self.topic_name,
            Field::TopicDesc => &self.topic_desc,
            Field::Draft => &self.draft_text,
            Field::DailyAt => &self.settings.daily_at,
            Field::AiBase => &self.ai_base_text,
            Field::AiModel => &self.ai_model_text,
            Field::AiKey => &self.ai_key_text,
            Field::HermesBase => &self.hermes_base_text,
            Field::HermesModel => &self.hermes_model_text,
            Field::HermesKey => &self.hermes_key_text,
            Field::CustomBase => &self.settings.custom_base,
            Field::CustomModel => &self.settings.custom_model,
            Field::CustomKeyEnv => &self.settings.custom_key_env,
            Field::MapPointA => &self.dk.map.point_a,
            Field::MapPointB => &self.dk.map.point_b,
            Field::MapInput => &self.dk.input,
            Field::StudioTopic => &self.studio.topic,
            Field::StudioSubtopic => &self.studio.subtopic,
            Field::StudioIdea => &self.studio.idea,
            Field::StudioNotes => &self.studio.notes,
            Field::StudioQuote => &self.studio.quote_url,
            Field::StudioBody => return None,
            Field::OperatorLine => &self.dk.operator_draft,
        })
    }

    pub(crate) fn active_field_mut(&mut self, field: Field) -> Option<&mut String> {
        Some(match field {
            Field::Focus => &mut self.focus_text,
            Field::ReplyAs => &mut self.settings.reply_as,
            Field::McpUrl => &mut self.settings.mcp_url,
            Field::McpTokenEnv => &mut self.settings.mcp_token_env,
            Field::Filter => &mut self.filter_text,
            Field::TopicName => &mut self.topic_name,
            Field::TopicDesc => &mut self.topic_desc,
            Field::Draft => &mut self.draft_text,
            Field::DailyAt => &mut self.settings.daily_at,
            Field::AiBase => &mut self.ai_base_text,
            Field::AiModel => &mut self.ai_model_text,
            Field::AiKey => &mut self.ai_key_text,
            Field::HermesBase => &mut self.hermes_base_text,
            Field::HermesModel => &mut self.hermes_model_text,
            Field::HermesKey => &mut self.hermes_key_text,
            Field::CustomBase => &mut self.settings.custom_base,
            Field::CustomModel => &mut self.settings.custom_model,
            Field::CustomKeyEnv => &mut self.settings.custom_key_env,
            Field::MapPointA => &mut self.dk.map.point_a,
            Field::MapPointB => &mut self.dk.map.point_b,
            Field::MapInput => &mut self.dk.input,
            Field::StudioTopic => &mut self.studio.topic,
            Field::StudioSubtopic => &mut self.studio.subtopic,
            Field::StudioIdea => &mut self.studio.idea,
            Field::StudioNotes => &mut self.studio.notes,
            Field::StudioQuote => &mut self.studio.quote_url,
            Field::StudioBody => return None,
            Field::OperatorLine => &mut self.dk.operator_draft,
        })
    }

    pub fn paste_active_text(&mut self, text: &str) {
        if self.field == Some(Field::StudioBody) {
            self.studio.editor.paste(text);
            self.studio.confirm_publish = false;
            return;
        }
        if self.surface == Surface::Draft
            && self
                .list_pick
                .as_deref()
                .is_some_and(|pick| pick.starts_with("draft:"))
            && let Some(mut editor) = self.reply_edit.clone()
        {
            editor.paste(text);
            self.draft_text = editor.text.clone();
            self.reply_edit = Some(editor);
            return;
        }
        if let Some(field) = self.field
            && let Some(target) = self.active_field_mut(field)
        {
            let clean: String = text
                .chars()
                .filter(|ch| *ch != '\r' && *ch != '\n')
                .collect();
            let cap: usize = match field {
                Field::StudioIdea | Field::StudioNotes | Field::StudioTopic => 1000,
                Field::StudioQuote => 400,
                Field::OperatorLine => 280,
                _ => 240,
            };
            let take = cap.saturating_sub(target.chars().count());
            target.extend(clean.chars().take(take));
            self.after_field_edit(field);
            return;
        }
        if self.popout.as_ref().is_some_and(|pop| pop.open) {
            if let Some(mut editor) = self.reply_edit.clone() {
                editor.paste(text);
                let next = editor.text.clone();
                self.pop_caret = editor.caret;
                if let Some(pop) = self.popout.as_mut() {
                    pop.draft = next.clone();
                    let id = pop.card_id.clone();
                    self.card_replies
                        .insert(id, termy_x::trends_desk::ReplyPhase::Editing { text: next });
                }
                self.reply_edit = Some(editor);
            }
        } else if self.surface == Surface::Draft
            && let Some(mut editor) = self.reply_edit.clone()
        {
            editor.paste(text);
            self.draft_text = editor.text.clone();
            self.reply_edit = Some(editor);
        }
    }

    pub fn active_copy_text(&self) -> Option<String> {
        if self.field == Some(Field::StudioBody) {
            return Some(self.studio.editor.copy_text());
        }
        if let Some(field) = self.field {
            return self.active_field_value(field).map(str::to_string);
        }
        if self.popout.as_ref().is_some_and(|pop| pop.open) {
            return self
                .reply_edit
                .as_ref()
                .map(|editor| editor.copy_text())
                .or_else(|| self.popout.as_ref().map(|pop| pop.draft.clone()));
        }
        if self.surface == Surface::Draft {
            return self
                .reply_edit
                .as_ref()
                .map(|editor| editor.copy_text())
                .or_else(|| (!self.draft_text.is_empty()).then(|| self.draft_text.clone()));
        }
        None
    }

    pub fn select_all_active(&mut self) {
        if self.field == Some(Field::StudioBody) {
            self.studio.editor.select_all();
        } else if (self.popout.as_ref().is_some_and(|pop| pop.open)
            || self.surface == Surface::Draft)
            && let Some(mut editor) = self.reply_edit.clone()
        {
            editor.select_all();
            self.reply_edit = Some(editor);
        }
    }

    pub(crate) fn edit_active_field_key(
        &mut self,
        field: Field,
        key: &str,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        self.note_editor_typing();
        if field == Field::StudioBody {
            self.studio_body_key(key, event, cx);
            return true;
        }
        let mods = &event.keystroke.modifiers;
        let command = mods.control || mods.platform;
        if command && key == "v" {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                self.paste_active_text(text.as_ref());
            }
            cx.stop_propagation();
            cx.notify();
            return true;
        }
        if command && key == "c" {
            if let Some(text) = self.active_field_value(field).map(str::to_string) {
                self.copy_text(&text, cx);
                self.action_note = termy_x::trends_desk::copied_mark().into();
            }
            cx.stop_propagation();
            cx.notify();
            return true;
        }
        if command || key == "enter" {
            return false;
        }
        let Some(target) = self.active_field_mut(field) else {
            return false;
        };
        let cap: usize = match field {
            Field::StudioIdea | Field::StudioNotes | Field::StudioTopic => 1000,
            Field::StudioQuote => 400,
            Field::OperatorLine => 280,
            _ => 240,
        };
        if key == "backspace" {
            target.pop();
        } else if let Some(ch) = event.keystroke.key_char.as_deref()
            && !ch.is_empty()
            && ch.chars().all(|item| item != '\u{7f}')
        {
            if target.chars().count() < cap {
                target.push_str(ch);
            }
        } else {
            return false;
        }
        self.after_field_edit(field);
        cx.stop_propagation();
        cx.notify();
        true
    }

    pub(crate) fn sync_handle_from_opencli(&mut self, cx: &mut Context<Self>) {
        self.action_note = "Checking connected @handle via OpenCLI…".into();
        let bin = self.config.opencli_bin.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { detect_opencli_handle(&bin, &termy_x::io::SystemRunner) })
                .await;
            let _ = this.update(cx, |desk, cx| {
                match result {
                    Ok(handle) => {
                        desk.settings.reply_as = handle.clone();
                        if desk.writable {
                            let _ = desk.store.save_settings(&desk.settings);
                        }
                        desk.action_note = format!("Synced connected X handle: {handle}");
                    }
                    Err(error) => {
                        desk.action_note = format!("Could not detect @handle: {error}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draft must always have something to run on. The old guard refused to
    /// run until the user filled Topic/Idea/Notes, which read as "the button
    /// does not work".
    #[test]
    fn draft_always_has_a_source_until_the_niche_is_empty() {
        assert_eq!(draft_source("AI", "", "", ""), Ok("your idea"));
        assert_eq!(
            draft_source("", "the sponge trick", "", ""),
            Ok("your idea")
        );
        assert_eq!(
            draft_source("", "", "a story from today", ""),
            Ok("your idea")
        );
        assert_eq!(draft_source("", "", "", "AI"), Ok("your niche"));
        assert_eq!(draft_source("  ", "", "  ", "  law  "), Ok("your niche"));
        let empty = draft_source("", "", "", "");
        assert!(empty.is_err());
        assert!(
            empty
                .unwrap_err()
                .contains("Settings → WHAT YOU WRITE ABOUT")
        );
    }

    /// A send that takes a minute must never look frozen: the line ticks
    /// with real seconds, then explains what to check.
    #[test]
    fn publish_status_ticks_and_escalates() {
        let early = publish_status_line(3);
        assert!(early.contains("3s"), "{early}");
        assert!(
            !early.contains("usually"),
            "no lecture in the first seconds"
        );
        let middle = publish_status_line(40);
        assert!(
            middle.contains("40s") && middle.contains("20-60 seconds"),
            "{middle}"
        );
        let late = publish_status_line(90);
        assert!(late.contains("90s"), "{late}");
        assert!(
            late.contains("Chrome") && late.contains("3 minutes"),
            "the long wait names the thing to check: {late}"
        );
    }

    /// X refuses repeat text without saying much. The hint rides along with
    /// the failure so the fix is in the same sentence.
    #[test]
    fn failures_that_look_like_x_refusal_get_the_retry_hint() {
        let hint = publish_failure_hint("OpenCLI replied: Duplicate content detected");
        assert!(hint.contains("change a few words"), "{hint}");
        assert!(publish_failure_hint("Rate limit exceeded").contains("wait a minute"));
        assert!(
            publish_failure_hint("Connection refused").is_empty(),
            "a plain network error needs no anti-spam lecture"
        );
    }
}
