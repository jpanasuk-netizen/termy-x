//! Create Post canvas. Split from the studio module so the file stays under
//! the line budget. Drafts only; this view never publishes by itself.

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::draft_edit::ReplyEditor;
use termy_x::trends_desk::{
    ATTENTION_SOURCE, DraftSurface, FormatBucket, HOOK_FRAMES, PRE_POST_QUESTIONS, PostMethod,
    SOURCE_LABEL, STANLEY_REF_LABEL, StudioQuality, VIDEO_NOTES, analyze_post_quality,
    attention_cues, cues_covered, cycle_hook_id, cycle_stanley_format, guardrail_flags, hook_by_id,
    hook_row_label, like_gap_line, looks_like_video, presentation_read, repetition_note,
    signal_rows, stanley_by_number, stanley_row_label,
};

use super::super::{Field, button};
use super::*;

impl super::super::TrendsDesk {
    pub(crate) fn studio_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let s = &self.studio;
        let is_thread =
            s.method.is_thread() || s.editor.text.lines().any(|line| line.trim() == "---");
        let quality: StudioQuality = analyze_post_quality(&s.editor.text, is_thread);
        let caret = s.editor.caret;
        let editing_body = self.field == Some(Field::StudioBody);

        let mut method_row = div().flex().flex_wrap().gap(px(6.0));
        for method in PostMethod::ALL {
            let active = s.method == method;
            method_row = method_row.child(button(
                SharedString::from(format!("studio-method-{}", method.id())),
                method.label(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.method = method;
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ));
        }

        let mut tone_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for tone in ["Smart", "Spicy", "Funny", "Question", "Supportive"] {
            let active = s.tone.eq_ignore_ascii_case(tone);
            tone_row = tone_row.child(button(
                SharedString::from(format!("studio-tone-{tone}")),
                tone,
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.tone = tone.into();
                    cx.notify();
                }),
            ));
        }
        tone_row = tone_row
            .child(button(
                "studio-hook-prev",
                "‹",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-hook-next",
                hook_row_label(s.hook_id),
                s.hook_id.is_some(),
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, 1);
                    cx.notify();
                }),
            ));

        let mut bucket_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for &bucket in FormatBucket::ALL {
            let active = s.format_bucket == bucket;
            bucket_row = bucket_row.child(button(
                SharedString::from(format!("studio-bucket-{}", bucket.id())),
                bucket.label(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.format_bucket = bucket;
                    if let Some(num) = this.studio.stanley_format
                        && stanley_by_number(num)
                            .is_some_and(|fmt| bucket != FormatBucket::Any && fmt.bucket != bucket)
                    {
                        this.studio.stanley_format = None;
                    }
                    cx.notify();
                }),
            ));
        }
        let active_bucket = s.format_bucket;
        bucket_row = bucket_row
            .child(button(
                "studio-stanley-prev",
                "‹",
                false,
                cx.listener(move |this, _, _, cx| {
                    this.studio.stanley_format =
                        cycle_stanley_format(active_bucket, this.studio.stanley_format, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-stanley-next",
                stanley_row_label(active_bucket, s.stanley_format),
                s.stanley_format.is_some(),
                cx.listener(move |this, _, _, cx| {
                    this.studio.stanley_format =
                        cycle_stanley_format(active_bucket, this.studio.stanley_format, 1);
                    cx.notify();
                }),
            ));

        let gen_row = div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(button(
                "studio-gen-angles",
                if s.generating {
                    "Drafting…"
                } else if s.method.is_thread() {
                    "Draft Thread"
                } else {
                    "Draft 3 Angles"
                },
                true,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Angles, cx);
                }),
            ))
            .child(button(
                "studio-gen-hooks",
                "3 Hooks Only",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Hooks, cx);
                }),
            ))
            .child(button(
                "studio-gen-sharpen",
                "Sharpen Draft",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Sharpen, cx);
                }),
            ))
            .child(button(
                "studio-insert-sep",
                "+ --- Thread Split",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor.insert("\n---\n");
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-clear",
                "Clear",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor = ReplyEditor::new("");
                    this.studio.variants.clear();
                    this.studio.media.clear();
                    this.studio.quote_url.clear();
                    this.studio.confirm_publish = false;
                    this.studio.published_url = None;
                    this.studio.status = "Cleared Studio editor.".into();
                    cx.notify();
                }),
            ));

        // The one-click rewrite engine. Each runs on the editor's text and
        // replaces it; the guard explains itself when the box is empty.
        let rewrite_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(TX_MUTED))
                    .child("Rewrite:"),
            )
            .children(termy_x::trends_desk::rewrite::RewriteKind::ALL.map(|kind| {
                let mode = match kind {
                    termy_x::trends_desk::rewrite::RewriteKind::Punchier => StudioGenMode::Punchier,
                    termy_x::trends_desk::rewrite::RewriteKind::DeSlop => StudioGenMode::DeSlop,
                    termy_x::trends_desk::rewrite::RewriteKind::SparkReplies => {
                        StudioGenMode::SparkReplies
                    }
                    termy_x::trends_desk::rewrite::RewriteKind::ThreadToLong => {
                        StudioGenMode::ThreadToLong
                    }
                    termy_x::trends_desk::rewrite::RewriteKind::LongToThread => {
                        StudioGenMode::LongToThread
                    }
                };
                button(
                    SharedString::from(format!("studio-rewrite-{}", kind.label())),
                    kind.label(),
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.studio_generate(mode, cx);
                    }),
                )
            }));

        let mut variant_bar = div().flex().flex_wrap().gap(px(6.0));
        if s.variants.len() > 1 {
            for (idx, _v) in s.variants.iter().enumerate() {
                variant_bar = variant_bar.child(button(
                    SharedString::from(format!("studio-var-{idx}")),
                    format!("Angle {}", idx + 1),
                    s.active_variant == idx,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(chosen) = this.studio.variants.get(idx).cloned() {
                            this.studio.active_variant = idx;
                            this.studio.editor = ReplyEditor::new(&chosen);
                            this.studio.confirm_publish = false;
                            cx.notify();
                        }
                    }),
                ));
            }
        }

        let editor_box = div()
            .id("desk-studio-body")
            .w_full()
            .min_w(px(0.0))
            .min_h(px(120.0))
            .px(px(12.0))
            .py(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_INPUT))
            .border_1()
            .border_color(rgb(if editing_body { AC_CYAN } else { BD_FOCUS }))
            .cursor_text()
            .child(if s.editor.text.is_empty() && !editing_body {
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(TX_MUTED))
                    .child("Click here to write your X post, or press 'Draft 3 Angles' above…")
                    .into_any_element()
            } else {
                self.studio_body_canvas(&s.editor.text, &caret, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.field = Some(Field::StudioBody);
                    this.focus_root_after_click(window, cx);
                    let index = this.studio.layout.hit(
                        &this.studio.editor.text,
                        event.position.x.into(),
                        event.position.y.into(),
                    );
                    let lines = this.studio.layout.lines_for(&this.studio.editor.text);
                    this.studio.editor.click_index(
                        &lines,
                        index,
                        event.click_count.max(1),
                        event.modifiers.shift,
                    );
                    this.studio.dragging = event.click_count <= 1 && !event.modifiers.shift;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.studio.dragging && event.pressed_button == Some(MouseButton::Left) {
                    let index = this.studio.layout.hit(
                        &this.studio.editor.text,
                        event.position.x.into(),
                        event.position.y.into(),
                    );
                    this.studio.editor.drag_index(index);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseUpEvent, _, cx| {
                    if this.studio.dragging {
                        this.studio.dragging = false;
                        cx.notify();
                    }
                }),
            );

        let count_line = if is_thread {
            format!(
                "Thread · {} parts · max {}/280 weighted chars · {} words opener",
                quality.parts, quality.max_part_chars, quality.words
            )
        } else {
            format!(
                "{}/280 weighted chars · {} words",
                quality.max_part_chars, quality.words
            )
        };

        let mut coach = {
            let pre = termy_x::trends_desk::post_studio::preflight_score(&quality);
            let worst = pre.fixes.first().cloned().unwrap_or_default();
            let headline = if pre.fixes.is_empty() {
                format!("Preflight {}/100 — {}", pre.score, pre.verdict)
            } else {
                format!("Preflight {}/100 — {} — {}", pre.score, pre.verdict, worst)
            };
            section_box()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(
                                    if quality.over_limit
                                        || quality.has_brackets
                                        || quality.has_guardrail_risk
                                    {
                                        AC_ERROR
                                    } else if pre.score >= 80 {
                                        AC_OK
                                    } else {
                                        AC_GOLD
                                    },
                                ))
                                .child(headline),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgb(if quality.over_limit { AC_ERROR } else { TX_SECONDARY }))
                                .child(count_line),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(TX_SECONDARY))
                        .whitespace_normal()
                        .child(format!(
                            "{}  ·  0.25s <=12w {}  ·  Save structure {}",
                            quality.dan_koe.marks(),
                            if quality.vibe_short_hook { "✓" } else { "trim" },
                            if quality.save_ready { "✓" } else { "optional" }
                        )),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(AC_CYAN))
                        .whitespace_normal()
                        .child(match (quality.matched_hook_id, quality.matched_hook_name) {
                            (Some(id), Some(name)) => {
                                format!("Ben Chan Hook match: #{id:02} {name} ✓")
                            }
                            _ => "Ben Chan Hook: optional — click Hook selector above to frame an opener.".into(),
                        }),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(TX_SECONDARY))
                        .whitespace_normal()
                        .child(presentation_read(&s.editor.text).line(s.editor.text.trim().is_empty())),
                )
        };
        let audience = self.dk.operator.profile.audience.trim();
        if !audience.is_empty() {
            let shown: String = audience.chars().take(90).collect();
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(format!("Writing for: {shown}")),
            );
        }
        let video = self.studio.video_notes
            || s.media
                .iter()
                .any(|path| looks_like_video(&path.to_string_lossy()));
        let flags = guardrail_flags(&s.editor.text, None, DraftSurface::Post);
        let show_table = self.studio.show_signal_table;
        let checks = self.studio.pre_post;
        coach = coach
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(SOURCE_LABEL),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(like_gap_line()),
            );
        let mut questions = div().flex().flex_wrap().gap(px(6.0));
        for (index, question) in PRE_POST_QUESTIONS.iter().enumerate() {
            let on = checks[index];
            questions = questions.child(button(
                SharedString::from(format!("studio-pre-{index}")),
                format!("{} {question}", if on { "Yes" } else { "Ask" }),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.studio.pre_post[index] = !this.studio.pre_post[index];
                    cx.notify();
                }),
            ));
        }
        coach = coach.child(questions).child(button(
            "studio-signal-table",
            if show_table {
                "Hide reference weights"
            } else {
                "Show reference weights"
            },
            show_table,
            cx.listener(|this, _, _, cx| {
                this.studio.show_signal_table = !this.studio.show_signal_table;
                cx.notify();
            }),
        ));
        if show_table {
            for line in signal_rows() {
                coach = coach.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(TX_MUTED))
                        .whitespace_normal()
                        .child(line),
                );
            }
        }
        for flag in flags {
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(flag.line),
            );
        }
        coach = coach.child(button(
            "studio-video-notes",
            if video {
                "Video notes on"
            } else {
                "Video notes"
            },
            video,
            cx.listener(|this, _, _, cx| {
                this.studio.video_notes = !this.studio.video_notes;
                cx.notify();
            }),
        ));
        if video {
            for note in VIDEO_NOTES {
                coach = coach.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(TX_SECONDARY))
                        .whitespace_normal()
                        .child((*note).to_string()),
                );
            }
        }
        let image_brief = self
            .operator_angle_id()
            .and_then(|id| {
                self.dk
                    .operator
                    .package_for(&id)
                    .map(|package| package.image_brief.clone())
            })
            .unwrap_or_default();
        let cues = attention_cues(&s.editor.text, &image_brief);
        let (covered, total) = cues_covered(&cues);
        coach = coach
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(ATTENTION_SOURCE),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(format!(
                        "{covered} of {total} attention cues read from this draft. Not a forecast."
                    )),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_MUTED))
                    .whitespace_normal()
                    .child(repetition_note()),
            );
        for cue in cues.iter().filter(|cue| !cue.hit) {
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(cue.line.clone()),
            );
        }
        let mut frames = div().flex().flex_wrap().gap(px(6.0));
        for frame in HOOK_FRAMES {
            let text = frame.frame.to_string();
            let name = frame.name;
            frames = frames.child(button(
                SharedString::from(format!("studio-frame-{}", frame.study)),
                frame.name,
                false,
                cx.listener(move |this, _, _, cx| {
                    this.studio.idea = text.clone();
                    this.studio.status = format!("{name} is in the idea line. It does not post.");
                    cx.notify();
                }),
            ));
        }
        coach = coach.child(frames);
        for tip in &quality.tips {
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(
                        if tip.contains("bracketed")
                            || tip.contains("exceeds")
                            || tip.contains("short")
                        {
                            AC_GOLD
                        } else {
                            TX_SECONDARY
                        },
                    ))
                    .child(format!("• {tip}")),
            );
        }

        let publish_label = if s.publishing {
            "Publishing…"
        } else if s.confirm_publish {
            "Confirm Publish Now →"
        } else if is_thread {
            "Publish Thread to X"
        } else {
            "Publish to X"
        };

        let publish_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "studio-media-pick",
                        if s.media.is_empty() {
                            "Attach Images".into()
                        } else {
                            format!("Images ({})", s.media.len())
                        },
                        !s.media.is_empty(),
                        cx.listener(|this, _, _, cx| {
                            this.studio_pick_images(cx);
                        }),
                    ))
                    .children((!s.media.is_empty()).then(|| {
                        button(
                            "studio-media-clear",
                            "Clear img",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.media.clear();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(button(
                        "studio-save-draft",
                        "Save to Drafts",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.studio_save_draft(cx);
                        }),
                    ))
                    .child(button(
                        "studio-copy",
                        "Copy",
                        false,
                        cx.listener(|this, _, _, cx| {
                            let text = this.studio.editor.text.clone();
                            this.copy_text(&text, cx);
                            this.studio.status = termy_x::trends_desk::copied_mark().into();
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(s.confirm_publish.then(|| {
                        button(
                            "studio-publish-cancel",
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.confirm_publish = false;
                                this.studio.status =
                                    "Publish cancelled. Nothing was posted.".into();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(
                        div()
                            .id("studio-publish-btn")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(rgb(if s.confirm_publish { AC_GOLD } else { AC_CYAN }))
                            .text_size(px(14.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TX_INVERSE))
                            .cursor_pointer()
                            .child(publish_label)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.studio_publish_click(cx);
                                    cx.stop_propagation();
                                }),
                            ),
                    ),
            );

        let audience_line = if self.dk.map.point_a.is_empty() && self.dk.map.point_b.is_empty() {
            "Tip: Fill Content Map (Point A → Point B) so Studio tailors every post to your audience.".to_string()
        } else {
            format!(
                "Audience: {}  →  {}",
                studio_clip(&self.dk.map.point_a, 42),
                studio_clip(&self.dk.map.point_b, 42)
            )
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_CYAN))
                    .child("Write"),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(
                        "Type your post below, or press Draft and it writes for you — straight away, no setup needed.",
                    ),
            )
            .children((!s.status.is_empty() || s.publishing).then(|| {
                // While a publish runs the status line is live: seconds tick
                // up and the message escalates, so a 60-second send never
                // looks frozen.
                let text = if s.publishing {
                    publish_status_line(
                        s.publish_started
                            .map(|started| started.elapsed().as_secs())
                            .unwrap_or(0),
                    )
                } else {
                    s.status.clone()
                };
                div()
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .bg(rgb(BG_ACTIVE))
                    .text_size(px(13.0))
                    .text_color(rgb(if s.publishing { AC_CYAN } else { AC_GOLD }))
                    .whitespace_normal()
                    .child(text)
            }))
            .children(s.published_url.as_ref().map(|url| {
                let open_url = url.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(AC_OK))
                            .child(format!("Live: {url}")),
                    )
                    .child(button(
                        "studio-open-live",
                        "Open post",
                        false,
                        cx.listener(move |_, _, _, _| {
                            let _ = webbrowser::open(&open_url);
                        }),
                    ))
                    .into_any_element()
            }))
            // The main loop: draft buttons, then the editor. Everything else
            // is optional and folded below.
            .child(gen_row)
            .child(rewrite_row)
            .child(variant_bar)
            .child(editor_box)
            .child(coach)
            .child(publish_row)
            .child(button(
                "studio-toggle-options",
                if s.show_options {
                    "Hide options"
                } else {
                    "More options — goal, idea, method, tone, hook"
                },
                s.show_options,
                cx.listener(|this, _, _, cx| {
                    this.studio.show_options = !this.studio.show_options;
                    cx.notify();
                }),
            ))
            .children(s.show_options.then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        section_box()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(TX_PRIMARY))
                                    .child("Idea & angle"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(6.0))
                                    .child(self.field_chip(
                                        "studio-topic",
                                        "Topic",
                                        &s.topic,
                                        Field::StudioTopic,
                                        cx,
                                    ))
                                    .child(self.field_chip(
                                        "studio-idea",
                                        "Core idea",
                                        &s.idea,
                                        Field::StudioIdea,
                                        cx,
                                    ))
                                    .child(self.field_chip(
                                        "studio-notes",
                                        "Proof / Notes",
                                        &s.notes,
                                        Field::StudioNotes,
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(self.field_chip(
                                        "studio-quote-url",
                                        "Quote URL (optional)",
                                        &s.quote_url,
                                        Field::StudioQuote,
                                        cx,
                                    ))
                                    .children((!s.quote_url.trim().is_empty()).then(|| {
                                        button(
                                            "studio-quote-clear",
                                            "Clear quote",
                                            false,
                                            cx.listener(|this, _, _, cx| {
                                                this.studio.quote_url.clear();
                                                this.studio.confirm_publish = false;
                                                cx.notify();
                                            }),
                                        )
                                    }))
                                    .children((!s.quote_url.trim().is_empty()).then(|| {
                                        button(
                                            "studio-pull-replies",
                                            "Pull first replies",
                                            false,
                                            cx.listener(|this, _, _, cx| {
                                                this.studio_pull_replies(cx);
                                            }),
                                        )
                                    })),
                            )
                            .children((!s.quote_url.trim().is_empty()).then(|| {
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(AC_CYAN))
                                    .child(format!(
                                        "{}: {}",
                                        if s.method == PostMethod::QuoteTake {
                                            "Publishing as quote tweet of"
                                        } else {
                                            "Reference link (switch Method to Quote take to quote-tweet)"
                                        },
                                        s.quote_url
                                    ))
                            }))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(TX_MUTED))
                                    .whitespace_normal()
                                    .child(audience_line),
                            ),
                    )
                    .child(
                        section_box()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(TX_PRIMARY))
                                    .child("Method, hook & packaging"),
                            )
                            .child(method_row)
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(TX_SECONDARY))
                                    .whitespace_normal()
                                    .child(s.method.short_help().to_string()),
                            )
                            .child(tone_row)
                            .child(bucket_row)
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(TX_MUTED))
                                    .whitespace_normal()
                                    .child(match s.stanley_format.and_then(stanley_by_number) {
                                        Some(fmt) => format!(
                                            "{STANLEY_REF_LABEL} · #{}: {} — {}",
                                            fmt.number, fmt.name, fmt.why_it_works
                                        ),
                                        None => format!(
                                            "{STANLEY_REF_LABEL} · {}",
                                            s.format_bucket.ref_benchmark()
                                        ),
                                    }),
                            )
                            .children(
                                s.hook_id
                                    .and_then(hook_by_id)
                                    .map(|h| {
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(rgb(AC_GOLD))
                                            .whitespace_normal()
                                            .child(format!(
                                                "Hook #{:02} ({}) template: {}",
                                                h.id, h.name, h.template
                                            ))
                                    }),
                            ),
                    )
                    .into_any_element()
            }))
            .into_any_element()
    }
}
