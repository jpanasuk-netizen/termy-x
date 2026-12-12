//! Wrapped, editable text inside the Ignition pink reply box.
//!
//! The take is shaped once per hard line to measure each grapheme, then
//! soft-wrapped to the box width (`wrap_by_width`). Every visual row is
//! painted with its own selection band and the caret, and the painted rows
//! are remembered in `TrendsDesk::reply_layout` so clicks, drags, and
//! Up/Down/Home/End move over exactly the rows on screen.

use std::cell::RefCell;
use std::hash::{Hash, Hasher};

use gpui_kit::{
    AppContext, Bounds, ContentMask, Context, Font, FontWeight, Hsla, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, SharedString, StatefulInteractiveElement,
    Styled, TextAlign, TextRun, canvas, div, fill, point, px, rgb, size,
};
use termy_x::draft_edit::{
    Motion, PaintedLine, ReplyLayout, grapheme_ranges, hard_lines, wrap_by_width,
};
use termy_x::trends_desk::ReplyPhase;

use crate::trends_desk::TrendsDesk;

pub(crate) const REPLY_FONT: f32 = 15.0;
pub(crate) const REPLY_LINE: f32 = 22.0;
/// Room kept at the right edge so the caret after the last glyph is visible.
const CARET_ROOM: f32 = 3.0;
/// The caret blink period, in milliseconds. On/off halves of 530ms, the
/// cadence most editors use.
pub(crate) const CARET_BLINK_MS: u64 = 530;

struct ReplySnap {
    text: String,
    caret: usize,
    selection: Option<(usize, usize)>,
    /// Drafting…/streaming text: painted dim, no caret.
    dim: bool,
    /// The blink phase at element-build time. False = this frame hides the
    /// caret; the blink loop repaints with it true again.
    caret_on: bool,
}

/// One wrapped row, fully shaped. Caching these is what makes repaints cheap:
/// a caret blink or selection drag reuses the shaped text and only redraws
/// the selection/caret quads on top.
#[derive(Clone)]
struct CachedRow {
    start: usize,
    end: usize,
    shaped: Option<gpui_kit::ShapedLine>,
    /// (byte offset within the text, x relative to the row's left edge).
    stops: Vec<(usize, f32)>,
}

/// Everything a paint needs for a given (text, width): the shaped rows and
/// the fallback advance. Shaping every row was the dominant per-frame cost.
struct MeasureCache {
    key: u64,
    max_w: f32,
    rows: Vec<CachedRow>,
    advance: f32,
}

thread_local! {
    static MEASURE: RefCell<Option<MeasureCache>> = const { RefCell::new(None) };
}

/// Identity of a measurement: the text and the width it wraps to.
fn measure_key(text: &str, max_w: f32) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    max_w.to_bits().hash(&mut hasher);
    hasher.finish()
}

/// A caret that blinks off mid-typing looks like the keystrokes are not
/// landing. While the user is actively typing the caret stays solid; only
/// after a second of stillness does the blink cycle resume.
pub(crate) fn blink_should_toggle(
    last_edit: Option<std::time::Instant>,
    now: std::time::Instant,
) -> bool {
    const STILL: std::time::Duration = std::time::Duration::from_secs(1);
    last_edit.is_none_or(|edit| now.duration_since(edit) >= STILL)
}

/// The cached shaped rows for this text and width, if nothing changed since
/// the last paint.
fn cached_rows(text: &str, max_w: f32) -> Option<(Vec<CachedRow>, f32)> {
    let key = measure_key(text, max_w);
    MEASURE.with(|slot| {
        let guard = slot.borrow();
        let cached = guard.as_ref()?;
        (cached.key == key && cached.max_w == max_w).then(|| (cached.rows.clone(), cached.advance))
    })
}

fn store_rows(text: &str, max_w: f32, rows: Vec<CachedRow>, advance: f32) {
    let key = measure_key(text, max_w);
    MEASURE.with(|slot| {
        *slot.borrow_mut() = Some(MeasureCache {
            key,
            max_w,
            rows,
            advance,
        });
    });
}

