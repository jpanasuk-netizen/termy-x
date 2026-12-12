//! Side rail on the Termy window.
//!
//! The app launches as Termy. This rail stays on the right in both the
//! terminal and the Termy X panel: **X** opens the X panel, **Ign** docks
//! Ignition in the same window. Neither button resizes or maximizes the
//! OS window. The dock prefers the width used on an ultrawide monitor and
//! shrinks when the window is narrower.

use gpui_kit::{
    AppContext, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Styled, div, px, rgb,
};
use termy::trends_desk::{DeskOptions, TrendsDesk};

use super::TerminalView;

pub(super) const MODE_RAIL_WIDTH: f32 = 52.0;
/// Ignition's open width (`LOCKED_OPEN_WIDTH`). Fits beside the terminal
/// and the X panel on a ~3440px ultrawide without covering either.
pub(super) const IGNITION_DOCK_PREFERRED: f32 = 687.0;
pub(super) const IGNITION_DOCK_MIN: f32 = 420.0;
const MIN_TERMINAL_WIDTH: f32 = 640.0;

/// Width of the docked Ignition pane.
///
/// `chrome_beside_dock` is every other horizontal strip (sidebars, the X
/// panel, this rail). The OS window is not changed: a narrow window gets a
/// shorter dock, and the terminal keeps whatever remains.
pub(super) fn ignition_dock_width(viewport_width: f32, chrome_beside_dock: f32) -> f32 {
    let room = viewport_width - chrome_beside_dock - MIN_TERMINAL_WIDTH;
    if room >= IGNITION_DOCK_PREFERRED {
        IGNITION_DOCK_PREFERRED
    } else {
        room.max(IGNITION_DOCK_MIN).min(IGNITION_DOCK_PREFERRED)
    }
}

impl TerminalView {
    pub(super) fn toggle_trends_desk(&mut self, cx: &mut Context<Self>) {
        self.ensure_trends_desk(cx);
        self.trends_desk_open = !self.trends_desk_open;
        self.apply_ignition_dock_width(self.known_viewport_width(), cx);
        cx.notify();
    }

    /// Open the docked Ignition pane. A second call leaves it open.
    pub(super) fn open_trends_desk(&mut self, cx: &mut Context<Self>) {
        self.ensure_trends_desk(cx);
        self.trends_desk_open = true;
        self.apply_ignition_dock_width(self.known_viewport_width(), cx);
        cx.notify();
    }

    /// Horizontal space the rail and the optional Ignition pane take from
    /// the terminal grid. The rail is always reserved so the grid does not
    /// paint under the buttons.
    pub(super) fn mode_rail_reserved_width(&self) -> f32 {
        let dock = if self.trends_desk_open && self.trends_desk.is_some() {
            self.trends_desk_width
        } else {
            0.0
        };
        MODE_RAIL_WIDTH + dock
    }

    pub(super) fn sync_ignition_dock_width(&mut self, viewport_width: f32, cx: &mut Context<Self>) {
        self.apply_ignition_dock_width(viewport_width, cx);
    }

    fn known_viewport_width(&self) -> f32 {
        self.last_viewport_size_px
            .map(|(width, _)| width as f32)
            .unwrap_or(3440.0)
    }

    fn apply_ignition_dock_width(&mut self, viewport_width: f32, cx: &mut Context<Self>) {
        let chrome = self.effective_sidebar_width()
            + self.workspace_sidebar_width()
            + self.x_panel_reserved_width()
            + MODE_RAIL_WIDTH;
        let width = ignition_dock_width(viewport_width, chrome);
        self.trends_desk_width = width;
        if let Some(desk) = &self.trends_desk {
            desk.update(cx, |desk, _| {
                desk.hosted = true;
                desk.host_width = width;
            });
        }
    }

    fn ensure_trends_desk(&mut self, cx: &mut Context<Self>) {
        if self.trends_desk.is_some() {
            return;
        }
        let desk = cx.new(|cx| TrendsDesk::new(DeskOptions::default(), cx));
        let width = self.trends_desk_width;
        desk.update(cx, |desk, _| {
            desk.hosted = true;
            desk.host_width = width;
        });
        self.trends_desk = Some(desk);
    }

