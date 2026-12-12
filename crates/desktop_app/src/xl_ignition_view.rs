//! The Ignition tab: today's post, today's replies, and whether it worked.
//!
//! `brief_lines` renders the panel data so the empty states are asserted
//! headlessly; `ignition_view` lays the same content out with design tokens.
//! Every button here does one concrete thing.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::Nav;
use termy_x::trends_desk::ignition::{DayResult, EmptyReason, IgnitionBrief, ReplyPick, Window};

use super::design::*;
use super::{TrendsDesk, button};

/// Human-readable age: minutes under an hour, hours above.
pub fn age_label(age_secs: i64) -> String {
    let minutes = (age_secs / 60).max(0);
    if minutes < 60 {
        format!("{minutes}m")
    } else {
        let hours = minutes / 60;
        let rest = minutes % 60;
        if rest == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rest}m")
        }
    }
}

/// Thousands separators, so 12400 reads as 12,400 at a glance.
pub fn commas(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Yesterday's result as a sentence, with an honest first-day empty state.
pub fn yesterday_line(day: &Option<DayResult>) -> String {
    match day {
        Some(day) => format!(
            "Yesterday · {} · {} views · {} likes · {} replies",
            if day.posts == 1 {
                "1 post".to_string()
            } else {
                format!("{} posts", day.posts)
            },
            commas(day.views),
            commas(day.likes),
            commas(day.replies)
        ),
        None => "Nothing published yet. Your first post starts the streak.".to_string(),
    }
}

/// The 7-day trend, or `None` when there is not enough history to compare.
pub fn window_line(window: &Option<Window>) -> Option<String> {
    window.as_ref().map(|window| {
        format!(
            "{}d trend · likes {:+.0}% · views {:+.0}%",
            window.days, window.delta_likes, window.delta_views
        )
    })
}

/// One bar of the 14-day sparkline.
#[derive(Debug, Clone, PartialEq)]
pub struct SparkBar {
    pub day: String,
    pub views: u64,
    /// Pixels, between 2 (a quiet day is a stub, not a hole) and `full`.
    pub height: f32,
    pub today: bool,
}

/// Scale a day series to bar heights: best day is `full`, zero days stub.
pub fn sparkline(series: &[DayResult], full: f32) -> Vec<SparkBar> {
    let best = series.iter().map(|day| day.views).max().unwrap_or(0);
    let stub = 2.0_f32;
    series
        .iter()
        .enumerate()
        .map(|(index, day)| {
            let height = if best == 0 {
                stub
            } else {
                (day.views as f32 / best as f32 * full).max(stub)
            };
            SparkBar {
                day: day.day.clone(),
                views: day.views,
                height,
                today: index + 1 == series.len(),
            }
        })
        .collect()
}

/// Every line of panel *data*, for tests and for copying the brief.
///
/// This deliberately contains data only — no section headings. The panel used
/// to re-render this list and filter it by string prefix, which is what put
/// the post idea and every reply on the page twice under "Did it work".
pub fn brief_lines(brief: &IgnitionBrief) -> Vec<String> {
    let mut out = vec![format!("{} · {} day streak", brief.date, brief.streak_days)];
    match &brief.idea {
        Some(idea) => {
            out.push(idea.title.clone());
            out.push(idea.text.clone());
        }
        None => out.push("No idea yet. Pick one from Content Map.".to_string()),
    }
    if brief.replies.is_empty() {
        out.push(match brief.empty_reason {
            Some(EmptyReason::NoFreshReplies) => "Nothing fresh to reply to.".to_string(),
            _ => "No replies picked yet.".to_string(),
        });
    } else {
        for pick in &brief.replies {
            // The post itself, then who said it: the text is the reason the
            // row exists, so it leads.
            out.push(pick.text.clone());
            out.push(format!(
                "@{} · {} · {:.0}/h",
                pick.author,
                age_label(pick.age_secs),
                pick.heat
            ));
        }
    }
    out.push(yesterday_line(&brief.did_it_work.yesterday));
    if let Some(line) = window_line(&brief.did_it_work.window_7) {
        out.push(line);
    }
    out
}

fn heading(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TX_SECONDARY))
        .child(text.to_string())
        .into_any_element()
}

fn hint(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(12.0))
        .text_color(rgb(TX_MUTED))
        .whitespace_normal()
        .child(text.to_string())
        .into_any_element()
}

