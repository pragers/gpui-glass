//! A toolbar and a dock with three panels.
//!
//! ```text
//! cargo run --example gallery -- [light|dark] [clear|regular|solid] [backdrop]
//! ```
//! `backdrop` paints a gradient in place of the desktop, for screenshots.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use gpui_glass::{
    BODY, CAPTION, Glass, GlassColors, GlassStyled, Material, card, dock_area, frame, half_gap,
    scroll, segment, segmented, segments,
};
use gpui_kit::{
    App, AppContext, Bounds, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, Styled, TaskExt, Window, WindowBounds,
    WindowOptions,
    component::{
        Theme, ThemeMode,
        dock::{
            BasePanel, BasePanelView, DockArea, DockLayout, Panel, PanelEvent, PanelState,
            panel_handle,
        },
    },
    div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder,
    px, rgb, size,
};

/// A panel with a list, which can be shown in two sizes.
struct Notes {
    title: &'static str,
    large: bool,
    focus: FocusHandle,
}

impl BasePanel for Notes {
    fn panel_name(&self) -> &'static str {
        "notes"
    }

    fn dump(&self, _: &App) -> PanelState {
        PanelState::new("notes")
    }
}

impl Panel for Notes {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.title
    }
}

impl EventEmitter<PanelEvent> for Notes {}

impl Focusable for Notes {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes: [gpui_glass::Segment<Self>; 2] = [
            ("Small", !self.large, |v| v.large = false),
            ("Large", self.large, |v| v.large = true),
        ];
        let text = if self.large { px(18.) } else { BODY };
        let line = |i: usize| div().px_3().py_1().text_size(text).child(format!("Line {i}"));
        let lines = div().pb_2().children((1..=40).map(line));
        let quiet = div().px_2().text_size(CAPTION).child("Only on hover").into_any_element();
        let body = scroll("lines", lines);
        div().size_full().track_focus(&self.focus).child(frame(
            "notes",
            vec![segmented("size", sizes, cx)],
            quiet,
            body,
        ))
    }
}

struct Gallery {
    dock: Entity<DockArea>,
    material: Material,
    backdrop: bool,
}

impl Gallery {
    fn new(
        material: Material,
        backdrop: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dock = dock_area("main", window, cx);
        let mut tabs = |titles: &[&'static str]| {
            titles.iter().fold(DockLayout::tabs(), |tabs, title| {
                let panel: Arc<dyn BasePanelView> = panel_handle(cx.new(|cx| Notes {
                    title,
                    large: false,
                    focus: cx.focus_handle(),
                }));
                tabs.panel_view(panel, cx)
            })
        };
        let layout = DockLayout::h_split()
            .child(tabs(&["Alone"]), Some(px(400.)))
            .child(tabs(&["First tab", "Second tab"]), Some(px(400.)));
        dock.update(cx, |dock, cx| dock.set_center(layout, window, cx));
        // The system's transparency setting may have changed in the meantime.
        cx.observe_window_activation(window, |this, window, cx| this.apply(window, cx)).detach();
        let this = Self { dock, material, backdrop };
        this.apply(window, cx);
        this
    }

    fn apply(&self, window: &mut Window, cx: &mut App) {
        if self.backdrop {
            gpui_glass::set_material(self.material, cx);
        } else {
            gpui_glass::apply(self.material, window, cx);
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let glass = Glass::of(cx);
        let half = half_gap(&glass);
        let materials = Material::ALL.map(|material| {
            let choose = cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.material = material;
                this.apply(window, cx);
            });
            segment(material.label(), material.label(), material == self.material, choose, cx)
        });
        let toolbar = card(cx)
            .flex()
            .items_center()
            .justify_between()
            .h(px(52.))
            .px(glass.padding)
            .child("gpui-glass")
            .child(segments(cx).children(materials));
        let message = div()
            .glass_overlay(cx)
            .px(glass.padding)
            .py_2()
            .text_size(BODY)
            .child("An overlay covers other content, so it is almost opaque.");
        div()
            .size_full()
            .relative()
            .text_color(glass.ink)
            .when(self.backdrop, |this| {
                this.child(backdrop()).child(div().absolute().inset_0().bg(glass.window))
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .child(div().p(glass.gap).pb(half).child(toolbar))
                    .child(div().px(glass.gap).py(half).child(message))
                    .child(div().flex_1().min_h_0().px(half).pb(half).child(self.dock.clone())),
            )
    }
}

fn backdrop() -> impl IntoElement {
    let (from, to) = (linear_color_stop(rgb(0x2563eb), 0.), linear_color_stop(rgb(0xf97316), 1.));
    div().absolute().inset_0().bg(linear_gradient(120., from, to))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);
    let mode = if has("dark") { ThemeMode::Dark } else { ThemeMode::Light };
    let material = match () {
        _ if has("clear") => Material::Clear,
        _ if has("solid") => Material::Solid,
        _ => Material::Regular,
    };
    let backdrop = has("backdrop");
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        gpui_glass::init(GlassColors::LIGHT, GlassColors::DARK, cx);
        Theme::change(mode, None, cx);
        let bounds = Bounds::centered(None, size(px(820.), px(480.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        let window = gpui_kit::open_window(options, cx, move |window, cx| {
            window.set_window_title("gpui-glass gallery");
            cx.new(|cx| Gallery::new(material, backdrop, window, cx))
        });
        window.detach_and_log_err(cx);
    });
}
