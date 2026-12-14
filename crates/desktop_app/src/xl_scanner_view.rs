//! The Scanner tab: velocity outliers from the last scan, plus the
//! own-post tracker panel (alerts, pace, CSV export).

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::{ScannerCard, TrackerAlert};

use super::TrendsDesk;
use super::button;
use super::design::*;

fn heading(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TX_MUTED))
        .child(text.to_string())
        .into_any_element()
}

fn panel() -> gpui_kit::Div {
    div()
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(rgb(0x11141c))
        .border_1()
        .border_color(rgb(0x1e2430))
        .flex()
        .flex_col()
        .gap(px(8.0))
}

fn hint(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(12.0))
        .text_color(rgb(TX_SECONDARY))
        .child(text.to_string())
        .into_any_element()
}

fn scanner_card_row(
    card: &ScannerCard,
    cx: &mut Context<super::TrendsDesk>,
) -> gpui_kit::AnyElement {
    let url = card.url.clone();
    let age = super::xl_ignition_view::age_label(
        (termy_x::time::unix_now() - card.created_at.parse::<i64>().unwrap_or(0)).max(0),
    );
    panel()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TX_PRIMARY))
                        .child(format!("@{}", card.author.trim_start_matches('@'))),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(AC_GOLD))
                        .child(format!(
                            "{age} · {:.0} {} · {} views / {} likes",
                            card.velocity_per_h, card.velocity_basis, card.views, card.likes
                        )),
                ),
        )
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .max_h(px(54.0))
                .overflow_hidden()
                .whitespace_normal()
                .text_color(rgb(TX_PRIMARY))
                .child(card.text.clone()),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.0))
                .child(button(
                    SharedString::from(format!("desk-scanner-open-{}", card.id)),
                    "Open post",
                    false,
                    cx.listener({
                        let url = url.clone();
                        move |this, _, _, cx| this.open_status_link(&url, cx)
                    }),
                ))
                .child(button(
                    SharedString::from(format!("desk-scanner-copy-{}", card.id)),
                    "Copy link",
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.copy_text(&url, cx);
                        cx.notify();
                    }),
                )),
        )
        .into_any_element()
}

fn alert_row(alert: &TrackerAlert) -> gpui_kit::AnyElement {
    let tint = if alert.kind == "spike" {
        AC_GOLD
    } else if alert.kind == "milestone" {
        AC_CYAN
    } else {
        TX_SECONDARY
    };
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(rgb(tint))
                .child(format!("{} · {}", alert.kind, alert.detail)),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(rgb(TX_MUTED))
                .child(alert.url.clone()),
        )
        .into_any_element()
}

impl super::TrendsDesk {
    pub(crate) fn scanner_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let cards = &self.scanner_cards;
        let alerts = &self.tracker_alerts;
        let mut page = div().flex().flex_col().gap(px(14.0)).child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TX_PRIMARY))
                        .child("Scanner"),
                )
                .child(button(
                    "desk-scanner-run",
                    if self.scanner_busy {
                        "Scanning…"
                    } else {
                        "Scan now"
                    },
                    false,
                    cx.listener(|this, _, _, cx| this.run_scanner_now(cx)),
                )),
        );

        page = page
            .child(hint(
                "Posts beating the clock in your subjects, ranked by engagement per hour since they were posted. One search per subject, nothing invented: every number was read from X at scan time.",
            ))
            .child(heading("TOP FINDS"))
            .child(if cards.is_empty() {
                panel()
                    .child(hint(
                        "Nothing yet. Scan now reads your subjects' live searches and keeps the ten fastest posts.",
                    ))
                    .into_any_element()
            } else {
                let mut list = div().flex().flex_col().gap(px(8.0));
                for card in cards {
                    list = list.child(scanner_card_row(card, cx));
                }
                list.into_any_element()
            })
            .child(heading("YOUR POSTS · TRACKER"))
            .child(if alerts.is_empty() {
                panel()
                    .child(hint(
                        "No spikes or milestones yet. Your published posts are read every 10 minutes for 24 hours.",
                    ))
                    .into_any_element()
            } else {
                let mut list = div().flex().flex_col().gap(px(8.0));
                for alert in alerts.iter().rev().take(10) {
                    list = list.child(alert_row(alert));
                }
                list.into_any_element()
            })
            .child(button(
                "desk-tracker-export",
                "Export tracker CSV",
                false,
                cx.listener(|this, _, _, cx| this.export_tracker_csv(cx)),
            ));

        page.into_any_element()
    }
}