/// A labelled number, the way a stat should read.
fn stat(label: &str, value: &str, tint: u32, muted: bool) -> gpui_kit::AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(18.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if muted { TX_MUTED } else { tint }))
                .child(value.to_string()),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(rgb(TX_MUTED))
                .child(label.to_string()),
        )
        .into_any_element()
}

fn panel() -> gpui_kit::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BD_FOCUS))
}

impl TrendsDesk {
    /// One reply row: who, how fresh, how hot, the post, and what you can do.
    fn ignition_reply_row(&self, pick: &ReplyPick, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let write_url = pick.url.clone();
        let write_id = pick.card_id.clone();
        let copy_url = pick.url.clone();
        let card_id = pick.card_id.clone();
        let opp_badge = self
            .all_posts()
            .find(|post| post.id == pick.card_id)
            .and_then(|post| self.opportunity_for(post));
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
                            .child(format!("@{}", pick.author)),
                    )
                    .child(div().text_size(px(11.0)).text_color(rgb(AC_GOLD)).child(
                        match opp_badge {
                            Some(badge) => format!(
                                "{} · {:.0}/h · {badge}",
                                age_label(pick.age_secs),
                                pick.heat
                            ),
                            None => format!("{} · {:.0}/h", age_label(pick.age_secs), pick.heat),
                        },
                    )),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .whitespace_normal()
                    .text_color(rgb(TX_PRIMARY))
                    .child(pick.text.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .items_center()
                    .child(button(
                        SharedString::from(format!("desk-ignition-write-{card_id}")),
                        "Write reply",
                        true,
                        cx.listener(move |this, _, _, cx| {
                            this.jump_to_reply(&write_id, &write_url, cx);
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-ignition-copy-{card_id}")),
                        "Copy link",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.copy_text(&copy_url, cx);
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn ignition_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let Some(brief) = &self.ignition else {
            return div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(heading("IGNITION"))
                .child(hint("Reading your desk…"))
                .child(button(
                    "desk-ignition-refresh",
                    "Refresh",
                    false,
                    cx.listener(|this, _, _, cx| this.refresh_ignition(cx)),
                ))
                .into_any_element();
        };

        let fresh = self.column_fresh_count();
        let drafts = self.draft_count;
        let streak = brief.streak_days;
        let subtitle = match streak {
            0 => format!("No streak yet · {fresh} fresh to reply to"),
            1 => format!("1 day streak · {fresh} fresh to reply to"),
            n => format!("{n} day streak · {fresh} fresh to reply to"),
        };

        let page = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            // ── header ────────────────────────────────────────────────────
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(TX_PRIMARY))
                                    .child(brief.date.clone()),
                            )
                            .child(hint(&subtitle)),
                    )
                    .child(button(
                        "desk-ignition-refresh",
                        if self.ignition_busy {
                            "Refreshing…"
                        } else {
                            "Refresh"
                        },
                        false,
                        cx.listener(|this, _, _, cx| this.refresh_ignition(cx)),
                    )),
            )
            .child(self.equation_strip(cx))
            // ── 1. today's post ───────────────────────────────────────────
            .child(heading("1 · POST SOMETHING"))
            .child(match &brief.idea {
                Some(idea) => panel()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .whitespace_normal()
                            .text_color(rgb(TX_PRIMARY))
                            .child(idea.text.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .items_center()
                            .child(button(
                                "desk-ignition-use-idea",
                                "Write this post",
                                true,
                                cx.listener(|this, _, _, cx| this.use_ignition_idea(cx)),
                            ))
                            .child(button(
                                "desk-ignition-more-ideas",
                                "More ideas",
                                false,
                                cx.listener(|this, _, _, cx| this.nav(Nav::ContentMap, cx)),
                            )),
                    )
                    .into_any_element(),
                None => panel()
                    .child(hint(
                        "No idea yet. The Content Map turns your niche into specific posts.",
                    ))
                    .child(button(
                        "desk-ignition-open-map",
                        "Open Content Map",
                        true,
                        cx.listener(|this, _, _, cx| this.nav(Nav::ContentMap, cx)),
                    ))
                    .into_any_element(),
            })
            // ── 2. today's replies ────────────────────────────────────────
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(heading("2 · REPLY TO WHAT'S HOT"))
                    .child(button(
                        "desk-ignition-reply-feed",
                        format!("Reply Feed ({fresh})"),
                        false,
                        cx.listener(|this, _, _, cx| this.nav(Nav::Columns, cx)),
                    )),
            )
            .child(if brief.replies.is_empty() {
                panel()
                    .child(hint(match brief.empty_reason {
                        Some(EmptyReason::NoFreshReplies) => {
                            "Nothing fresh right now. Press Refresh and this fills in."
                        }
                        _ => "Open the Reply Feed to fetch today's posts.",
                    }))
                    .child(button(
                        "desk-ignition-fetch-feed",
                        "Open Reply Feed",
                        true,
                        cx.listener(|this, _, _, cx| this.nav(Nav::Columns, cx)),
                    ))
                    .into_any_element()
            } else {
                let mut list = div().flex().flex_col().gap(px(8.0));
                for pick in &brief.replies {
                    list = list.child(self.ignition_reply_row(pick, cx));
                }
                list.into_any_element()
            })
            // ── 3. did it work ────────────────────────────────────────────
            .child(heading("3 · DID IT WORK"))
            .child(
                panel()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(26.0))
                            .child(stat(
                                "day streak",
                                &streak.to_string(),
                                AC_GOLD,
                                streak == 0,
                            ))
                            .child(stat(
                                "views yesterday",
                                &brief
                                    .did_it_work
                                    .yesterday
                                    .as_ref()
                                    .map_or_else(|| "—".to_string(), |day| commas(day.views)),
                                AC_CYAN,
                                brief.did_it_work.yesterday.is_none(),
                            ))
                            .child(stat(
                                "likes yesterday",
                                &brief
                                    .did_it_work
                                    .yesterday
                                    .as_ref()
                                    .map_or_else(|| "—".to_string(), |day| commas(day.likes)),
                                AC_CYAN,
                                brief.did_it_work.yesterday.is_none(),
                            ))
                            .child(stat("drafts ready", &drafts.to_string(), TX_PRIMARY, false))
                            .child(stat("fresh replies", &fresh.to_string(), TX_PRIMARY, false)),
                    )
                    .child(hint(&yesterday_line(&brief.did_it_work.yesterday)))
                    .children(window_line(&brief.did_it_work.window_7).map(|line| hint(&line)))
                    // 14 days of views, oldest to today. A quiet day is a
                    // stub so the shape of the fortnight stays readable.
                    .child(
                        div().flex().flex_row().items_end().gap(px(3.0)).children(
                            sparkline(&brief.did_it_work.series, 28.0)
                                .into_iter()
                                .map(|bar| {
                                    div().w(px(10.0)).h(px(bar.height)).rounded(px(2.0)).bg(rgb(
                                        if bar.today {
                                            AC_GOLD
                                        } else if bar.views == 0 {
                                            TX_MUTED
                                        } else {
                                            AC_CYAN
                                        },
                                    ))
                                }),
                        ),
                    )
                    .child(hint("Last 14 days of views · today in gold"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(button(
                                "desk-ignition-history",
                                "Open History",
                                false,
                                cx.listener(|this, _, _, cx| this.nav(Nav::History, cx)),
                            ))
                            .child(button(
                                "desk-ignition-drafts",
                                format!("Open Drafts ({drafts})"),
                                false,
                                cx.listener(|this, _, _, cx| this.nav(Nav::Draft, cx)),
                            )),
                    ),
            );

        page.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use termy_x::trends_desk::ignition::*;

    #[test]
    fn brief_lines_render_every_panel_and_its_empty_state() {
        let empty = IgnitionBrief::empty("2026-11-29");
        let lines = brief_lines(&empty);
        assert!(lines.iter().any(|line| line.contains("day streak")));
        assert!(
            lines
                .iter()
                .any(|line| line.contains("Pick one from Content Map"))
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("Nothing published yet"))
        );
        // Headings are UI labels, never data.
        assert!(!lines.iter().any(|line| line.starts_with("DID IT")));
        assert!(!lines.iter().any(|line| line.starts_with("Today's")));
    }

    /// The gobbledygook bug: the panel re-rendered this list and filtered it
    /// by string prefix, so the idea and every reply showed up twice under
    /// "Did it work". Every line must be unique and appear once.
    #[test]
    fn brief_lines_never_repeat_a_row() {
        let mut brief = IgnitionBrief::empty("2026-11-29");
        brief.streak_days = 4;
        brief.idea = Some(PostIdea {
            title: "The F-150 sponge".into(),
            text: "detail the trucks".into(),
            source: IdeaSource::Draft,
        });
        brief.replies = (0..3)
            .map(|n| ReplyPick {
                card_id: format!("{n}"),
                author: format!("user{n}"),
                text: format!("post number {n}"),
                url: format!("https://x.com/i/status/{n}"),
                heat: 100.0 - n as f64,
                age_secs: 600,
            })
            .collect();
        brief.did_it_work.yesterday = Some(DayResult {
            day: "2026-11-28".into(),
            posts: 1,
            views: 12_400,
            likes: 300,
            replies: 3,
        });

        let lines = brief_lines(&brief);
        let mut seen = std::collections::HashSet::new();
        for line in &lines {
            assert!(seen.insert(line.clone()), "duplicate line: {line}");
        }
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.contains("post number"))
                .count(),
            3,
            "each reply appears exactly once"
        );
        assert!(lines.iter().any(|line| line.contains("4 day streak")));
        assert!(lines.iter().any(|line| line.contains("F-150")));
        assert!(lines.iter().any(|line| line.contains("12,400 views")));
    }

    #[test]
    fn yesterday_line_reads_as_a_sentence_and_handles_the_first_day() {
        assert_eq!(
            yesterday_line(&None),
            "Nothing published yet. Your first post starts the streak."
        );
        let day = Some(DayResult {
            day: "2026-11-28".into(),
            posts: 2,
            views: 12_400,
            likes: 300,
            replies: 7,
        });
        let line = yesterday_line(&day);
        assert!(line.contains("2 posts"), "got {line}");
        assert!(line.contains("12,400 views"), "got {line}");
        assert!(line.contains("300 likes"));
        assert!(line.contains("7 replies"));
    }

    #[test]
    fn window_line_is_absent_without_history() {
        assert!(window_line(&None).is_none());
        let window = Some(Window {
            days: 7,
            delta_likes: 42.0,
            delta_views: -12.0,
        });
        let line = window_line(&window).unwrap();
        assert!(line.contains("7d trend"));
        assert!(line.contains("+42%"));
        assert!(line.contains("-12%"));
    }

    #[test]
    fn age_label_switches_from_minutes_to_hours() {
        assert_eq!(age_label(0), "0m");
        assert_eq!(age_label(59 * 60), "59m");
        assert_eq!(age_label(60 * 60), "1h");
        assert_eq!(age_label(95 * 60), "1h 35m");
    }

    #[test]
    fn commas_group_thousands() {
        assert_eq!(commas(0), "0");
        assert_eq!(commas(999), "999");
        assert_eq!(commas(1_000), "1,000");
        assert_eq!(commas(12_400), "12,400");
        assert_eq!(commas(1_234_567), "1,234,567");
    }

    fn day(day_key: &str, views: u64) -> DayResult {
        DayResult {
            day: day_key.to_string(),
            posts: 1,
            views,
            likes: 10,
            replies: 2,
        }
    }

    #[test]
    fn sparkline_scales_the_best_day_to_full_height() {
        let series: Vec<DayResult> = vec![
            day("2026-11-27", 250),
            day("2026-11-28", 1_000),
            day("2026-11-29", 0),
        ];
        let bars = sparkline(&series, 28.0);
        assert_eq!(bars.len(), 3);
        assert!((bars[1].height - 28.0).abs() < 0.01, "best day is tallest");
        assert!(
            bars[2].height >= 2.0,
            "a zero day still shows a stub, not a hole"
        );
        assert!(bars[0].height > 2.0 && bars[0].height < 28.0);
        assert!(!bars[0].today && bars[2].today, "the last bar is today");
    }

    #[test]
    fn sparkline_of_nothing_is_nothing() {
        assert!(sparkline(&[], 28.0).is_empty());
    }

    #[test]
    fn sparkline_today_bar_is_gold() {
        let series: Vec<DayResult> = vec![day("2026-11-28", 10), day("2026-11-29", 10)];
        let bars = sparkline(&series, 28.0);
        assert!(!bars[0].today);
        assert!(bars[1].today);
    }
}
