//! Settings panel and topic management helpers for the Ignition chrome.

use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px, rgb};
use termy_x::trends_desk::{Nav, Topic, column_from_cache};

use super::super::design::*;
use super::super::{ColumnUi, Field, TrendsDesk};
use super::{button, section_title};

impl TrendsDesk {
    pub(crate) fn settings_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            // ── who you are ───────────────────────────────────────────────
            .child(section_title("YOUR ACCOUNT"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.field_chip(
                        "desk-reply-as",
                        "Your X @handle",
                        &self.settings.reply_as,
                        Field::ReplyAs,
                        cx,
                    ))
                    .child(button(
                        "desk-sync-handle",
                        "Read it from X",
                        false,
                        cx.listener(|this, _, _, cx| this.sync_handle_from_opencli(cx)),
                    )),
            )
            .child(section_hint(
                "Your handle is how replies are attributed. It is read from the signed-in desk profile.",
            ))
            // ── writing ───────────────────────────────────────────────────
            .child(section_title("WHAT YOU WRITE ABOUT"))
            .child(self.field_chip("desk-focus", "Niche", &self.focus_text, Field::Focus, cx))
            .child(button(
                "desk-save-settings",
                "Save niche",
                false,
                cx.listener(|this, _, _, cx| this.save_settings(cx)),
            ))
            .child(section_hint(
                "The niche steers every draft and search. One or two words works best.",
            ))
            // ── model ─────────────────────────────────────────────────────
            .child(section_title("MODEL"))
            .child(self.provider_dropdown(cx))
            .child(section_hint(
                "Runs through the CLI already installed on this machine. cmcd is Command Code and is the default.",
            ))
            .child(section_hint(&format!("Local model backend: {}", self.hermes_pill)))
            // ── MCP server ────────────────────────────────────────────────
            .child(section_title("MCP SERVER"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(self.field_chip(
                        "desk-mcp-url",
                        "MCP server URL",
                        &self.settings.mcp_url,
                        Field::McpUrl,
                        cx,
                    ))
                    .child(self.field_chip(
                        "desk-mcp-token-env",
                        "Token env var",
                        &self.settings.mcp_token_env,
                        Field::McpTokenEnv,
                        cx,
                    ))
                    .child(button(
                        "desk-mcp-connect",
                        if self.mcp_connecting {
                            "Connecting…"
                        } else {
                            "Connect & list tools"
                        },
                        self.mcp_connecting,
                        cx.listener(|this, _, _, cx| this.mcp_connect(cx)),
                    )),
            )
            .children((!self.mcp_status.is_empty()).then(|| {
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(if self.mcp_status.starts_with("MCP connected") {
                        AC_OK
                    } else {
                        AC_GOLD
                    }))
                    .child(self.mcp_status.clone())
            }))
            .child(section_hint(
                "MCP tools extend what drafts can reach. Press Enter after editing a field. The token is read from the env var at connect time and is never saved to disk.",
            ))
            // ── cadence ───────────────────────────────────────────────────
            .child(section_title("WHEN IT RUNS"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(self.field_chip(
                        "desk-daily-at",
                        "Daily at (America/Chicago)",
                        &self.settings.daily_at,
                        Field::DailyAt,
                        cx,
                    ))
                    .child(button(
                        "desk-toggle-daily",
                        if self.settings.daily {
                            "Daily reminder on"
                        } else {
                            "Daily reminder off"
                        },
                        self.settings.daily,
                        cx.listener(|this, _, _, cx| {
                            this.settings.daily = !this.settings.daily;
                            let _ = this.store.save_settings(&this.settings);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-toggle-refresh",
                        if self.pack.refresh_on {
                            "Auto-refresh on"
                        } else {
                            "Auto-refresh off"
                        },
                        self.pack.refresh_on,
                        cx.listener(|this, _, _, cx| {
                            this.pack.refresh_on = !this.pack.refresh_on;
                            this.save_pack_file();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-refresh-mins",
                        format!("Re-fetch every {}m", self.pack.refresh_minutes),
                        false,
                        cx.listener(|this, _, _, cx| {
                            let next = match this.pack.refresh_minutes {
                                5 => 10,
                                10 => 15,
                                15 => 30,
                                30 => 60,
                                _ => 5,
                            };
                            this.pack.refresh_minutes = next;
                            this.settings.every_minutes = next;
                            this.save_pack_file();
                            let _ = this.store.save_settings(&this.settings);
                            this.action_note =
                                format!("Auto-refresh interval set to every {next} minutes.");
                            cx.notify();
                        }),
                    )),
            )
            // ── columns ───────────────────────────────────────────────────
            .child(section_title("YOUR COLUMNS"))
            .child(button(
                "desk-nav-columns-link",
                "Open the Reply Feed",
                false,
                cx.listener(|this, _, _, cx| this.nav(Nav::Columns, cx)),
            ))
            .child(self.field_chip(
                "desk-topic-name",
                "New column name",
                &self.topic_name,
                Field::TopicName,
                cx,
            ))
            .child(self.field_chip(
                "desk-topic-desc",
                "What belongs in it",
                &self.topic_desc,
                Field::TopicDesc,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "desk-add-topic",
                        "Add column",
                        false,
                        cx.listener(|this, _, _, cx| this.add_topic(cx)),
                    ))
                    .child(button(
                        "desk-topic-earlier",
                        "Previous column",
                        false,
                        cx.listener(|this, _, _, cx| this.shift_subject(-1, cx)),
                    ))
                    .child(button(
                        "desk-topic-later",
                        "Next column",
                        false,
                        cx.listener(|this, _, _, cx| this.shift_subject(1, cx)),
                    ))
                    .child(button(
                        "desk-topic-remove",
                        "Remove this column",
                        false,
                        cx.listener(|this, _, _, cx| this.remove_subject(cx)),
                    )),
            )
            .child(section_hint(
                "A column is a saved search. Add one per topic you want to reply in.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(button(
                        "desk-save-pro-deck",
                        "Save this deck",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.save_pro_deck();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-open-pro-deck",
                        "Open X Pro deck",
                        !self.settings.pro_deck_url.trim().is_empty(),
                        cx.listener(|this, _, _, cx| {
                            this.open_pro_deck();
                            cx.notify();
                        }),
                    )),
            )
            .child(section_hint(
                "Use X Pro (TweetDeck)? Paste its link here — it looks like pro.x.com/i/decks/… — and 'Open X Pro deck' lives on the Reply Feed header. X Pro opens in your browser with the same sign-in.",
            ))
            // ── connection ────────────────────────────────────────────────
            .child(section_title("CONNECTION"))
            .child(self.session.detail.clone())
            .into_any_element()
    }

    pub(crate) fn save_model(&mut self, cx: &mut Context<Self>) {
        self.config.ai_base_url = self.ai_base_text.trim().to_string();
        self.config.ai_model = self.ai_model_text.trim().to_string();
        self.config.ai_api_key = self.ai_key_text.trim().to_string();
        self.config.ai_explicit = !self.config.ai_base_url.is_empty();
        self.free_halted = false;
        self.model_notice.clear();
        self.model_detail.clear();
        match self.config.save_ai(
            &self.config.ai_base_url,
            &self.config.ai_model,
            &self.config.ai_api_key,
        ) {
            Ok(()) => {
                self.draft_note =
                    "Saved the free model in Ignition. The key stays in that file and is not logged."
                        .into();
            }
            Err(error) => self.draft_note = error,
        }
        cx.notify();
    }

    pub(crate) fn save_settings(&mut self, cx: &mut Context<Self>) {
        self.settings.focus = self.focus_text.trim().to_string();
        self.settings.reply_as = self
            .settings
            .reply_as
            .trim()
            .trim_start_matches('@')
            .to_string();
        if let Err(error) = self.store.save_settings(&self.settings) {
            self.draft_note = error;
        }
        cx.notify();
    }

    pub(crate) fn add_topic(&mut self, cx: &mut Context<Self>) {
        let Some(id) = termy_x::trends_desk::slug_id(&self.topic_name) else {
            self.draft_note = "Column name needs a letter or number.".into();
            cx.notify();
            return;
        };
        if self.columns.iter().any(|column| column.topic.id == id) {
            self.draft_note = format!("Column {id} already exists.");
            cx.notify();
            return;
        }
        let topic = Topic {
            id,
            name: self.topic_name.trim().to_string(),
            desc: self.topic_desc.trim().to_string(),
            search_source: termy_x::trends_desk::default_search_source(),
            sort: termy_x::trends_desk::default_sort(),
        };
        self.columns.push(ColumnUi {
            view: column_from_cache(None),
            topic,
            cached: None,
            tags: Vec::new(),
        });
        let topics: Vec<Topic> = self
            .columns
            .iter()
            .map(|column| column.topic.clone())
            .collect();
        if let Err(error) = self.store.save_topics(&topics) {
            self.draft_note = error;
        } else {
            self.topic_name.clear();
            self.topic_desc.clear();
        }
        let _ = topic;
        cx.notify();
    }

    pub(crate) fn shift_subject(&mut self, delta: i32, cx: &mut Context<Self>) {
        let Some(index) = self
            .columns
            .iter()
            .position(|column| column.topic.id == self.settings.subject_id)
        else {
            return;
        };
        let Some(next) = termy_x::trends_desk::shift_index(self.columns.len(), index, delta) else {
            return;
        };
        self.columns.swap(index, next);
        self.persist_topics();
        cx.notify();
    }

    pub(crate) fn remove_subject(&mut self, cx: &mut Context<Self>) {
        if self.columns.len() <= 1 {
            self.draft_note = "Keep at least one subject.".into();
            cx.notify();
            return;
        }
        let Some(index) = self
            .columns
            .iter()
            .position(|column| column.topic.id == self.settings.subject_id)
        else {
            return;
        };
        self.columns.remove(index);
        if let Some(column) = self.columns.get(index.min(self.columns.len() - 1)) {
            self.settings.subject_id = column.topic.id.clone();
        }
        self.persist_topics();
        let _ = self.store.save_settings(&self.settings);
        cx.notify();
    }

    pub(crate) fn persist_topics(&mut self) {
        let topics: Vec<Topic> = self
            .columns
            .iter()
            .map(|column| column.topic.clone())
            .collect();
        if let Err(error) = self.store.save_topics(&topics) {
            self.draft_note = error;
        }
    }
}

/// One sentence explaining what the section is for. A control the user has to
/// guess at is a control that may as well not be there.
fn section_hint(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(11.0))
        .text_color(rgb(TX_MUTED))
        .whitespace_normal()
        .child(text.to_string())
        .into_any_element()
}
