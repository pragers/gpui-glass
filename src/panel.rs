//! The content of a panel: a row of controls above it, and scrolling.

use std::time::Duration;

use gpui_kit::{
    AnyElement, App, Corners, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, StatefulInteractiveElement, Styled, Window,
    base::motion::{Transition, transition},
    canvas,
    component::scroll::ScrollableElement,
    div, fill, linear_color_stop, linear_gradient,
    prelude::FluentBuilder,
    px,
};

use crate::{
    controls::GlassStyled,
    tokens::{BODY, Glass},
};

/// How long hover, focus and reveal changes take. Reduced motion skips them.
pub const MOTION: Duration = Duration::from_millis(180);

/// A change that settles like a spring that does not overshoot.
pub fn spring() -> Transition {
    Transition::new(MOTION).ease(|t| 1.0 - (1.0 + 7.0 * t) * (-7.0 * t).exp() * (1.0 - t))
}

type OnHover = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// A panel's content with its controls in a row above it, on [`Glass::inner`]. Made by [`frame`].
#[derive(IntoElement)]
pub struct Frame {
    id: &'static str,
    controls: Vec<AnyElement>,
    quiet: AnyElement,
    body: AnyElement,
    on_hover: Option<OnHover>,
    bare: bool,
}

/// Puts `controls` in a row above `body`. The `quiet` controls show only while the panel is hovered or one of them has the focus.
pub fn frame(
    id: &'static str,
    controls: Vec<AnyElement>,
    quiet: AnyElement,
    body: impl IntoElement,
) -> Frame {
    Frame { id, controls, quiet, body: body.into_any_element(), on_hover: None, bare: false }
}

impl Frame {
    /// For content that paints [`Glass::inner`] itself, such as cards.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Called with `true` when the pointer enters the panel, and `false` when it leaves.
    pub fn on_hover(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Frame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = Glass::of(cx).ink;
        let hovered = window.use_keyed_state("hovered", cx, |_, _| false);
        let focus = window.use_keyed_state("quiet-focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let shown = *hovered.read(cx) || focus.contains_focused(window, cx);
        let target = if shown { 1.0_f32 } else { 0.0 };
        let opacity = transition("reveal", target, spring(), window, cx);
        let quiet = div().flex_none().opacity(opacity).track_focus(&focus);
        let controls = div()
            .flex_none()
            .min_h(px(32.))
            .flex()
            .items_start()
            .gap_1()
            .px_1()
            .pt_1()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(24.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .children(self.controls.into_iter().map(|c| div().max_w_full().child(c))),
            )
            .child(quiet.child(self.quiet));
        let on_hover = self.on_hover;
        div()
            .id(self.id)
            .size_full()
            .when(!self.bare, |d| d.glass_inner(cx))
            .flex()
            .flex_col()
            .overflow_hidden()
            .text_color(ink)
            .text_size(BODY)
            .on_hover(move |inside, window, cx| {
                hovered.update(cx, |h, cx| {
                    *h = *inside;
                    cx.notify();
                });
                if let Some(f) = &on_hover {
                    f(inside, window, cx);
                }
            })
            .child(controls)
            .child(div().flex_1().min_h_0().w_full().child(self.body))
    }
}

/// Content that scrolls, with a scrollbar on hover. Made by [`scroll`].
#[derive(IntoElement)]
pub struct Scroll {
    id: &'static str,
    content: AnyElement,
    fades: bool,
}

/// Makes the content of a panel scroll. Its last lines fade out while more follows.
pub fn scroll(id: &'static str, content: impl IntoElement) -> Scroll {
    Scroll { id, content: content.into_any_element(), fades: true }
}

impl Scroll {
    /// For content straight on the window, where a fade would be a visible band on the glass.
    pub fn without_fade(mut self) -> Self {
        self.fades = false;
        self
    }
}

impl RenderOnce for Scroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let g = Glass::of(cx);
        let handle = window.use_keyed_state(self.id, cx, |_, _| ScrollHandle::new());
        let handle = handle.read(cx).clone();
        let shown = handle.clone();
        let paint = move |bounds, (), window: &mut Window, _: &mut App| {
            // The space below the last line is no content.
            let hidden = shown.max_offset().y + shown.offset().y - g.gap;
            let share = (hidden / px(24.)).clamp(0.0, 1.0);
            if share > 0.0 {
                let (from, to) = (g.surface.opacity(share), g.surface.opacity(0.0));
                let (from, to) = (linear_color_stop(from, 0.), linear_color_stop(to, 1.));
                let radius = g.inner_radius();
                let corners =
                    Corners { bottom_left: radius, bottom_right: radius, ..Corners::default() };
                let gradient = linear_gradient(0., from, to);
                window.paint_quad(fill(bounds, gradient).corner_radii(corners));
            }
        };
        let fade = canvas(|_, _, _| (), paint).absolute().left_0().right_0().bottom_0().h(px(28.));
        let content = div()
            .id(self.id)
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .child(self.content);
        div()
            .relative()
            .size_full()
            .child(content)
            .when(self.fades, |this| this.child(fade))
            .vertical_scrollbar(&handle)
    }
}
