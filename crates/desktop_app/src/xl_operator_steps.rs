//! Equation step panels. Same module family as the Equation tab so the desk
//! file stays under the line budget. Nothing here posts.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::{
    PASCIO_MIX, PRESENTATION_KEYS, SCALE_NOTE, SOURCE_LABEL, STANLEY_REF_LABEL, TRIGGER_KEYS,
    WATCH_PLATFORMS, group_topics, hand_run_block, image_attention_line, image_brief_ok,
    image_brief_words, like_gap_line, presentation_read, read_outlier, recommend_three_formats,
    signal_rows, studio_seed,
};

use super::super::super::design::*;
use super::super::super::{Field, button};
use super::super::{OperatorSlot, muted, panel};
use super::clip_head;

impl super::super::super::TrendsDesk {
    pub(super) fn operator_outliers(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let board = &self.dk.operator;
        let platform = if self.dk.watch_platform.trim().is_empty() {
            "X".to_string()
        } else {
            self.dk.watch_platform.clone()
        };
        let mut watches = div().flex().flex_col().gap(px(4.0));
        for (index, account) in board.watchlist.iter().enumerate() {
            let handle = account.handle.clone();
            watches = watches.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(format!(
                        "@{} · {} · {}",
                        account.handle, account.platform, account.url
                    )))
                    .child(button(
                        SharedString::from(format!("desk-eq-watch-del-{index}")),
                        "Remove",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.remove_watch(index);
                            this.dk.note = format!(
                                "Removed @{handle} from the watchlist. Nothing was unfollowed."
                            );
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        let groups = group_topics(&board.outliers);
        let mut group_row = div().flex().flex_wrap().gap(px(8.0));
        for group in &groups {
            let topic = group.topic.clone();
            group_row = group_row.child(button(
                SharedString::from(format!("desk-eq-topic-{}", group.topic)),
                format!("{} · {}", group.topic, group.count),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    this.dk.angle_topic = topic.clone();
                    this.dk.operator_step = 3;
                    this.dk.note = "Topic copied into the angle. Add what only you can say.".into();
                    cx.notify();
                }),
            ));
        }
        let outlier_len = board.outliers.len();
        let shown = outlier_len.min(12);
        let watch_count = board.watchlist.len();
        let flagged = board.flagged_count();
        let hand_done = board.hand_run;
        let block = hand_run_block(board).unwrap_or("Ready to mark the hand run.");
        let outlier_rows: Vec<_> = board
            .outliers
            .iter()
            .take(12)
            .enumerate()
            .map(|(index, outlier)| {
                let read = read_outlier(outlier);
                let usual = outlier
                    .account_usual
                    .as_ref()
                    .filter(|figure| figure.as_measured().is_some())
                    .map_or(String::new(), |figure| figure.value.to_string());
                let count = outlier
                    .post_count
                    .as_ref()
                    .map_or(String::new(), |figure| figure.value.to_string());
                (
                    index,
                    outlier.account.clone(),
                    outlier.metric.clone(),
                    count,
                    read.reason,
                    outlier.topic.clone(),
                    outlier.url.clone(),
                    usual,
                )
            })
            .collect();
        let mut rows = div().flex().flex_col().gap(px(8.0));
        for (index, account, metric, count, reason, topic, url, usual) in outlier_rows {
            rows = rows.child(
                panel()
                    .child(muted(format!("@{account} · {metric} {count} · {reason}")))
                    .child(muted(url.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(self.op_chip(
                                format!("desk-eq-ot-{index}"),
                                "Topic",
                                &topic,
                                OperatorSlot::OutlierEditTopic(index),
                                cx,
                            ))
                            .child(self.op_chip(
                                format!("desk-eq-ou-{index}"),
                                "Account usual",
                                &usual,
                                OperatorSlot::OutlierEditUsual(index),
                                cx,
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-ocopy-{index}")),
                                "Copy link",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.copy_text(&url, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-eq-odel-{index}")),
                                "Remove",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.remove_outlier(index);
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Watchlist {watch_count}/10. Flagged {flagged}. A post flags only at 3x a measured account average."
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "desk-eq-platform",
                        format!("Platform: {platform}"),
                        false,
                        cx.listener(|this, _, _, cx| {
                            let current = if this.dk.watch_platform.trim().is_empty() {
                                "X".to_string()
                            } else {
                                this.dk.watch_platform.clone()
                            };
                            let pos = WATCH_PLATFORMS
                                .iter()
                                .position(|item| item.eq_ignore_ascii_case(&current))
                                .unwrap_or(0);
                            this.dk.watch_platform =
                                WATCH_PLATFORMS[(pos + 1) % WATCH_PLATFORMS.len()].to_string();
                            cx.notify();
                        }),
                    ))
                    .child(self.op_chip(
                        "desk-eq-wh".into(),
                        "Handle",
                        &self.dk.watch_handle,
                        OperatorSlot::WatchHandle,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-wu".into(),
                        "Link",
                        &self.dk.watch_url,
                        OperatorSlot::WatchUrl,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-watch-add",
                        "Add to watchlist",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_watch();
                            cx.notify();
                        }),
                    )),
            )
            .child(watches)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-ourl".into(),
                        "Outlier link",
                        &self.dk.outlier_url,
                        OperatorSlot::OutlierUrl,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-otopic".into(),
                        "Topic",
                        &self.dk.outlier_topic,
                        OperatorSlot::OutlierTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-ocount".into(),
                        "Post number",
                        &self.dk.outlier_count,
                        OperatorSlot::OutlierCount,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-ousual".into(),
                        "Account usual",
                        &self.dk.outlier_usual,
                        OperatorSlot::OutlierUsual,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-outlier-add",
                        "Save outlier",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_outlier();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-vault",
                        "Pull swipe file",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_import_vault();
                            cx.notify();
                        }),
                    )),
            )
            .child(muted(
                "Digits only, like 12000. Leave the usual blank if you have not read it. That post stays unflagged.",
            ))
            .child(group_row)
            .child(rows)
            .child(if outlier_len > shown {
                muted(format!(
                    "Showing {shown} of {outlier_len}. The rest stay saved."
                ))
            } else {
                muted("")
            })
            .child(muted(block))
            .child(button(
                "desk-eq-hand",
                if hand_done {
                    "Hand run done"
                } else {
                    "Mark the hand run"
                },
                hand_done,
                cx.listener(|this, _, _, cx| {
                    this.commit_operator_draft();
                    match this.dk.operator.mark_hand_run() {
                        Ok(()) => {
                            this.dk.note =
                                "Hand run saved. The Sunday check stays off until you say OK."
                                    .into();
                            this.finish_operator_edit();
                        }
                        Err(error) => this.dk.note = error,
                    }
                    cx.notify();
                }),
            ))
            .into_any_element()
    }

    pub(super) fn operator_angles(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let angle_id = self.operator_angle_id();
        let selected = angle_id.as_deref().and_then(|id| {
            self.dk
                .operator
                .angles
                .iter()
                .find(|angle| angle.id == id)
                .cloned()
        });
        let mut list = div().flex().flex_wrap().gap(px(8.0));
        for angle in &self.dk.operator.angles {
            let id = angle.id.clone();
            let on = angle_id.as_deref() == Some(angle.id.as_str());
            list = list.child(button(
                SharedString::from(format!("desk-eq-ang-{}", angle.id)),
                clip_head(&angle.topic, 32),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    this.dk.operator_angle = id.clone();
                    cx.notify();
                }),
            ));
        }
        let mut block = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Favor a how-to, a beginner guide, or a step by step. The funnel is the job of the post.",
            ))
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-atopic".into(),
                        "New topic",
                        &self.dk.angle_topic,
                        OperatorSlot::AngleTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-aonly".into(),
                        "Only I",
                        &self.dk.angle_only,
                        OperatorSlot::AngleOnly,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-aproof",
                        self.dk.angle_proof.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_proof = this.dk.angle_proof.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-afunnel",
                        self.dk.angle_funnel.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_funnel = this.dk.angle_funnel.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-ashape",
                        self.dk.angle_shape.label(),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.dk.angle_shape = this.dk.angle_shape.cycle();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-aadd",
                        "Add angle",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_angle();
                            cx.notify();
                        }),
                    )),
            );
        if let Some(angle) = selected {
            let id = angle.id.clone();
            let topic = angle.topic.clone();
            let only = angle.only_i.clone();
            let proof = angle.proof.label();
            let funnel = angle.funnel.label();
            let shape = angle.shape.label();
            let remove_id = id.clone();
            let ideas_id = id.clone();
            let write_id = id.clone();
            block = block.child(
                panel()
                    .child(muted(format!("{shape} · {proof} · {funnel}")))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(self.op_chip(
                                "desk-eq-sel-topic".into(),
                                "Topic",
                                &topic,
                                OperatorSlot::SelectedTopic,
                                cx,
                            ))
                            .child(self.op_chip(
                                "desk-eq-sel-only".into(),
                                "Only I",
                                &only,
                                OperatorSlot::SelectedOnly,
                                cx,
                            ))
                            .child(button(
                                "desk-eq-sel-proof",
                                proof,
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                        angle.proof = angle.proof.cycle();
                                    }
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "desk-eq-sel-funnel",
                                funnel,
                                false,
                                cx.listener({
                                    let id = remove_id.clone();
                                    move |this, _, _, cx| {
                                        this.commit_operator_draft();
                                        if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                            angle.funnel = angle.funnel.cycle();
                                        }
                                        this.finish_operator_edit();
                                        cx.notify();
                                    }
                                }),
                            ))
                            .child(button(
                                "desk-eq-sel-shape",
                                shape,
                                false,
                                cx.listener({
                                    let id = ideas_id;
                                    move |this, _, _, cx| {
                                        this.commit_operator_draft();
                                        if let Some(angle) = this.dk.operator.angle_mut(&id) {
                                            angle.shape = angle.shape.cycle();
                                        }
                                        this.finish_operator_edit();
                                        cx.notify();
                                    }
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(button(
                                "desk-eq-to-ideas",
                                "Add to Ideas",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.dk.operator_angle = write_id.clone();
                                    this.operator_send_angle_to_ideas();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "desk-eq-to-write",
                                "Draft in Write",
                                true,
                                cx.listener({
                                    let id = remove_id.clone();
                                    move |this, _, _, cx| {
                                        this.dk.operator_angle = id.clone();
                                        let angle = this
                                            .dk
                                            .operator
                                            .angles
                                            .iter()
                                            .find(|angle| angle.id == id)
                                            .cloned();
                                        if let Some(angle) = angle {
                                            let package =
                                                this.dk.operator.package_for(&angle.id).cloned();
                                            let text = studio_seed(&angle, package.as_ref());
                                            let topic = angle.topic;
                                            this.open_operator_draft(&text, &topic, false, cx);
                                        }
                                    }
                                }),
                            ))
                            .child(button(
                                "desk-eq-ang-del",
                                "Remove angle",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.commit_operator_draft();
                                    this.dk.operator.remove_angle(&remove_id);
                                    this.dk.operator_angle.clear();
                                    this.dk.note = "Angle removed.".into();
                                    this.finish_operator_edit();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        block.into_any_element()
    }

    pub(super) fn operator_package(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(angle_id) = self.operator_angle_id() else {
            return muted("Add an angle first. Packaging hangs off an angle.").into_any_element();
        };
        let Some(package) = self.dk.operator.package_for(&angle_id).cloned() else {
            let id = angle_id;
            return div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(muted(
                    "5 titles, one image line, 3 hooks, a promise, and a CTA matched to the funnel.",
                ))
                .child(button(
                    "desk-eq-pack-start",
                    "Start the package",
                    true,
                    cx.listener(move |this, _, _, cx| {
                        this.commit_operator_draft();
                        match this.dk.operator.ensure_package(&id) {
                            Ok(()) => {
                                this.dk.note = "Package started. Fill it in your words.".into();
                                this.finish_operator_edit();
                            }
                            Err(error) => this.dk.note = error,
                        }
                        cx.notify();
                    }),
                ))
                .into_any_element();
        };
        let mut titles = div().flex().flex_wrap().gap(px(8.0));
        for index in 0..package.titles.len() {
            let value = package.titles.get(index).cloned().unwrap_or_default();
            titles = titles.child(self.op_chip(
                format!("desk-eq-title-{index}"),
                &format!("Title {}", index + 1),
                &value,
                OperatorSlot::Title(index),
                cx,
            ));
        }
        let mut hooks = div().flex().flex_wrap().gap(px(8.0));
        for index in 0..package.hooks.len() {
            let value = package.hooks.get(index).cloned().unwrap_or_default();
            hooks = hooks.child(self.op_chip(
                format!("desk-eq-hook-{index}"),
                &format!("Hook {}", index + 1),
                &value,
                OperatorSlot::Hook(index),
                cx,
            ));
        }
        let mut triggers = div().flex().flex_wrap().gap(px(8.0));
        for (key, label) in TRIGGER_KEYS {
            let on = package.triggers.get(key);
            let key = *key;
            triggers = triggers.child(button(
                SharedString::from(format!("desk-eq-trig-{key}")),
                *label,
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    if let Some(id) = this.operator_angle_id()
                        && let Some(package) = this.dk.operator.package_mut(&id)
                    {
                        package.triggers.toggle(key);
                    }
                    this.finish_operator_edit();
                    cx.notify();
                }),
            ));
        }
        let image_live = if self.field == Some(Field::OperatorLine)
            && self.dk.operator_slot == Some(OperatorSlot::Image)
        {
            self.dk.operator_draft.as_str()
        } else {
            package.image_brief.as_str()
        };
        let words = image_brief_words(image_live);
        let image_line = if image_brief_ok(image_live) {
            format!("Image line: {words} words. One concept, readable on a phone.")
        } else if words == 0 {
            "Image line is empty. Five words or fewer, one concept.".to_string()
        } else {
            format!("Image line is {words} words. Cut it to 5 or fewer.")
        };
        let stack = package.triggers.stacked();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Triggers stacked: {stack}. Two or more is the target. {}.",
                if package.is_ready() {
                    "This package is filled"
                } else {
                    "Still open"
                }
            )))
            .child(titles)
            .child(self.op_chip(
                "desk-eq-image".into(),
                "Image line",
                &package.image_brief,
                OperatorSlot::Image,
                cx,
            ))
            .child(muted(image_line))
            .child(muted(image_attention_line(image_live)))
            .child(hooks)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-promise".into(),
                        "Promise",
                        &package.promise,
                        OperatorSlot::Promise,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-cta".into(),
                        "CTA",
                        &package.cta,
                        OperatorSlot::Cta,
                        cx,
                    )),
            )
            .child(triggers)
            .into_any_element()
    }

    pub(super) fn operator_presentation(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(angle_id) = self.operator_angle_id() else {
            return muted("Add an angle, then check the draft.").into_any_element();
        };
        let Some(package) = self.dk.operator.package_for(&angle_id) else {
            return muted("Start the package first. The checks sit on it.").into_any_element();
        };
        let seed = self
            .dk
            .operator
            .angles
            .iter()
            .find(|angle| angle.id == angle_id)
            .map_or(String::new(), |angle| studio_seed(angle, Some(package)));
        let read = presentation_read(&seed);
        let mut checks = div().flex().flex_col().gap(px(6.0));
        for (key, label) in PRESENTATION_KEYS {
            let on = package.presentation.get(key);
            let key = *key;
            checks = checks.child(button(
                SharedString::from(format!("desk-eq-pres-{key}")),
                format!("{} {}", if on { "Yes" } else { "Not yet" }, label),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.commit_operator_draft();
                    if let Some(id) = this.operator_angle_id()
                        && let Some(package) = this.dk.operator.package_mut(&id)
                    {
                        package.presentation.toggle(key);
                    }
                    this.finish_operator_edit();
                    cx.notify();
                }),
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Tick these yourself. The line under them is a read of the draft, not a measurement, and it does not tick the boxes.",
            ))
            .child(checks)
            .child(muted(read.line(seed.trim().is_empty())))
            .into_any_element()
    }

    pub(super) fn operator_team(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let mut rows = div().flex().flex_col().gap(px(8.0));
        for row in &self.dk.operator.skills {
            let kind = row.kind;
            let plan = row.plan;
            rows = rows.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(kind.label()))
                    .child(button(
                        SharedString::from(format!("desk-eq-skill-{}", kind.label())),
                        plan.label(),
                        plan != termy_x::trends_desk::SkillPlan::Learn,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.cycle_skill(kind);
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(
                "Learn, hire, or already covered. Clicking any row marks the audit looked-at. Learn is a real answer.",
            ))
            .child(muted(SCALE_NOTE))
            .child(rows)
            .into_any_element()
    }

    pub(super) fn operator_sunday(
        &self,
        show_blocks: bool,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let weekly = self.dk.operator.weekly_ok;
        let ending = self
            .operator_week_ending()
            .unwrap_or_else(|| "no date yet".into());
        let versions = self
            .dk
            .operator
            .latest_review()
            .map_or(Vec::new(), |review| review.versions.clone());
        let week_for_guess = self.operator_week_ending().unwrap_or_default();
        let mut version_row = div().flex().flex_col().gap(px(6.0));
        for (index, version) in versions.iter().enumerate() {
            let text = version.clone();
            version_row = version_row.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(muted(format!("Draft {} (not a result): {text}", index + 1)))
                    .child(button(
                        SharedString::from(format!("desk-eq-ver-{index}")),
                        "Open in Write",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.open_operator_draft(&text, "winner", true, cx);
                        }),
                    )),
            );
        }
        let guesses = self
            .dk
            .operator
            .latest_review()
            .map_or(Vec::new(), |review| review.guesses.clone());
        let mut guess_row = div().flex().flex_col().gap(px(4.0));
        for (index, guess) in guesses.iter().enumerate() {
            let ending = week_for_guess.clone();
            guess_row = guess_row.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .items_center()
                    .child(muted(guess.clone()))
                    .child(button(
                        SharedString::from(format!("desk-eq-guess-del-{index}")),
                        "Remove guess",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.commit_operator_draft();
                            this.dk.operator.remove_guess(&ending, index);
                            this.finish_operator_edit();
                            cx.notify();
                        }),
                    )),
            );
        }
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(muted(format!(
                "Week ending {ending}. The Sunday check is a button. It does not run by itself and it does not post."
            )))
            .child(button(
                "desk-eq-weekly",
                if weekly {
                    "Sunday check is on"
                } else {
                    "OK, check this on Sunday"
                },
                weekly,
                cx.listener(|this, _, _, cx| {
                    this.commit_operator_draft();
                    match this.dk.operator.allow_weekly() {
                        Ok(()) => {
                            this.dk.note =
                                "Sunday check is a button you press. Nothing will post.".into();
                            this.finish_operator_edit();
                        }
                        Err(error) => this.dk.note = error,
                    }
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-eq-read",
                "Read this week's numbers",
                false,
                cx.listener(|this, _, _, cx| {
                    this.operator_read_week();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.op_chip(
                        "desk-eq-win".into(),
                        "Winning topic (your call)",
                        &self.dk.operator.latest_review().map_or(String::new(), |review| {
                            review.winning_topic.clone()
                        }),
                        OperatorSlot::WinningTopic,
                        cx,
                    ))
                    .child(self.op_chip(
                        "desk-eq-guess".into(),
                        "Guess",
                        &self.dk.guess_line,
                        OperatorSlot::Guess,
                        cx,
                    ))
                    .child(button(
                        "desk-eq-guess-add",
                        "Add guess",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_add_guess();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-eq-versions",
                        "Draft 5 versions",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.operator_draft_versions();
                            cx.notify();
                        }),
                    )),
            )
            .child(guess_row)
            .child(version_row);
        if show_blocks {
            page = page.child(self.operator_review_blocks());
        }
        page.into_any_element()
    }

    pub(super) fn signal_reference(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let open = self.dk.show_signals;
        let mut card = panel()
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_GOLD))
                    .child("REFERENCE WEIGHTS"),
            )
            .child(muted(SOURCE_LABEL))
            .child(muted(like_gap_line()))
            .child(button(
                "desk-eq-signals",
                if open {
                    "Hide the reference table"
                } else {
                    "Show the reference table"
                },
                open,
                cx.listener(|this, _, _, cx| {
                    this.dk.show_signals = !this.dk.show_signals;
                    cx.notify();
                }),
            ));
        if open {
            for line in signal_rows() {
                card = card.child(muted(line));
            }
            card = card.child(muted(STANLEY_REF_LABEL));
            for fmt in recommend_three_formats(&self.settings.focus) {
                card = card.child(muted(format!(
                    "L92 #{} [{}]: {} — {}",
                    fmt.number,
                    fmt.bucket.label(),
                    fmt.name,
                    fmt.why_it_works
                )));
            }
            let mix_line = PASCIO_MIX
                .iter()
                .map(|m| format!("{}% {}", m.share_pct, m.goal))
                .collect::<Vec<_>>()
                .join("  ·  ");
            card = card.child(muted(format!("Pascio mix (L84 ref): {mix_line}")));
        }
        card.into_any_element()
    }
}
