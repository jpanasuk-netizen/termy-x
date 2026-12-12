//! The Ideas (Content Map) and Swipe file tabs.

use gpui_kit::{Context, IntoElement, ParentElement, SharedString, Styled, div, px, rgb};
use termy_x::trends_desk::{MapPick, VIRAL_MULTIPLE, VaultEntry, vault_status_line};

use super::super::design::*;
use super::super::xl_ignition_view::commas;
use super::super::{Field, TrendsDesk, button};
use super::{LoopConfirm, clip, heading, muted, panel};

impl TrendsDesk {
    pub(crate) fn content_map_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let map = &self.dk.map;
        let pick = self.dk.pick;
        let topic_name = pick
            .topic
            .and_then(|t| map.topics.get(t))
            .map(|topic| topic.name.clone());
        let sub_name = pick.topic.zip(pick.sub).and_then(|(t, s)| map.path(t, s));
        let mut checks = div().flex().flex_col().gap(px(2.0));
        for (label, ok) in map.checklist() {
            checks = checks.child(
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(if ok { AC_OK } else { TX_SECONDARY }))
                    .child(format!("{} {label}", if ok { "✓" } else { "○" })),
            );
        }
        let add_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(self.field_chip(
                "desk-map-input",
                "New item",
                &self.dk.input,
                Field::MapInput,
                cx,
            ))
            .child(button(
                "desk-map-add-topic",
                "Add topic",
                false,
                cx.listener(|this, _, _, cx| {
                    this.map_add(0);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-map-add-sub",
                match &topic_name {
                    Some(name) => format!("Add subtopic → {}", clip(name, 24)),
                    None => "Add subtopic (pick a topic)".into(),
                },
                false,
                cx.listener(|this, _, _, cx| {
                    this.map_add(1);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-map-add-idea",
                match &sub_name {
                    Some(name) => format!("Add idea → {}", clip(name, 32)),
                    None => "Add idea (pick a subtopic)".into(),
                },
                false,
                cx.listener(|this, _, _, cx| {
                    this.map_add(2);
                    cx.notify();
                }),
            ));
        let mut topics = div().flex().flex_row().flex_wrap().gap(px(12.0));
        if map.topics.is_empty() {
            topics = topics.child(muted(
                "No topics yet. Go broader than you think (health, online business, AI). Type one in New item and press Add topic.",
            ));
        }
        for (t, topic) in map.topics.iter().enumerate() {
            // Unpicked topics collapse to a one-line header: rebuilding 22
            // full cards per keystroke in Point A/B is what made typing crawl.
            if pick.topic == Some(t) {
                topics = topics.child(self.topic_card(t, topic, pick, cx));
            } else {
                let ideas: usize = topic.subtopics.iter().map(|s| s.ideas.len()).sum();
                topics = topics.child(button(
                    SharedString::from(format!("desk-map-topic-open-{t}")),
                    format!(
                        "{} · {} subtopics · {} ideas — click to open",
                        topic.name,
                        topic.subtopics.len(),
                        commas(ideas as u64)
                    ),
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.dk.pick = MapPick {
                            topic: Some(t),
                            sub: None,
                        };
                        cx.notify();
                    }),
                ));
            }
        }
        let empty_map = map.topics.is_empty();
        let confirm_reload = self.dk.pending_confirm == Some(LoopConfirm::ReloadStarterMap);
        let subs: usize = map.topics.iter().map(|topic| topic.subtopics.len()).sum();
        let done = map.checklist().iter().filter(|(_, ok)| *ok).count();
        let map_status = format!(
            "{} topics · {} subtopics · {} ideas · {done}/5 map steps done · {} tagged drafts",
            commas(map.topics.len() as u64),
            commas(subs as u64),
            commas(map.idea_count() as u64),
            commas(map.tags.len() as u64),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(heading("Ideas"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(button(
                                "desk-map-starter",
                                if empty_map {
                                    "Load the idea library"
                                } else if confirm_reload {
                                    "Confirm Reload?"
                                } else {
                                    "Reload the idea library"
                                },
                                empty_map || confirm_reload,
                                cx.listener(|this, _, _, cx| {
                                    if this.dk.map.topics.is_empty()
                                        || this.dk.pending_confirm
                                            == Some(LoopConfirm::ReloadStarterMap)
                                    {
                                        this.dk.pending_confirm = None;
                                        this.load_starter_map();
                                    } else {
                                        this.dk.pending_confirm =
                                            Some(LoopConfirm::ReloadStarterMap);
                                        this.dk.note = "Reloading replaces your current topics and ideas. Click 'Confirm Reload?' to continue.".into();
                                    }
                                    cx.notify();
                                }),
                            ))
                            .children((!empty_map && confirm_reload).then(|| {
                                button(
                                    "desk-map-starter-cancel",
                                    "Cancel",
                                    false,
                                    cx.listener(|this, _, _, cx| {
                                        this.dk.pending_confirm = None;
                                        this.dk.note = "Reload cancelled.".into();
                                        cx.notify();
                                    }),
                                )
                            })),
                    ),
            )
            .child(muted(
                "Pick any idea and press 'Draft this' — it opens in Write, ready to go. The library has 22 topics and hundreds of ideas, matched to the niche in your Settings. Reload it any time; reloading replaces the list below.",
            ))
            .child(muted(map_status))
            .children((!self.dk.note.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(AC_GOLD))
                    .child(self.dk.note.clone())
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(self.field_chip(
                        "desk-map-a",
                        "Point A (life they want to escape)",
                        &map.point_a,
                        Field::MapPointA,
                        cx,
                    ))
                    .child(button(
                        "desk-map-swap",
                        "Swap ↔",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.map_swap_points();
                            cx.notify();
                        }),
                    ))
                    .child(self.field_chip(
                        "desk-map-b",
                        "Point B (life you help them reach)",
                        &map.point_b,
                        Field::MapPointB,
                        cx,
                    ))
                    .child(button(
                        "desk-map-suggest",
                        "Surprise me",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.map_suggest_points();
                            cx.notify();
                        }),
                    )),
            )
            .child(muted(
                "Point A is where your reader is stuck today; Point B is where you take them. Both go into every AI draft, so keep them specific — click either box to edit, or pick a pair below.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .children(
                        crate::trends_desk::xl_loop::POINT_SUGGESTIONS
                            .iter()
                            .enumerate()
                            .map(|(index, (title, _, _))| {
                                button(
                                    SharedString::from(format!("desk-map-pair-{index}")),
                                    (*title).to_string(),
                                    false,
                                    cx.listener(move |this, _, _, cx| {
                                        this.map_apply_pair(index);
                                        cx.notify();
                                    }),
                                )
                            }),
                    ),
            )
            .child(checks)
            .child(add_row)
            .child(muted(
                "Enter in New item adds at the level you picked. Idea types that work: pain points, how-to steps, lessons learned, why it matters, harsh truths, your take on popular advice.",
            ))
            .child(topics)
            .into_any_element()
    }

    fn topic_card(
        &self,
        t: usize,
        topic: &termy_x::trends_desk::MapTopic,
        pick: MapPick,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let picked_topic = pick.topic == Some(t);
        let confirm_topic = self.dk.pending_confirm == Some(LoopConfirm::RemoveTopic(t));
        let topic_name = topic.name.clone();
        let mut card = panel()
            .w(px(420.0))
            .border_color(rgb(if picked_topic { AC_PINK } else { BD_FOCUS }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(button(
                        SharedString::from(format!("desk-map-topic-{t}")),
                        format!(
                            "{} · {} subtopics",
                            topic.name,
                            commas(topic.subtopics.len() as u64)
                        ),
                        picked_topic && pick.sub.is_none(),
                        cx.listener(move |this, _, _, cx| {
                            this.dk.pick = MapPick {
                                topic: Some(t),
                                sub: None,
                            };
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-map-topic-del-{t}")),
                        if confirm_topic {
                            "Confirm Remove?"
                        } else {
                            "Remove"
                        },
                        confirm_topic,
                        cx.listener(move |this, _, _, cx| {
                            if this.dk.pending_confirm == Some(LoopConfirm::RemoveTopic(t)) {
                                this.dk.pending_confirm = None;
                                this.dk.map.remove_topic(t);
                                this.dk.pick = MapPick::default();
                                this.dk.expanded_subs.clear();
                                this.dk.note = "Topic removed.".into();
                                this.save_map();
                            } else {
                                this.dk.pending_confirm = Some(LoopConfirm::RemoveTopic(t));
                                this.dk.note = format!(
                                    "Click 'Confirm Remove?' again to delete topic \"{topic_name}\"."
                                );
                            }
                            cx.notify();
                        }),
                    ))
                    .children(confirm_topic.then(|| {
                        button(
                            SharedString::from(format!("desk-map-topic-cancel-{t}")),
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.dk.pending_confirm = None;
                                this.dk.note = "Removal cancelled.".into();
                                cx.notify();
                            }),
                        )
                    })),
            );
        for (s, sub) in topic.subtopics.iter().enumerate() {
            let picked = picked_topic && pick.sub == Some(s);
            let confirm_sub = self.dk.pending_confirm == Some(LoopConfirm::RemoveSubtopic(t, s));
            let sub_name = sub.name.clone();
            let path = format!("{} › {}", topic.name, sub.name);
            let tagged = self.dk.map.tag_count(&path);
            let mut block = div()
                .ml(px(10.0))
                .pl(px(8.0))
                .border_l_2()
                .border_color(rgb(if picked { AC_CYAN } else { BD_DEFAULT }))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .child(button(
                            SharedString::from(format!("desk-map-sub-{t}-{s}")),
                            format!(
                                "{} · {} ideas · {} drafts",
                                sub.name,
                                commas(sub.ideas.len() as u64),
                                commas(tagged as u64)
                            ),
                            picked,
                            cx.listener(move |this, _, _, cx| {
                                this.dk.pick = MapPick {
                                    topic: Some(t),
                                    sub: Some(s),
                                };
                                cx.notify();
                            }),
                        ))
                        .child(button(
                            SharedString::from(format!("desk-map-sub-del-{t}-{s}")),
                            if confirm_sub {
                                "Confirm Remove?"
                            } else {
                                "Remove"
                            },
                            confirm_sub,
                            cx.listener(move |this, _, _, cx| {
                                if this.dk.pending_confirm == Some(LoopConfirm::RemoveSubtopic(t, s))
                                {
                                    this.dk.pending_confirm = None;
                                    this.dk.map.remove_subtopic(t, s);
                                    this.dk.pick = MapPick {
                                        topic: Some(t),
                                        sub: None,
                                    };
                                    this.dk.expanded_subs.retain(|&(et, _)| et != t);
                                    this.dk.note = "Subtopic removed.".into();
                                    this.save_map();
                                } else {
                                    this.dk.pending_confirm =
                                        Some(LoopConfirm::RemoveSubtopic(t, s));
                                    this.dk.note = format!(
                                        "Click 'Confirm Remove?' again to delete subtopic \"{sub_name}\"."
                                    );
                                }
                                cx.notify();
                            }),
                        ))
                        .children(confirm_sub.then(|| {
                            button(
                                SharedString::from(format!("desk-map-sub-cancel-{t}-{s}")),
                                "Cancel",
                                false,
                                cx.listener(|this, _, _, cx| {
                                    this.dk.pending_confirm = None;
                                    this.dk.note = "Removal cancelled.".into();
                                    cx.notify();
                                }),
                            )
                        })),
                );
            // Six at a time: the full library is ~24 ideas per subtopic, and
            // re-rendering all of them per keystroke in Point A/B is what
            // made the tab feel like it was thinking.
            const VISIBLE_IDEAS: usize = 6;
            let expanded = self.dk.expanded_subs.contains(&(t, s));
            let shown = if expanded {
                sub.ideas.len()
            } else {
                sub.ideas.len().min(VISIBLE_IDEAS)
            };
            for (i, idea) in sub.ideas.iter().take(shown).enumerate() {
                let drafted = idea.draft_id.is_some();
                let confirm_idea =
                    self.dk.pending_confirm == Some(LoopConfirm::RemoveIdea(t, s, i));
                block = block.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .whitespace_normal()
                                .max_w(px(220.0))
                                .child(format!("• {}", idea.text)),
                        )
                        .child(button(
                            SharedString::from(format!("desk-map-idea-studio-{t}-{s}-{i}")),
                            "Draft this →",
                            true,
                            cx.listener(move |this, _, _, cx| {
                                this.dk.pending_confirm = None;
                                this.clear_studio_stale_state();
                                this.open_studio_from_idea(t, s, i, cx);
                            }),
                        ))
                        .child(button(
                            SharedString::from(format!("desk-map-idea-draft-{t}-{s}-{i}")),
                            if drafted { "Drafted ✓" } else { "Draft it" },
                            drafted,
                            cx.listener(move |this, _, _, cx| {
                                this.map_draft_idea(t, s, i);
                                cx.notify();
                            }),
                        ))
                        .child(button(
                            SharedString::from(format!("desk-map-idea-del-{t}-{s}-{i}")),
                            if confirm_idea { "Confirm?" } else { "×" },
                            confirm_idea,
                            cx.listener(move |this, _, _, cx| {
                                if this.dk.pending_confirm == Some(LoopConfirm::RemoveIdea(t, s, i))
                                {
                                    this.dk.pending_confirm = None;
                                    this.dk.map.remove_idea(t, s, i);
                                    this.dk.note = "Idea removed.".into();
                                    this.save_map();
                                } else {
                                    this.dk.pending_confirm =
                                        Some(LoopConfirm::RemoveIdea(t, s, i));
                                    this.dk.note =
                                        "Click 'Confirm?' again to delete this idea.".into();
                                }
                                cx.notify();
                            }),
                        ))
                        .children(confirm_idea.then(|| {
                            button(
                                SharedString::from(format!("desk-map-idea-cancel-{t}-{s}-{i}")),
                                "Cancel",
                                false,
                                cx.listener(|this, _, _, cx| {
                                    this.dk.pending_confirm = None;
                                    this.dk.note = "Removal cancelled.".into();
                                    cx.notify();
                                }),
                            )
                        })),
                );
            }
            if sub.ideas.len() > VISIBLE_IDEAS {
                let (t_open, s_open) = (t, s);
                block = block.child(button(
                    SharedString::from(format!("desk-map-idea-more-{t}-{s}")),
                    if expanded {
                        "Show fewer".to_string()
                    } else {
                        format!("Show all {} ideas", commas(sub.ideas.len() as u64))
                    },
                    expanded,
                    cx.listener(move |this, _, _, cx| {
                        if !this.dk.expanded_subs.remove(&(t_open, s_open)) {
                            this.dk.expanded_subs.insert((t_open, s_open));
                        }
                        cx.notify();
                    }),
                ));
            }
            card = card.child(block);
        }
        card.into_any_element()
    }

    pub(crate) fn vault_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let vault = &self.dk.vault;
        let all = vault
            .entries
            .iter()
            .map(VaultEntry::copy_text)
            .collect::<Vec<_>>()
            .join("\n");
        let mut flagged = div().flex().flex_row().flex_wrap().gap(px(10.0));
        let rows = self.flagged_now();
        if rows.is_empty() {
            flagged = flagged.child(muted(
                "Nothing on the desk beats its baseline right now. Refresh columns, or let a few runs build each author's history.",
            ));
        }
        for (post, flag) in rows.iter().take(24) {
            let id = post.id.clone();
            let url = post.url.clone();
            let saved = vault.contains(&post.id, &post.url);
            let remix_entry = VaultEntry::from_post(post, Some(flag), 0);
            let metrics = if post.views > 0 {
                format!(
                    "{} likes · {} reposts · {} replies · {} views",
                    commas(post.likes),
                    commas(post.reposts),
                    commas(post.replies),
                    commas(post.views)
                )
            } else {
                format!(
                    "{} likes · {} reposts · {} replies",
                    commas(post.likes),
                    commas(post.reposts),
                    commas(post.replies)
                )
            };
            flagged = flagged.child(
                panel()
                    .w(px(400.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(AC_PINK))
                            .child(format!(
                                "@{} · {}",
                                post.author.trim_start_matches('@'),
                                flag.short()
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .whitespace_normal()
                            .child(clip(&post.text, 220)),
                    )
                    .child(muted(metrics))
                    .child(muted(flag.label(&post.author)))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(button(
                                SharedString::from(format!("desk-vault-flag-save-{id}")),
                                if saved {
                                    "In Swipe file ✓"
                                } else {
                                    "Save to Swipe file"
                                },
                                saved,
                                cx.listener(move |this, _, _, cx| {
                                    if !this.dk.vault.contains(&id, "") {
                                        this.save_to_vault(&id);
                                    }
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-vault-flag-open-{}", post.id)),
                                "Open",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.open_swipe_url(&url);
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-vault-flag-remix-{}", post.id)),
                                "Remix in Studio",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.dk.pending_confirm = None;
                                    this.clear_studio_stale_state();
                                    this.open_studio_remix_vault(&remix_entry, cx);
                                }),
                            )),
                    ),
            );
        }
        let mut saved = div().flex().flex_row().flex_wrap().gap(px(10.0));
        if vault.entries.is_empty() {
            saved = saved.child(muted(
                "No saved posts yet. Save from the cards or the list above.",
            ));
        }
        for entry in vault.entries.iter().rev() {
            saved = saved.child(self.vault_card(entry, cx));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(heading("Swipe file"))
            .child(muted(format!(
                "Posts that got {VIRAL_MULTIPLE:.0}x+ their author's usual engagement (likes + 2×reposts + replies against the median of that author's other posts this desk has seen; the column's median when there are fewer than 2). Save 20-30, then study why each one worked."
            )))
            .child(muted(vault_status_line(vault)))
            .children((!self.dk.note.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(AC_GOLD))
                    .child(self.dk.note.clone())
            }))
            .child(button(
                "desk-vault-copy-all",
                "Copy all",
                false,
                cx.listener(move |this, _, _, cx| {
                    if all.trim().is_empty() {
                        this.action_note = "Nothing saved in Swipe file to copy yet.".into();
                    } else {
                        this.copy_text(&all, cx);
                        this.action_note = termy_x::trends_desk::copied_mark().into();
                    }
                    cx.notify();
                }),
            ))
            .child(heading(&format!(
                "Flagged on the desk now ({})",
                commas(rows.len() as u64)
            )))
            .child(flagged)
            .child(heading(&format!(
                "Saved ({})",
                commas(vault.entries.len() as u64)
            )))
            .child(saved)
            .into_any_element()
    }

    fn vault_card(&self, entry: &VaultEntry, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let id = entry.id.clone();
        let busy = self.dk.busy.contains(&entry.id);
        let confirm_remove = matches!(
            &self.dk.pending_confirm,
            Some(LoopConfirm::RemoveVault(target)) if target == &entry.id
        );
        let mut reasons = div().flex().flex_col().gap(px(2.0));
        for reason in &entry.reasons {
            reasons = reasons.child(
                div()
                    .text_size(px(13.0))
                    .whitespace_normal()
                    .child(format!("• {reason}")),
            );
        }
        let copy = entry.copy_text();
        let url = entry.url.clone();
        let ai_id = id.clone();
        let del_id = id.clone();
        let remix_entry = entry.clone();
        let metrics = if entry.views > 0 {
            format!(
                "@{} · {} likes · {} reposts · {} replies · {} views",
                entry.author.trim_start_matches('@'),
                commas(entry.likes),
                commas(entry.reposts),
                commas(entry.replies),
                commas(entry.views)
            )
        } else {
            format!(
                "@{} · {} likes · {} reposts · {} replies",
                entry.author.trim_start_matches('@'),
                commas(entry.likes),
                commas(entry.reposts),
                commas(entry.replies)
            )
        };
        panel()
            .w(px(460.0))
            .child(div().text_size(px(13.0)).text_color(rgb(AC_CYAN)).child(metrics))
            .child(
                div()
                    .text_size(px(13.0))
                    .whitespace_normal()
                    .child(clip(&entry.text, 320)),
            )
            .children((!entry.why_flagged.is_empty()).then(|| muted(entry.why_flagged.clone())))
            .child(muted(format!("Why it worked ({}):", entry.reasons_by)))
            .child(reasons)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(button(
                        SharedString::from(format!("desk-vault-ai-{id}")),
                        if busy { "Writing…" } else { "AI reasons" },
                        busy,
                        cx.listener(move |this, _, _, cx| {
                            this.ai_reasons(ai_id.clone(), cx);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-vault-remix-{id}")),
                        "Remix in Studio",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.dk.pending_confirm = None;
                            this.clear_studio_stale_state();
                            this.open_studio_remix_vault(&remix_entry, cx);
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-vault-copy-{id}")),
                        "Copy",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.copy_text(&copy, cx);
                            this.action_note = termy_x::trends_desk::copied_mark().into();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-vault-open-{id}")),
                        "Open",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.open_swipe_url(&url);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-vault-del-{id}")),
                        if confirm_remove {
                            "Confirm Remove?"
                        } else {
                            "Remove"
                        },
                        confirm_remove,
                        cx.listener(move |this, _, _, cx| {
                            if matches!(
                                &this.dk.pending_confirm,
                                Some(LoopConfirm::RemoveVault(target)) if target == &del_id
                            ) {
                                this.dk.pending_confirm = None;
                                this.dk.vault.remove(&del_id);
                                this.save_vault_file();
                                this.dk.note = "Removed from Swipe file.".into();
                            } else {
                                this.dk.pending_confirm =
                                    Some(LoopConfirm::RemoveVault(del_id.clone()));
                                this.dk.note = "Click 'Confirm Remove?' again to delete this item from Swipe file.".into();
                            }
                            cx.notify();
                        }),
                    ))
                    .children(confirm_remove.then(|| {
                        button(
                            SharedString::from(format!("desk-vault-cancel-{id}")),
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.dk.pending_confirm = None;
                                this.dk.note = "Removal cancelled.".into();
                                cx.notify();
                            }),
                        )
                    })),
            )
            .into_any_element()
    }
}
