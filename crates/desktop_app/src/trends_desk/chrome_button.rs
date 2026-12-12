//! Nav and action buttons for the desk chrome.

use gpui_kit::{
    App, AppContext, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use termy_x::trends_desk::Nav;

use super::super::design::*;
use super::{HintView, TrendsDesk};

pub(super) fn nav_button(
    id: &'static str,
    label: impl Into<SharedString> + 'static,
    active: bool,
    cx: &mut Context<TrendsDesk>,
    nav: Nav,
) -> gpui_kit::AnyElement {
    button(
        id,
        label,
        active,
        cx.listener(move |this, _, _, cx| this.nav(nav, cx)),
    )
}

pub(crate) fn button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    handler: impl Fn(&gpui_kit::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    let label = label.into();
    let tip = label.clone();
    div()
        .id(id.into())
        .flex_shrink_0()
        .min_h(px(36.0))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if active {
            rgb(AC_PINK)
        } else {
            rgb(BD_DEFAULT)
        })
        .bg(if active {
            rgb(BG_ACTIVE)
        } else {
            rgb(BG_BUTTON)
        })
        .text_size(px(13.0))
        .text_color(if active {
            rgb(AC_CYAN)
        } else {
            rgb(TX_PRIMARY)
        })
        .cursor_pointer()
        .hover(|style| {
            style
                .bg(rgb(BG_CARD_HOVER))
                .border_color(rgb(AC_PINK))
                .text_color(rgb(AC_GOLD))
        })
        .active(|style| {
            style
                .bg(rgb(AC_PINK))
                .border_color(rgb(AC_PINK))
                .text_color(rgb(TX_INVERSE))
        })
        .tooltip(move |_, cx| cx.new(|_| HintView { text: tip.clone() }).into())
        .child(label)
        .on_mouse_down(MouseButton::Left, handler)
        .into_any_element()
}
