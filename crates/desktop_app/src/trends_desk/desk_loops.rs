//! Background loops for the desk window.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use gpui_kit::Context;
use termy_x::io::SystemRunner;
use termy_x::trends_desk::{OpenCliDesk, Phase, SessionState};

use super::{DESK_SETUP_PROMPT, TrendsDesk};

impl TrendsDesk {
    /// Flip the caret's blink phase while an editor is open or a publish is
    /// running. Typing holds the caret solid for a second — a caret that
    /// blinks off between keystrokes reads as "not working". No notify at
    /// all when nothing is active.
    pub(super) fn spawn_blink(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(
                        crate::xl_reply_text::CARET_BLINK_MS,
                    ))
                    .await;
                let _ = this.update(cx, |desk, cx| {
                    let now = std::time::Instant::now();
                    // Coalesced map saves: flush Point A/B keystrokes once
                    // the typing pauses, never per character.
                    let typing_map = desk.dk.map_dirty_since.is_some_and(|since| {
                        now.duration_since(since) < std::time::Duration::from_millis(1200)
                    });
                    if desk.dk.map_dirty && !typing_map {
                        desk.flush_map_if_dirty();
                    }
                    let typing_operator = desk.dk.operator_dirty_since.is_some_and(|since| {
                        now.duration_since(since) < std::time::Duration::from_millis(1200)
                    });
                    if desk.dk.operator_dirty && !typing_operator {
                        desk.flush_operator_if_dirty();
                    }
                    if desk.studio.publishing {
                        desk.caret_blink_on = true;
                        cx.notify();
                        return;
                    }
                    let editor_active =
                        desk.field.is_some() || desk.popout.as_ref().is_some_and(|pop| pop.open);
                    if !editor_active {
                        return;
                    }
                    if crate::xl_reply_text::blink_should_toggle(desk.last_editor_edit, now) {
                        desk.caret_blink_on = !desk.caret_blink_on;
                        cx.notify();
                    } else if !desk.caret_blink_on {
                        desk.caret_blink_on = true;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Record a keystroke in any editor: the caret holds solid while typing.
    pub(crate) fn note_editor_typing(&mut self) {
        self.last_editor_edit = Some(std::time::Instant::now());
        self.caret_blink_on = true;
    }

    /// Hourly metric capture plus a brief refresh, so "did it work" fills in
    /// while the window stays open. The first capture happens in
    /// `refresh_ignition` on open.
    pub(super) fn spawn_ignition_capture(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(60 * 60))
                    .await;
                let _ = this.update(cx, |desk, cx| {
                    desk.refresh_ignition(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn fetch_empty_subjects(&mut self, cx: &mut Context<Self>) {
        if !self.refresh_owner {
            return;
        }
        let ids: Vec<String> = self
            .columns
            .iter()
            .filter(|column| column.view.posts.is_empty() && column.view.phase != Phase::Loading)
            .map(|column| column.topic.id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        self.start_run(&ids, cx);
    }

    pub(super) fn spawn_probe(&mut self, cx: &mut Context<Self>) {
        let config = self.config.clone();
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_executor()
                .spawn(async move {
                    OpenCliDesk::new(&config, Arc::new(SystemRunner)).probe(&AtomicBool::new(false))
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                let cached = desk
                    .columns
                    .iter()
                    .any(|column| !column.view.posts.is_empty() || column.cached.is_some());
                desk.session = status;
                if termy_x::trends_desk::desk_profile_missing(&desk.session.detail) {
                    desk.action_note = DESK_SETUP_PROMPT.into();
                }
                if desk.session.state == SessionState::ProbeFailed {
                    termy_x::trends_desk::append_desk_log(
                        &desk.data_root,
                        &format!("opencli probe: {}", desk.session.detail),
                    );
                }
                if desk.session.state == SessionState::ProbeFailed && cached {
                    desk.session.label =
                        "Saved reports are loaded. OpenCLI whoami did not answer.".into();
                    desk.session.detail =
                        "Refresh runs a live search. The cards stay on the saved report.".into();
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Write a successful send into desk.db so the streak, "Did it work" and
    /// the 14-day series count it. Replies and posts from any surface go
    /// through here — not just Post Studio.
    pub(crate) fn record_send(&self, card_id: &str, text: &str, url: &str, source: &str, now: i64) {
        termy_x::trends_desk::mc_schema::record_published(
            &self.data_root,
            card_id,
            &self.settings.reply_as,
            text,
            url,
            source,
            now,
        );
    }

    /// Read our own post's real counts back from its parent thread and store
    /// them, so "Did it work" shows numbers within seconds of sending instead
    /// of waiting for the hourly capture to happen onto a fetched row.
    pub(crate) fn spawn_metrics_fetch_back(
        &self,
        parent_status_id: String,
        own_url: String,
        cx: &mut Context<Self>,
    ) {
        if parent_status_id.is_empty() || own_url.is_empty() {
            return;
        }
        let config = self.config.clone();
        let cancel = self.cancel.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    OpenCliDesk::new(&config, Arc::new(SystemRunner)).fetch_post_metrics(
                        &parent_status_id,
                        &own_url,
                        &cancel,
                    )
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                if let Ok(Some(post)) = result {
                    let now = termy_x::time::unix_now();
                    termy_x::trends_desk::db::save_posts(
                        &desk.data_root,
                        std::slice::from_ref(&post),
                        now,
                    );
                    desk.refresh_ignition(cx);
                }
            });
        })
        .detach();
    }
}
