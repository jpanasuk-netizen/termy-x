//! The Playbook tab: Ben Chan's 9-step guide to building a personal brand on
//! X, shown as a checklist. Progress saves to the Ignition data folder.

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div,
    px, rgb,
};
use termy_x::trends_desk::{
    ATTENTION_SOURCE, ATTENTION_STUDIES, ATTENTION_URL, BRAND_PLAYBOOK, PlaybookProgress,
    playbook_status_line,
};

use super::super::design::*;
use super::super::{TrendsDesk, button};
use super::{LoopConfirm, heading, muted, panel};

impl TrendsDesk {
    fn attention_cards(&self) -> gpui_kit::AnyElement {
        let mut cards = div().flex().flex_col().gap(px(8.0));
        for study in ATTENTION_STUDIES {
            cards = cards.child(
                panel()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child(format!("{}. {}", study.index, study.title)),
                    )
                    .child(muted(study.citation))
                    .child(muted(study.finding))
                    .child(muted(study.action)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_GOLD))
                    .child("ATTENTION REFERENCE"),
            )
            .child(muted(ATTENTION_SOURCE))
            .child(muted(ATTENTION_URL))
            .child(muted(
                "Brain drawings on the sheet are illustrative. These findings are not your likes, clicks, or shares.",
            ))
            .child(cards)
            .into_any_element()
    }

    pub(crate) fn playbook_view(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let progress = &self.dk.playbook;
        let mut cards = div().flex().flex_col().gap(px(10.0));
        for step in BRAND_PLAYBOOK {
            let done = progress.step_done(step);
            let open = self.dk.open_all_steps || self.dk.open_step == Some(step.index);
            let complete = done == step.actions.len();
            let step_id = step.index;
            let step_title = step.title;
            let step_summary = step.summary;
            let mut card = panel()
                .w_full()
                .border_color(rgb(if complete { AC_OK } else { BD_FOCUS }))
                .child(
                    div().flex().flex_row().items_center().gap(px(8.0)).child(
                        div()
                            .id(SharedString::from(format!("desk-playbook-head-{step_id}")))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                gpui_kit::MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.dk.open_all_steps = false;
                                    this.dk.open_step = if this.dk.open_step == Some(step_id) {
                                        None
                                    } else {
                                        Some(step_id)
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if complete { AC_OK } else { AC_CYAN }))
                                    .child(format!(
                                        "{} {} {}. {}",
                                        if complete { "✓" } else { "○" },
                                        step.index,
                                        if open { "▾" } else { "▸" },
                                        step.title
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb(TX_SECONDARY))
                                    .child(format!("{done}/{}", step.actions.len())),
                            ),
                    ),
                )
                .child(muted(step.summary));
            if open {
                for (index, action) in step.actions.iter().enumerate() {
                    let checked = progress.is_done(step.index, index);
                    let action_index = index;
                    card = card.child(
                        div()
                            .id(SharedString::from(format!(
                                "desk-playbook-{step_id}-{action_index}"
                            )))
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                gpui_kit::MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.dk.pending_confirm = None;
                                    this.dk.playbook.toggle(step_id, action_index);
                                    this.save_playbook_file();
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(rgb(if checked { AC_OK } else { TX_SECONDARY }))
                                    .child(if checked { "☑" } else { "☐" }),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .whitespace_normal()
                                    .text_color(rgb(if checked {
                                        TX_SECONDARY
                                    } else {
                                        TX_PRIMARY
                                    }))
                                    .child((*action).to_string()),
                            ),
                    );
                }
                card = card.child(
                    div()
                        .mt(px(2.0))
                        .p(px(8.0))
                        .rounded(px(8.0))
                        .bg(rgb(BG_INPUT))
                        .text_size(px(13.0))
                        .whitespace_normal()
                        .text_color(rgb(AC_GOLD))
                        .child(format!("Action step: {}", step.action_step)),
                );
                card = card.child(button(
                    SharedString::from(format!("desk-playbook-studio-{step_id}")),
                    "Write post from this step →",
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.dk.pending_confirm = None;
                        this.clear_studio_stale_state();
                        this.open_studio_from_playbook(step_id, step_title, step_summary, cx);
                    }),
                ));
            }
            cards = cards.child(card);
        }
        let all_open = self.dk.open_all_steps;
        let all_done = progress.total_done() == PlaybookProgress::total_actions();
        let confirm_reset = self.dk.pending_confirm == Some(LoopConfirm::ResetPlaybook);
        let column = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(heading("Playbook · Build a personal brand from zero"))
            .child(muted(
                "Ben Chan's 9 steps. Open a step and tick the actions you've done. Saved in the Ignition data folder only.",
            ))
            .child(muted(playbook_status_line(progress)))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_row()
                    .gap(px(8.0))
                    .child(button(
                        "desk-playbook-all",
                        if all_open {
                            "Collapse all steps"
                        } else {
                            "Open all steps"
                        },
                        all_open,
                        cx.listener(|this, _, _, cx| {
                            this.dk.open_all_steps = !this.dk.open_all_steps;
                            if this.dk.open_all_steps {
                                this.dk.open_step = None;
                            }
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-playbook-mark-all",
                        "Mark all done",
                        all_done,
                        cx.listener(|this, _, _, cx| {
                            this.dk.pending_confirm = None;
                            this.dk.playbook.mark_all_done();
                            this.save_playbook_file();
                            this.dk.note = "All playbook actions marked done.".into();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-playbook-reset",
                        if confirm_reset {
                            "Confirm Reset?"
                        } else {
                            "Reset progress"
                        },
                        confirm_reset,
                        cx.listener(|this, _, _, cx| {
                            if this.dk.pending_confirm == Some(LoopConfirm::ResetPlaybook) {
                                this.dk.pending_confirm = None;
                                this.dk.playbook = PlaybookProgress::default();
                                this.save_playbook_file();
                                this.dk.note = "Playbook progress reset.".into();
                            } else {
                                this.dk.pending_confirm = Some(LoopConfirm::ResetPlaybook);
                                this.dk.note =
                                    "Click 'Confirm Reset?' again to wipe your playbook progress."
                                        .into();
                            }
                            cx.notify();
                        }),
                    ))
                    .children(confirm_reset.then(|| {
                        button(
                            "desk-playbook-reset-cancel",
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.dk.pending_confirm = None;
                                this.dk.note = "Reset cancelled.".into();
                                cx.notify();
                            }),
                        )
                    })),
            )
            .children((!self.dk.note.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(AC_GOLD))
                    .child(self.dk.note.clone())
            }))
            .child(cards);
        if width >= 3000.0 {
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(16.0))
                .child(column.flex_1().min_w(px(0.0)))
                .child(
                    div()
                        .w(px(420.0))
                        .flex_shrink_0()
                        .child(self.attention_cards()),
                )
                .into_any_element()
        } else {
            let open = self.dk.show_attention;
            column
                .child(button(
                    "desk-playbook-attention",
                    if open {
                        "Hide attention studies"
                    } else {
                        "Attention studies"
                    },
                    open,
                    cx.listener(|this, _, _, cx| {
                        this.dk.show_attention = !this.dk.show_attention;
                        cx.notify();
                    }),
                ))
                .children(open.then(|| self.attention_cards()))
                .into_any_element()
        }
    }
}