    /// Forward Copy/Paste/SelectAll into the docked desk when one of its
    /// inputs has focus, so those keys never leak into the terminal.
    pub(super) fn trends_desk_handle_edit_action(
        &mut self,
        action: super::CommandAction,
        window: &gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.trends_desk_open {
            return false;
        }
        let Some(desk) = self.trends_desk.clone() else {
            return false;
        };
        let (focused, owns) = {
            let desk = desk.read(cx);
            (desk.is_focused(window), desk.owns_edit_keys())
        };
        if !focused || !owns {
            return false;
        }
        match action {
            super::CommandAction::Paste => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    desk.update(cx, |desk, cx| {
                        desk.paste_active_text(&text);
                        cx.notify();
                    });
                }
                true
            }
            super::CommandAction::Copy => {
                if let Some(text) = desk.read(cx).active_copy_text() {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
                }
                true
            }
            super::CommandAction::SelectAll => {
                desk.update(cx, |desk, cx| {
                    desk.select_all_active();
                    cx.notify();
                });
                true
            }
            _ => false,
        }
    }

    pub(super) fn trends_desk_pane(&self, _cx: &mut Context<Self>) -> Option<gpui_kit::AnyElement> {
        if !self.trends_desk_open {
            return None;
        }
        let desk = self.trends_desk.clone()?;
        let width = self.trends_desk_width;
        Some(
            div()
                .id("trends-desk-pane")
                .flex_none()
                .h_full()
                .w(px(width))
                .overflow_hidden()
                .bg(rgb(0x070b14))
                .child(desk)
                .into_any_element(),
        )
    }

    /// Always-visible X and Ignition buttons.
    pub(super) fn mode_rail(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let x_open = self.x_panel_open;
        let ignition_open = self.trends_desk_open;
        div()
            .id("termy-mode-rail")
            .flex_none()
            .h_full()
            .w(px(MODE_RAIL_WIDTH))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .pt(px(10.0))
            .bg(rgb(0x0d1117))
            .border_l_1()
            .border_color(rgb(0x1a2535))
            .child(self.mode_button(
                "termy-mode-x",
                "X",
                "Termy X",
                x_open,
                0x7af6ff,
                cx.listener(|this, _: &gpui_kit::MouseDownEvent, _window, cx| {
                    this.toggle_x_panel(cx);
                    this.apply_ignition_dock_width(this.known_viewport_width(), cx);
                    cx.stop_propagation();
                }),
            ))
            .child(self.mode_button(
                "termy-mode-ignition",
                "Ign",
                "Ignition",
                ignition_open,
                0xff4fa3,
                cx.listener(|this, _: &gpui_kit::MouseDownEvent, _window, cx| {
                    this.toggle_trends_desk(cx);
                    cx.stop_propagation();
                }),
            ))
            .into_any_element()
    }

    fn mode_button(
        &self,
        id: &'static str,
        label: &'static str,
        _name: &'static str,
        active: bool,
        accent: u32,
        on_down: impl Fn(&gpui_kit::MouseDownEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
    ) -> gpui_kit::AnyElement {
        div()
            .id(id)
            .w(px(40.0))
            .h(px(40.0))
            .rounded(px(12.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(if active { rgb(0x2a1030) } else { rgb(0x10243a) })
            .text_color(if active { rgb(accent) } else { rgb(0xc5d4e8) })
            .border_1()
            .border_color(if active { rgb(accent) } else { rgb(0x314158) })
            .text_size(px(12.0))
            .font_weight(FontWeight::BOLD)
            .hover(|style| {
                style
                    .bg(rgb(0x2a1030))
                    .text_color(rgb(accent))
                    .border_color(rgb(accent))
            })
            .child(label)
            .on_mouse_down(MouseButton::Left, on_down)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{IGNITION_DOCK_MIN, IGNITION_DOCK_PREFERRED, MODE_RAIL_WIDTH, ignition_dock_width};

    #[test]
    fn ultrawide_keeps_the_preferred_ignition_dock() {
        let chrome = 480.0 + MODE_RAIL_WIDTH;
        assert_eq!(ignition_dock_width(3440.0, chrome), IGNITION_DOCK_PREFERRED);
        let terminal = 3440.0 - chrome - IGNITION_DOCK_PREFERRED;
        assert!(terminal > 1800.0, "terminal {terminal}");
    }

    #[test]
    fn a_narrow_window_shrinks_the_dock_and_not_the_window() {
        let chrome = 480.0 + MODE_RAIL_WIDTH;
        let dock = ignition_dock_width(1280.0, chrome);
        assert_eq!(dock, IGNITION_DOCK_MIN);
        let terminal = 1280.0 - chrome - dock;
        assert!(terminal > 0.0);
        assert!(terminal < 640.0);
    }

    #[test]
    fn a_laptop_width_with_x_closed_still_docks_ignition() {
        let dock = ignition_dock_width(1440.0, MODE_RAIL_WIDTH);
        assert_eq!(dock, IGNITION_DOCK_PREFERRED);
    }
}
