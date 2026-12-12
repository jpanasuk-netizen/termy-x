//! Header, navigation, and settings for the Ignition window.

use gpui_kit::{
    App, AppContext, Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    div, px, rgb,
};

use super::design::*;
use super::{Field, Surface, TrendsDesk};
use termy_x::trends_desk::{GPU_NOTE, IMAGE_QUOTE_NOTE, Nav, VISIBLE_NAME, turn_page};

#[path = "chrome_button.rs"]
mod chrome_button;
#[path = "chrome_settings.rs"]
mod chrome_settings;
pub(crate) use chrome_button::button;
use chrome_button::nav_button;

impl TrendsDesk {
    pub(crate) fn post_saved(&mut self, id: String, cx: &mut Context<Self>) {
        let rows =
            termy_x::drafts::load_drafts(&termy_x::trends_desk::drafts_file(&self.data_root));
        let Some(row) = rows.into_iter().find(|row| row.id == id) else {
            self.action_note = "That draft is not in the list.".into();
            cx.notify();
            return;
        };
        let raw_url = row.reply_to.unwrap_or_default();
        let url = termy_x::trends_desk::normalize_status_target(&raw_url);
        let text = termy_x::trends_desk::text_to_post(
            if self.list_pick.as_deref() == Some(&format!("draft:{}", row.id))
                && !self.draft_text.trim().is_empty()
            {
                &self.draft_text
            } else {
                &row.text
            },
        );
        if self.draft_busy.contains(&id) {
            self.action_note = "Posting…".into();
            cx.notify();
            return;
        }
        let is_quote = url.contains("/status/")
            && row
                .tone
                .as_deref()
                .is_some_and(|tone| tone.starts_with("Studio · Quote take"));
        let is_reply = url.contains("/status/") && !is_quote;
        self.draft_busy.insert(id.clone());
        self.draft_errors.remove(&id);
        self.action_note = if is_quote {
            "Posting quote tweet…".into()
        } else if is_reply {
            "Posting reply…".into()
        } else {
            "Publishing post…".into()
        };
        let bin = self.config.opencli_bin.clone();
        let posted_url = url.clone();
        let posted_text = text.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if is_quote {
                        termy_x::trends_desk::post_quote_opencli(
                            &bin,
                            &termy_x::io::SystemRunner,
                            &posted_url,
                            &posted_text,
                            &[],
                        )
                    } else if is_reply {
                        termy_x::trends_desk::post_reply_opencli(
                            &bin,
                            &termy_x::io::SystemRunner,
                            &posted_url,
                            &posted_text,
                        )
                    } else {
                        let parts = termy_x::trends_desk::split_thread_parts(&posted_text);
                        termy_x::trends_desk::post_tweet_opencli(
                            &bin,
                            &termy_x::io::SystemRunner,
                            &parts,
                            &[],
                        )
                    }
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.draft_busy.remove(&id);
                match result {
                    Ok(receipt) => {
                        let parent = if is_reply || is_quote {
                            termy_x::trends_desk::status_id(&url).unwrap_or_default()
                        } else {
                            id.clone()
                        };
                        let mut mark = termy_x::trends_desk::reply_receipt(&parent, &url, &receipt);
                        mark.at_unix = TrendsDesk::now_unix();
                        mark.status = "confirmed".into();
                        mark.text = text.clone();
                        desk.pack.receipts.push(mark);
                        desk.save_pack_file();
                        let link = termy_x::trends_desk::reply_link(&receipt)
                            .unwrap_or_else(|| url.clone());
                        let own_id = termy_x::trends_desk::status_id_from_url(&link)
                            .unwrap_or_else(|| parent.clone());
                        desk.record_send(
                            &own_id,
                            &text,
                            &link,
                            if is_quote {
                                "quote"
                            } else if is_reply {
                                "reply"
                            } else {
                                "post"
                            },
                            TrendsDesk::now_unix(),
                        );
                        desk.spawn_metrics_fetch_back(parent.clone(), link, cx);
                        if (is_reply || is_quote) && !parent.is_empty() {
                            desk.card_replies.insert(
                                parent,
                                termy_x::trends_desk::ReplyPhase::Confirmed {
                                    text: text.clone(),
                                    receipt: receipt.clone(),
                                },
                            );
                        }
                        desk.action_note = termy_x::trends_desk::reply_link(&receipt)
                            .map_or_else(|| "Posted ✓".into(), |link| format!("Posted ✓ {link}"));
                    }
                    Err(error) => {
                        desk.draft_errors.insert(id, error.clone());
                        desk.action_note = error;
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn header(&self, _per_row: usize, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .px(px(16.0))
            .py(px(12.0))
            .bg(rgb(BG_NAV))
            .border_b_1()
            .border_color(rgb(BD_DEFAULT))
            .child(self.xl_mark(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(22.0))
                            .text_color(rgb(AC_CYAN))
                            .child(VISIBLE_NAME),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(TX_SECONDARY))
                            .child({
                                let handle = self.settings.reply_as.trim().trim_start_matches('@');
                                if handle.is_empty() || handle.eq_ignore_ascii_case("YourHandle") {
                                    "Plan. Draft. Post.".to_string()
                                } else {
                                    format!("Posting as @{handle}")
                                }
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(TX_MUTED))
                            .child(self.session.label.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(TX_MUTED))
                            .child(self.hud()),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(AC_CYAN))
                            .child(self.draft_provider_line()),
                    )
                    .children((!self.action_note.is_empty()).then(|| {
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(AC_GOLD))
                            .whitespace_normal()
                            .child(self.action_note.clone())
                    }))
                    .children((!self.model_notice.is_empty()).then(|| {
                        let notice = self.model_notice.clone();
                        let full = self.model_detail.clone();
                        div()
                            .id("desk-model-notice")
                            .text_size(px(11.0))
                            .text_color(rgb(AC_GOLD))
                            .child(notice)
                            .tooltip(move |_, cx| {
                                cx.new(|_| HintView {
                                    text: full.clone().into(),
                                })
                                .into()
                            })
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .gap(px(8.0))
                    .child(button(
                        "desk-refresh",
                        if self.busy {
                            "Refreshing…"
                        } else {
                            "Refresh"
                        },
                        self.busy,
                        cx.listener(|this, _, _, cx| {
                            if this.busy {
                                this.action_note = "Already loading.".into();
                                cx.notify();
                                return;
                            }
                            let id = this.settings.subject_id.clone();
                            this.archive_replied_cards(&id);
                            this.pack.last_refresh = Some(TrendsDesk::now_unix());
                            this.save_pack_file();
                            this.action_note = "Refreshing this page…".into();
                            this.start_run(std::slice::from_ref(&id), cx);
                        }),
                    ))
                    .child(button(
                        "desk-run-all",
                        if self.busy { "Running…" } else { "Run all" },
                        self.busy,
                        cx.listener(|this, _, _, cx| {
                            if this.busy {
                                this.action_note = "Already loading.".into();
                                cx.notify();
                                return;
                            }
                            let ids: Vec<String> = this
                                .columns
                                .iter()
                                .map(|column| column.topic.id.clone())
                                .collect();
                            for id in &ids {
                                this.archive_replied_cards(id);
                            }
                            this.action_note = "Running every subject…".into();
                            this.start_run(&ids, cx);
                        }),
                    ))
                    .child(button(
                        "desk-open-grok",
                        "Open Grok",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.action_note = "Opening Grok in a terminal…".into();
                            this.open_agent(termy_x::agents::Agent::Grok, cx);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-open-pro-deck",
                        if self.settings.pro_deck_url.trim().is_empty() {
                            "Save a deck in Settings"
                        } else {
                            "Open X Pro deck"
                        },
                        !self.settings.pro_deck_url.trim().is_empty(),
                        cx.listener(|this, _, _, cx| {
                            this.open_pro_deck();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-cancel",
                        "Cancel",
                        false,
                        cx.listener(|this, _, _, cx| {
                            if !this.busy {
                                this.action_note = "Nothing is running.".into();
                                cx.notify();
                                return;
                            }
                            this.cancel_run(cx);
                        }),
                    ))
                    .child(div().text_size(px(13.0)).whitespace_normal().child(
                        termy_x::trends_desk::provider_label(&self.settings.take_provider),
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn nav_bar(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let current = self.surface;
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .px(px(16.0))
            .py(px(8.0))
            .child(nav_button(
                "desk-nav-ignition",
                "Today",
                current == Surface::Ignition,
                cx,
                Nav::Ignition,
            ))
            .child(nav_button(
                "desk-nav-columns",
                "Reply Feed",
                current == Surface::Columns,
                cx,
                Nav::Columns,
            ))
            .child(nav_button(
                "desk-nav-studio",
                "Write",
                current == Surface::PostStudio,
                cx,
                Nav::PostStudio,
            ))
            .child(nav_button(
                "desk-nav-history",
                "Done",
                current == Surface::History,
                cx,
                Nav::History,
            ))
            .child(nav_button(
                "desk-nav-draft",
                format!("Drafts ({})", self.draft_count),
                current == Surface::Draft,
                cx,
                Nav::Draft,
            ))
            .child(nav_button(
                "desk-nav-map",
                "Ideas",
                current == Surface::ContentMap,
                cx,
                Nav::ContentMap,
            ))
            .child(nav_button(
                "desk-nav-vault",
                format!("Swipe file ({})", self.dk.vault.entries.len()),
                current == Surface::Vault,
                cx,
                Nav::Vault,
            ))
            .child(nav_button(
                "desk-nav-playbook",
                "Playbook",
                current == Surface::Playbook,
                cx,
                Nav::Playbook,
            ))
            .child(nav_button(
                "desk-nav-equation",
                "Equation",
                current == Surface::Operator,
                cx,
                Nav::Operator,
            ))
            .child(nav_button(
                "desk-nav-scanner",
                "Scanner",
                current == Surface::Scanner,
                cx,
                Nav::Scanner,
            ))
            .child(nav_button(
                "desk-nav-settings",
                "Settings",
                current == Surface::Settings,
                cx,
                Nav::Settings,
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(6.0))
                    .child(self.search_box(cx))
                    .child(button(
                        "desk-search-go",
                        "Go",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.run_live_search(cx);
                            cx.notify();
                        }),
                    ))
                    .child(self.viral_nav_button(cx))
                    .child(self.treg_nav_button(cx)),
            )
            .into_any_element()
    }

    pub(crate) fn ensure_scrolls(&mut self) {
        for column in &self.columns {
            for post in &column.view.posts {
                self.scroll_handles
                    .entry(format!("take:{}", post.id))
                    .or_default();
            }
        }
    }

    pub(crate) fn turn_subject(&mut self, delta: i32) {
        let count = self.columns.len();
        let index = self
            .columns
            .iter()
            .position(|column| column.topic.id == self.settings.subject_id)
            .unwrap_or(0);
        let next = turn_page(index, count, delta);
        if let Some(column) = self.columns.get(next) {
            self.settings.subject_id = column.topic.id.clone();
            if self.writable {
                let _ = self.store.save_settings(&self.settings);
            }
        }
    }

    pub(crate) fn history_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let all = termy_x::trends_desk::copy_all(
            &self
                .history
                .iter()
                .map(|report| report.markdown.clone())
                .collect::<Vec<_>>(),
        );
        let mut list = div().flex().flex_col().gap(px(10.0));
        // Everything you actually sent from Write or the cards, newest first.
        // A composer that empties on send needs a place that says "it landed".
        let published = termy_x::trends_desk::mc_schema::published_since(&self.data_root, 0);
        if !published.is_empty() {
            let mut rows = div().flex().flex_col().gap(px(8.0));
            for (card_id, url, text, _) in published.iter().take(30) {
                let open_url = url.clone();
                let copy_text = text.clone();
                rows = rows.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p(px(12.0))
                        .rounded(px(10.0))
                        .bg(rgb(BG_CARD))
                        .border_1()
                        .border_color(rgb(BD_FOCUS))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .whitespace_normal()
                                .text_color(rgb(TX_PRIMARY))
                                .child(text.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(8.0))
                                .items_center()
                                .child(button(
                                    SharedString::from(format!("desk-done-open-{card_id}")),
                                    "Open on X",
                                    false,
                                    cx.listener(move |_, _, _, _| {
                                        let _ = webbrowser::open(&open_url);
                                    }),
                                ))
                                .child(button(
                                    SharedString::from(format!("desk-done-copy-{card_id}")),
                                    "Copy text",
                                    false,
                                    cx.listener(move |this, _, _, cx| {
                                        this.copy_text(&copy_text, cx);
                                        this.action_note =
                                            termy_x::trends_desk::copied_mark().into();
                                        cx.notify();
                                    }),
                                )),
                        ),
                );
            }
            list = list.child(section_title("PUBLISHED TO X")).child(rows);
        }
        list = list.child(button(
            "desk-history-copy-all",
            "Copy all",
            false,
            cx.listener(move |this, _, _, cx| {
                this.copy_text(&all, cx);
                this.action_note = termy_x::trends_desk::copied_mark().into();
                cx.notify();
            }),
        ));
        if self.history.is_empty() {
            return list
                .child(if published.is_empty() {
                    "Nothing here yet. Everything you publish or reply to lands here once you send it.".to_string()
                } else {
                    "Replies you sent from the Reply Feed land here as cards.".to_string()
                })
                .into_any_element();
        }
        // The same cards as the Reply Feed, sourced from the saved reports,
        // de-duplicated (newest report first) and capped so the list stays
        // light. Each card shows its saved take/reply response.
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut cards: Vec<gpui_kit::AnyElement> = Vec::new();
        'reports: for report in &self.history {
            for post in &report.posts {
                if !seen.insert(post.id.clone()) {
                    continue;
                }
                if cards.len() >= 40 {
                    break 'reports;
                }
                cards.push(
                    div()
                        .w(px(340.0))
                        .min_w(px(0.0))
                        .child(self.tweet_card(post, &[], 340.0, cx))
                        .into_any_element(),
                );
            }
        }
        list = list.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(px(12.0))
                .children(cards),
        );
        list.into_any_element()
    }

    pub(crate) fn replies_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(self.reply_note.clone());
        if self.replies.is_empty() {
            return list
                .child(div().text_size(px(12.0)).text_color(rgb(TX_MUTED)).child(
                    "Search for a post to see its thread, or open a card from the Reply Feed.",
                ))
                .into_any_element();
        }
        for post in &self.replies {
            let open_url = post.url.clone();
            let thread = div()
                .p(px(12.0))
                .rounded(px(10.0))
                .bg(rgb(BG_CARD))
                .border_1()
                .border_color(rgb(BD_FOCUS))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TX_PRIMARY))
                        .child(if post.author.is_empty() {
                            "unknown".to_string()
                        } else {
                            format!("@{}", post.author)
                        }),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .whitespace_normal()
                        .text_color(rgb(TX_PRIMARY))
                        .child(post.text.clone()),
                )
                .children((!post.replies.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(TX_MUTED))
                                .child(format!("{} replies", post.replies.len())),
                        )
                        .children(post.replies.iter().map(|reply| {
                            div()
                                .text_size(px(12.0))
                                .whitespace_normal()
                                .text_color(rgb(TX_SECONDARY))
                                .child(format!("@{} · {}", reply.author, reply.text))
                        }))
                }))
                .child(button(
                    "desk-replies-open",
                    "Open on X",
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.open_status_link(&open_url, cx);
                    }),
                ));
            list = list.child(thread);
        }
        list.into_any_element()
    }

    pub(crate) fn draft_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let rows =
            termy_x::drafts::load_drafts(&termy_x::trends_desk::drafts_file(&self.data_root));
        let all = termy_x::trends_desk::copy_all(
            &rows
                .iter()
                .map(|row| {
                    termy_x::trends_desk::copy_entry(
                        &row.text,
                        row.reply_to.as_deref().unwrap_or(""),
                    )
                })
                .collect::<Vec<_>>(),
        );
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(self.draft_note.clone())
            .child(
                div()
                    .text_size(px(13.0))
                    .child(termy_x::trends_desk::saved_drafts_label(self.draft_count)),
            )
            .child(button(
                "desk-drafts-copy-all",
                "Copy all",
                false,
                cx.listener(move |this, _, _, cx| {
                    this.copy_text(&all, cx);
                    this.action_note = termy_x::trends_desk::copied_mark().into();
                    cx.notify();
                }),
            ))
            .child(self.field_chip(
                "desk-draft-text",
                "Edit selected draft",
                &self.draft_text,
                Field::Draft,
                cx,
            ))
            .child(button(
                "desk-draft-save-edit",
                "Save edit",
                false,
                cx.listener(|this, _, _, cx| {
                    this.save_picked_draft();
                    cx.notify();
                }),
            ));
        if rows.is_empty() {
            list = list.child("No drafts yet. Draft take saves one here.");
        }
        for row in rows.iter().rev() {
            let id = row.id.clone();
            let tweet = row.tone.clone().unwrap_or_else(|| "Original tweet".into());
            let url = row.reply_to.clone().unwrap_or_default();
            let text = row.text.clone();
            let picked = self.list_pick.as_deref() == Some(&format!("draft:{id}"));
            let shown = if picked && !self.draft_text.is_empty() {
                self.draft_text.clone()
            } else {
                text.clone()
            };
            let copy_id = id.clone();
            let delete_id = id.clone();
            let select_id = id.clone();
            let select_text = text.clone();
            let select_url = url.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("desk-draft-row-{id}")))
                    .p(px(10.0))
                    .rounded(px(10.0))
                    .bg(rgb(if picked { 0x2a1020 } else { 0x16161e }))
                    .border_1()
                    .border_color(rgb(if picked { 0xff4fa3 } else { 0x3a3a3c }))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.list_pick = Some(format!("draft:{select_id}"));
                            this.draft_text = select_text.clone();
                            this.reply_edit =
                                Some(termy_x::draft_edit::ReplyEditor::new(&select_text));
                            this.draft_reply_to = Some(select_url.clone());
                            this.action_note = "Selected a draft. Ctrl+C copies it.".into();
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(TX_SECONDARY))
                            .whitespace_normal()
                            .child(format!("Original · {tweet}")),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .whitespace_normal()
                            .child(shown.clone()),
                    )
                    .child(self.draft_loop_row(&id, &shown, cx))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .whitespace_normal()
                            .text_color(rgb(AC_CYAN))
                            .child(url.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(button(
                                SharedString::from(format!("desk-draft-copy-{copy_id}")),
                                "Copy",
                                false,
                                cx.listener({
                                    let text = text.clone();
                                    let url = url.clone();
                                    move |this, _, _, cx| {
                                        let payload = termy_x::trends_desk::copy_entry(&text, &url);
                                        this.copy_text(&payload, cx);
                                        this.action_note =
                                            termy_x::trends_desk::copied_mark().into();
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                }),
                            ))
                            .child(draft_post_control(&id, &url, self, cx))
                            .children((!url.contains("/status/")).then(|| {
                                let text = shown.clone();
                                let tag = tweet.clone();
                                button(
                                    SharedString::from(format!("desk-draft-studio-{id}")),
                                    "Edit in Studio",
                                    false,
                                    cx.listener(move |this, _, _, cx| {
                                        this.open_studio_with_text(&text, &tag, cx);
                                        cx.stop_propagation();
                                    }),
                                )
                            }))
                            .child(button(
                                SharedString::from(format!("desk-draft-delete-{delete_id}")),
                                "Delete",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.delete_saved(&delete_id);
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        list.into_any_element()
    }

    pub(crate) fn reader_bar(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(reader) = self.reader.clone() else {
            return div().into_any_element();
        };
        let body = reader.body.clone();
        let url = reader.url.clone();
        div()
            .id("desk-reader")
            .mb(px(8.0))
            .p(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(AC_CYAN))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(reader.title.clone())
            .child(div().whitespace_normal().text_size(px(14.0)).child(body))
            .child(
                div()
                    .whitespace_normal()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .child(url),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(button(
                        "desk-reader-copy",
                        "Copy",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.copy_text(
                                &termy_x::trends_desk::copy_entry(&reader.body, &reader.url),
                                cx,
                            );
                            this.action_note = termy_x::trends_desk::copied_mark().into();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-reader-close",
                        "Close",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.reader = None;
                            this.action_note = "Closed the inline view.".into();
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    }

    fn search_box(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let editing = self.field == Some(Field::Filter);
        div()
            .id("desk-filter")
            .track_focus(&self.search_focus)
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(if editing {
                rgb(AC_CYAN)
            } else {
                rgb(BD_DEFAULT)
            })
            .bg(if editing {
                rgb(BG_INPUT)
            } else {
                rgb(BG_BUTTON)
            })
            .text_size(px(12.0))
            .min_w(px(160.0))
            .min_h(px(36.0))
            .flex_shrink_0()
            .cursor_text()
            .hover(|style| style.border_color(rgb(AC_PINK)))
            .child(termy_x::trends_desk::search_label(
                editing,
                &self.filter_text,
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.field = Some(Field::Filter);
                    this.search_focus.focus(window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.on_search_key(event, cx);
            }))
            .into_any_element()
    }

    pub(crate) fn on_search_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        self.field = Some(Field::Filter);
        let key = event.keystroke.key.as_str();
        let ch = event.keystroke.key_char.as_deref();
        match termy_x::trends_desk::search_edit(&self.filter_text, key, ch) {
            termy_x::trends_desk::SearchEdit::Submit(term) => {
                self.filter_text = term;
                self.run_live_search(cx);
                self.field = None;
            }
            termy_x::trends_desk::SearchEdit::Close => self.field = None,
            termy_x::trends_desk::SearchEdit::Text(text) => self.filter_text = text,
            termy_x::trends_desk::SearchEdit::Ignore => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// A small labelled field. Clicking it starts editing: the chip becomes
    /// an input-style box and a blinking caret shows where typing lands, so
    /// "is this editable?" never has to be guessed.
    pub(crate) fn field_chip(
        &self,
        id: &'static str,
        label: &str,
        value: &str,
        field: Field,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let active = self.field == Some(field);
        let shown = if active {
            // The caret rides at the end, where every chip keystroke lands.
            let caret = if self.caret_blink_on { "▏" } else { "" };
            if value.is_empty() {
                format!("{label}: type here{caret}")
            } else {
                format!("{label}: {value}{caret}")
            }
        } else if value.is_empty() {
            format!("{label} — click to edit")
        } else {
            format!("{label}: {value}")
        };
        button(
            id,
            shown,
            active,
            cx.listener(move |this, _, window, cx| {
                this.field = Some(field);
                this.focus_handle.focus(window, cx);
                cx.notify();
            }),
        )
    }

    /// The header line that names what drafts actually run on. The old pill
    /// said "Hermes agent @url" no matter which provider was chosen, which
    /// read as a error message parked in the title bar.
    pub(crate) fn draft_provider_line(&self) -> String {
        let label = termy_x::trends_desk::provider_label(&self.settings.take_provider);
        match termy_x::trends_desk::provider_model(&self.settings.take_provider) {
            Some(model) => format!("AI drafts via {label} · {model}"),
            None => format!("AI drafts via {label}"),
        }
    }

    pub(crate) fn footer(&self) -> gpui_kit::AnyElement {
        div()
            .px(px(16.0))
            .py(px(8.0))
            .text_size(px(11.0))
            .text_color(rgb(TX_MUTED))
            .bg(rgb(BG_NAV))
            .child(format!("{GPU_NOTE} {IMAGE_QUOTE_NOTE}"))
            .into_any_element()
    }
}

fn hermes_key_label(key: &str, editing: bool) -> String {
    if editing {
        return key.to_string();
    }
    if key.trim().is_empty() {
        String::new()
    } else {
        "saved".into()
    }
}

/// A section heading on the settings page, so each control sits under a
/// stated purpose instead of a flat wall of chips.
pub(super) fn section_title(text: &str) -> gpui_kit::AnyElement {
    div()
        .mt(px(12.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TX_SECONDARY))
        .child(text.to_string())
        .into_any_element()
}

fn parent_author(desk: &TrendsDesk, url: &str) -> String {
    if let Some(name) = desk.pack.authors.get(url) {
        let name = name.trim().trim_start_matches('@');
        if !name.is_empty() {
            return name.to_string();
        }
    }
    let wanted = termy_x::trends_desk::status_id(url);
    for column in &desk.columns {
        for post in &column.view.posts {
            let same = post.url == url
                || wanted
                    .as_ref()
                    .is_some_and(|id| post.id == *id || post.url.contains(id));
            if !same {
                continue;
            }
            let name = post.author.trim().trim_start_matches('@');
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }
    String::new()
}

fn draft_post_control(
    id: &str,
    url: &str,
    desk: &TrendsDesk,
    cx: &mut Context<TrendsDesk>,
) -> gpui_kit::AnyElement {
    if let Some(mark) = desk.pack.receipts.iter().rev().find(|mark| {
        mark.status == "confirmed"
            && (mark.card_id == id
                || (!url.trim().is_empty() && (mark.parent_url == url || mark.reply_url == url)))
    }) {
        let when = termy_x::trends_desk::format_clock(
            mark.at_unix,
            termy_x::trends_desk::local_offset_secs(mark.at_unix),
        );
        let link = if mark.reply_url.is_empty() {
            mark.parent_url.clone()
        } else {
            mark.reply_url.clone()
        };
        return div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(28.0))
                    .text_color(rgb(AC_GOLD))
                    .child("✓"),
            )
            .child(format!("Posted ✓ {when}"))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(link),
            )
            .into_any_element();
    }
    let busy = desk.draft_busy.contains(id);
    let error = desk.draft_errors.get(id).cloned();
    let label = if busy {
        "Posting…".to_string()
    } else if error.is_some() {
        "Retry".to_string()
    } else {
        termy_x::trends_desk::draft_reply_label(url, &parent_author(desk, url))
    };
    let post_id = id.to_string();
    let mut column = div().flex().flex_col().gap(px(6.0));
    if let Some(error) = error {
        column = column.child(
            div()
                .text_color(rgb(AC_ERROR))
                .whitespace_normal()
                .child(error),
        );
    }
    column
        .child(
            div()
                .id(SharedString::from(format!("desk-draft-post-{post_id}")))
                .w_full()
                .min_h(px(56.0))
                .px(px(16.0))
                .py(px(12.0))
                .rounded(px(10.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(AC_CYAN))
                .text_size(px(16.0))
                .text_color(rgb(TX_INVERSE))
                .cursor_pointer()
                .child(label)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        if !busy {
                            this.post_saved(post_id.clone(), cx);
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }),
                ),
        )
        .into_any_element()
}

/// Prev and Next. Tall enough to hit, and they do not shrink when the title is long.
pub(crate) fn page_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    handler: impl Fn(&gpui_kit::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    let label = label.into();
    let tip = label.clone();
    let hit = termy_x::trends_desk::PAGE_BAR_HIT;
    div()
        .id(id.into())
        .flex_shrink_0()
        .min_w(px(72.0))
        .h(px(hit))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(BD_DEFAULT))
        .bg(rgb(BG_BUTTON))
        .text_size(px(14.0))
        .text_color(rgb(TX_PRIMARY))
        .cursor_pointer()
        .hover(|style| {
            style
                .bg(rgb(BG_CARD_HOVER))
                .border_color(rgb(AC_PINK))
                .text_color(rgb(AC_GOLD))
        })
        .active(|style| style.bg(rgb(AC_PINK)).text_color(rgb(TX_INVERSE)))
        .tooltip(move |_, cx| cx.new(|_| HintView { text: tip.clone() }).into())
        .child(label)
        .on_mouse_down(MouseButton::Left, handler)
        .into_any_element()
}

pub(crate) struct HintView {
    pub(crate) text: SharedString,
}

impl Render for HintView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(360.0))
            .p(px(8.0))
            .rounded(px(8.0))
            .bg(rgb(BG_CARD))
            .text_size(px(12.0))
            .text_color(rgb(TX_PRIMARY))
            .child(self.text.clone())
    }
}

pub(crate) fn follow_loop(cx: &mut Context<super::TrendsDesk>) {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            let _ = this.update(cx, |_desk, cx| cx.notify());
        }
    })
    .detach();
}