struct ReplyPaint {
    layout: ReplyLayout,
    quads: Vec<gpui_kit::PaintQuad>,
    glyphs: Vec<(gpui_kit::Point<Pixels>, gpui_kit::ShapedLine)>,
    clip: Bounds<Pixels>,
}

fn color(hex: u32, alpha: f32) -> Hsla {
    let mut c = Hsla::from(rgb(hex));
    c.a = alpha;
    c
}

fn reply_font() -> Font {
    Font {
        family: "sans-serif".into(),
        weight: FontWeight::NORMAL,
        ..gpui_kit::font("")
    }
}

fn run(len: usize, font: &Font, color: Hsla) -> Vec<TextRun> {
    vec![TextRun {
        len,
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }]
}

impl TrendsDesk {
    /// The wrapped text area for the pink reply box.
    pub(crate) fn reply_text_canvas(
        &self,
        text: &str,
        caret: &termy_x::draft_edit::DraftCaret,
        dim: bool,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        self.editor_text_canvas(&self.reply_layout, text, caret, dim, false, cx)
    }

    /// The wrapped text area for Post Studio's original-post editor.
    pub(crate) fn studio_body_canvas(
        &self,
        text: &str,
        caret: &termy_x::draft_edit::DraftCaret,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        self.editor_text_canvas(&self.studio.layout, text, caret, false, true, cx)
    }

