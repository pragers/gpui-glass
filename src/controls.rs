//! Surfaces, and quiet controls that go on them.

use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, Context, Div, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Selectable, Sizable, StyledExt,
        button::{Button, ButtonVariants},
    },
    div, point,
    prelude::FluentBuilder,
    px,
};

use crate::tokens::{CAPSULE, CAPTION, Glass};

/// Paints any element as one of the surfaces of [`Glass`].
pub trait GlassStyled: Styled {
    /// A panel. Put [`glass_inner`](Self::glass_inner) on it, or only text in primary ink.
    fn glass_panel(self, cx: &App) -> Self {
        let glass = Glass::of(cx);
        self.bg(glass.panel)
            .border_1()
            .border_color(glass.edge)
            .rounded(glass.radius)
            .shadow(shadow())
    }

    /// The content of a panel.
    fn glass_inner(self, cx: &App) -> Self {
        let glass = Glass::of(cx);
        self.bg(glass.inner).rounded(glass.inner_radius())
    }

    /// A toolbar or a sidebar, for any text.
    fn glass_card(self, cx: &App) -> Self {
        self.glass_panel(cx).bg(Glass::of(cx).card)
    }

    /// Messages, dialogs and whatever else covers other content.
    fn glass_overlay(self, cx: &App) -> Self {
        let glass = Glass::of(cx);
        self.bg(glass.overlay).border_1().border_color(glass.edge).rounded(glass.radius)
    }
}

impl<T: Styled> GlassStyled for T {}

/// The surface of a toolbar or a sidebar.
pub fn card(cx: &App) -> Div {
    div().glass_card(cx)
}

/// The one soft shadow, for a panel.
pub fn shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: gpui_kit::black().opacity(0.1),
        offset: point(px(0.), px(4.)),
        blur_radius: px(16.),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// The track of a segmented control. Its children are made by [`segment`].
pub fn segments(cx: &App) -> Div {
    div().flex().flex_none().items_center().p(px(2.)).rounded_full().bg(Glass::of(cx).control)
}

/// One choice of a segmented control.
pub fn segment(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    choose: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let glass = Glass::of(cx);
    let label = label.into();
    div()
        .id(id.into())
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .aria_selected(selected)
        .tab_index(0)
        .px(px(10.))
        .py(px(2.))
        .rounded_full()
        .text_size(CAPTION)
        .cursor_pointer()
        .map(|this| {
            if selected {
                this.bg(glass.selected).font_medium()
            } else {
                this.hover(move |style| style.bg(glass.hover))
            }
        })
        .focus_visible(move |style| style.text_color(glass.accent))
        .on_click(choose)
        .child(label)
        .test_support()
}

/// A label, whether it is chosen, and what choosing it does.
pub type Segment<V> = (&'static str, bool, fn(&mut V));

/// Buttons of which exactly one is chosen, for a few short options.
pub fn segmented<V: 'static>(
    id: &'static str,
    options: impl IntoIterator<Item = Segment<V>>,
    cx: &Context<V>,
) -> AnyElement {
    let g = Glass::of(cx);
    let segment = |(i, (label, chosen, apply)): (usize, Segment<V>)| {
        Button::new((id, i))
            .ghost()
            .xsmall()
            .rounded(CAPSULE)
            .px_2()
            .label(label)
            .selected(chosen)
            .when(chosen, |b| b.bg(g.selected).text_color(g.ink))
            .on_click(cx.listener(move |view, _, _, cx| {
                apply(view);
                cx.notify();
            }))
    };
    let segments = options.into_iter().enumerate().map(segment);
    div().flex().rounded_full().bg(g.control).p(px(2.)).children(segments).into_any_element()
}