    fn editor_text_canvas(
        &self,
        current_layout: &ReplyLayout,
        text: &str,
        caret: &termy_x::draft_edit::DraftCaret,
        dim: bool,
        for_studio: bool,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let rows = current_layout.rows_for(text);
        let len = text.len();
        let snap = ReplySnap {
            text: text.to_string(),
            caret: caret.caret.min(len),
            selection: caret
                .selection()
                .map(|(a, b)| (a.min(len), b.min(len)))
                .filter(|(a, b)| a < b),
            dim,
            caret_on: self.caret_blink_on,
        };
        let entity = cx.entity();
        div()
            .relative()
            .w_full()
            .min_w(px(0.0))
            .h(px(rows as f32 * REPLY_LINE))
            .child(
                canvas(
                    move |bounds, window, _cx| paint_reply(bounds, window, &snap),
                    move |_bounds, painted, window, cx| {
                        window.with_content_mask(
                            Some(ContentMask {
                                bounds: painted.clip,
                            }),
                            |window| {
                                for quad in &painted.quads {
                                    window.paint_quad(quad.clone());
                                }
                                for (origin, line) in &painted.glyphs {
                                    let _ = line.paint(
                                        *origin,
                                        px(REPLY_LINE),
                                        TextAlign::Left,
                                        None,
                                        window,
                                        cx,
                                    );
                                }
                            },
                        );
                        let painted_rows = painted.layout.lines.len().max(1);
                        let layout = painted.layout;
                        let grew = painted_rows != rows;
                        entity.update(cx, |desk, _cx| {
                            if for_studio {
                                desk.studio.layout = layout;
                            } else {
                                desk.reply_layout = layout;
                            }
                        });
                        if grew {
                            let entity = entity.clone();
                            window.on_next_frame(move |_, cx| {
                                entity.update(cx, |_, cx| cx.notify());
                            });
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}

fn paint_reply(
    bounds: Bounds<Pixels>,
    window: &mut gpui_kit::Window,
    snap: &ReplySnap,
) -> ReplyPaint {
    let font = reply_font();
    let text = snap.text.as_str();
    let left: f32 = bounds.origin.x.into();
    let top: f32 = bounds.origin.y.into();
    let width: f32 = bounds.size.width.into();
    let max_w = (width - CARET_ROOM).max(24.0);
    let text_color = if snap.dim {
        color(0xffe56a, 0.55)
    } else {
        color(0xffe56a, 1.0)
    };
    let selection_color = color(0x7af6ff, 0.35);
    let caret_color = color(0x7af6ff, 1.0);

    // Shape once per (text, width). A blink, a selection drag, or any
    // repaint with unchanged text reuses the shaped rows whole — the paint
    // then only recomputes selection/caret quads, which is nearly free.
    let (rows, advance) = if let Some((rows, advance)) = cached_rows(text, max_w) {
        (rows, advance)
    } else {
        let graphemes = grapheme_ranges(text);
        // Measure each grapheme on its hard line.
        let mut widths = vec![0.0_f32; graphemes.len()];
        let mut k = 0usize;
        for (hs, he) in hard_lines(text) {
            while k < graphemes.len() && graphemes[k].0 < hs {
                k += 1;
            }
            if hs >= he {
                continue;
            }
            let slice = &text[hs..he];
            let shaped = window.text_system().shape_line(
                slice.to_string().into(),
                px(REPLY_FONT),
                &run(slice.len(), &font, text_color),
                None,
            );
            while k < graphemes.len() && graphemes[k].1 <= he {
                let (gs, ge) = graphemes[k];
                let x0: f32 = shaped.x_for_index(gs - hs).into();
                let x1: f32 = shaped.x_for_index(ge - hs).into();
                widths[k] = (x1 - x0).max(0.0);
                k += 1;
            }
        }
        let measured: f32 = widths.iter().sum();
        let advance = if graphemes.is_empty() {
            REPLY_FONT * 0.55
        } else {
            (measured / graphemes.len() as f32).max(1.0)
        };
        let ranges = wrap_by_width(text, &widths, max_w);
        let mut rows = Vec::with_capacity(ranges.len());
        for &(start, end) in &ranges {
            let slice = text.get(start..end).unwrap_or("");
            let shaped = (!slice.is_empty()).then(|| {
                window.text_system().shape_line(
                    slice.to_string().into(),
                    px(REPLY_FONT),
                    &run(slice.len(), &font, text_color),
                    None,
                )
            });
            let mut stops = vec![(start, 0.0_f32)];
            if let Some(line) = &shaped {
                for (_, ge) in grapheme_ranges(slice) {
                    let x: f32 = line.x_for_index(ge).into();
                    stops.push((start + ge, x));
                }
            }
            rows.push(CachedRow {
                start,
                end,
                shaped,
                stops,
            });
        }
        store_rows(text, max_w, rows.clone(), advance);
        (rows, advance)
    };

    // The row the caret sits on.
    let caret_row = rows
        .iter()
        .position(|row| snap.caret >= row.start && snap.caret <= row.end)
        .unwrap_or(rows.len().saturating_sub(1));

    /// X on a row for a byte offset, from the row's cached stops.
    fn x_at_row(row: &CachedRow, offset: usize) -> f32 {
        let mut x = 0.0_f32;
        for (stop_offset, stop_x) in &row.stops {
            if *stop_offset <= offset {
                x = *stop_x;
            } else {
                break;
            }
        }
        x
    }

    let mut quads = Vec::new();
    let mut glyphs = Vec::new();
    let mut painted = Vec::with_capacity(rows.len());
    for (row_index, row) in rows.iter().enumerate() {
        let line_top = top + row_index as f32 * REPLY_LINE;
        if let Some((a, b)) = snap.selection {
            let from = a.max(row.start);
            let to = b.min(row.end);
            // A selection running past this row also covers the break.
            let tail = if b > row.end { 5.0 } else { 0.0 };
            if from < to || (tail > 0.0 && a <= row.end && b > row.end) {
                let x0 = if from < to {
                    x_at_row(row, from)
                } else {
                    x_at_row(row, row.end)
                };
                let x1 = (if from < to {
                    x_at_row(row, to)
                } else {
                    x_at_row(row, row.end)
                }) + tail;
                quads.push(fill(
                    Bounds::from_corners(
                        point(px(left + x0), px(line_top + 1.0)),
                        point(px(left + x1.max(x0 + 1.0)), px(line_top + REPLY_LINE - 1.0)),
                    ),
                    selection_color,
                ));
            }
        }
        if !snap.dim && snap.caret_on && snap.selection.is_none() && row_index == caret_row {
            let caret_x = (left + x_at_row(row, snap.caret)).min(left + width - 2.0);
            quads.push(fill(
                Bounds::new(
                    point(px(caret_x), px(line_top + 3.0)),
                    size(px(2.0), px(REPLY_LINE - 6.0)),
                ),
                caret_color,
            ));
        }
        painted.push(PaintedLine {
            top: line_top,
            bottom: line_top + REPLY_LINE,
            stops: row
                .stops
                .iter()
                .map(|(offset, x)| (*offset, left + x))
                .collect(),
        });
        if let Some(line) = &row.shaped {
            glyphs.push((point(px(left), px(line_top)), line.clone()));
        }
    }

    let ranges = rows
        .iter()
        .map(|row| (row.start, row.end))
        .collect::<Vec<_>>();

    ReplyPaint {
        layout: ReplyLayout {
            text: snap.text.clone(),
            lines: ranges,
            painted,
            max_w,
            advance,
            origin_x: left,
            origin_y: top,
            line_h: REPLY_LINE,
        },
        quads,
        glyphs,
        clip: bounds,
    }
}

pub(crate) fn reply_motion(key: &str, command: bool) -> Option<Motion> {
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

/// The bright cyan Post button at the bottom-right of the pink box.
pub(crate) fn pink_post(
    label: &'static str,
    enabled: bool,
    handle: &str,
    cx: &mut Context<TrendsDesk>,
) -> gpui_kit::AnyElement {
    let handle = handle.trim().trim_start_matches('@');
    let handle = if handle.is_empty() { "author" } else { handle };
    let tip: SharedString = format!("Post this text as a reply to @{handle}").into();
    let mut button = div()
        .id("desk-pink-post")
        .flex_shrink_0()
        .min_w(px(112.0))
        .h(px(40.0))
        .px(px(20.0))
        .rounded(px(10.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .child(label)
        .tooltip(move |_, cx| {
            cx.new(|_| crate::trends_desk::HintView { text: tip.clone() })
                .into()
        });
    if enabled {
        button = button
            .bg(rgb(0x00f0ff))
            .text_color(rgb(0x070b14))
            .border_2()
            .border_color(rgb(0xb8fbff))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x7af6ff)))
            .active(|style| style.bg(rgb(0x00b8d4)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.post_from_pink_box(cx);
                }),
            );
    } else {
        button = button
            .bg(rgb(0x5fb7c2))
            .text_color(rgb(0x1d3a40))
            .border_2()
            .border_color(rgb(0x5fb7c2))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    }
    button.into_any_element()
}

impl TrendsDesk {
    /// Post what is in the pink box now as the reply to this card's tweet.
    pub(crate) fn post_from_pink_box(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self
            .reply_edit
            .as_ref()
            .map(|editor| editor.text.clone())
            .or_else(|| self.popout.as_ref().map(|pop| pop.draft.clone()))
        else {
            return;
        };
        let Some(pop) = self.popout.as_mut() else {
            return;
        };
        let phase = self
            .card_replies
            .get(&pop.card_id)
            .cloned()
            .unwrap_or(ReplyPhase::Editing { text: text.clone() });
        if !termy_x::trends_desk::pink_post_button(&text, &phase).enabled {
            return;
        }
        pop.draft = text;
        self.action_note = "Posting…".into();
        self.send_from_popout(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// A caret that blinks off between keystrokes looks like the keys are
    /// not landing. Typing holds it solid; the cycle resumes after a second
    /// of stillness.
    #[test]
    fn caret_holds_solid_while_typing_and_resumes_after_stillness() {
        let start = Instant::now();
        // No edit history: idle editor, blink freely.
        assert!(blink_should_toggle(None, start));
        // Typed just now: hold solid.
        assert!(!blink_should_toggle(Some(start), start));
        assert!(!blink_should_toggle(
            Some(start),
            start + Duration::from_millis(999)
        ));
        // A second of stillness: resume the cycle.
        assert!(blink_should_toggle(
            Some(start),
            start + Duration::from_secs(1)
        ));
    }
}
