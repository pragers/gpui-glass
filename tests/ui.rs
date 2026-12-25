//! The surfaces, controls and dock in a headless window.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use gpui_glass::{
    BODY, Glass, GlassColors, GlassStyled, Material, card, dock_area, frame, scroll, segment,
    segmented, segments, set_material,
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, Styled, TestAppContext, TestSupportExt,
    Window,
    base::Root,
    component::{
        Theme, ThemeMode,
        dock::{
            BasePanel, BasePanelView, DockArea, DockLayout, Panel, PanelEvent, PanelState,
            panel_handle,
        },
    },
    div, px, size,
    test::TestWindowExt,
};

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        gpui_glass::init(GlassColors::LIGHT, GlassColors::DARK, cx);
        cx.set_reduce_motion(true);
    });
}

fn open<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> (AnyWindowHandle, Entity<V>) {
    let mut view = None;
    let window = cx.open_window(size(px(900.), px(600.)), |window, cx| {
        let built = build(window, cx);
        view = Some(built.clone());
        Root::new(built, window, cx)
    });
    (window.into(), view.unwrap())
}

/// Draws a frame, then runs `f` on it.
fn update<R>(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    let out = cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        f(window, cx)
    });
    cx.run_until_parked();
    out.unwrap()
}

/// One of everything that is not part of the dock.
#[derive(Default)]
struct Controls {
    second: bool,
    third: bool,
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let choose = |second| cx.listener(move |this: &mut Self, _, _, _| this.second = second);
        let track = segments(cx)
            .child(segment("first", "First", !self.second, choose(false), cx))
            .child(segment("second", "Second", self.second, choose(true), cx));
        let options: [gpui_glass::Segment<Self>; 2] =
            [("A", !self.third, |v| v.third = false), ("B", self.third, |v| v.third = true)];
        let lines = div().text_size(BODY).children((0..100).map(|i| div().child(i.to_string())));
        let content = frame(
            "content",
            vec![segmented("letters", options, cx)],
            div().size(px(20.)).into_any_element(),
            scroll("lines", lines),
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(card(cx).h(px(50.)).child(track))
            .child(div().glass_overlay(cx).child("A message"))
            .child(div().flex_1().min_h_0().glass_panel(cx).child(content))
    }
}

#[gpui_kit::test]
fn controls_draw_and_choose_in_every_look(cx: &mut TestAppContext) {
    init(cx);
    let (window, view) = open(cx, |_, cx| cx.new(|_| Controls::default()));
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for material in Material::ALL {
            cx.update(|cx| {
                Theme::change(mode, None, cx);
                set_material(material, cx);
            });
            update(cx, window, |w, cx| w.click("second", cx));
            assert!(view.read_with(cx, |v, _| v.second));
            update(cx, window, |w, cx| w.click("first", cx));
            assert!(!view.read_with(cx, |v, _| v.second));
            update(cx, window, |w, cx| w.click(("letters", 1_usize), cx));
            assert!(view.read_with(cx, |v, _| v.third));
            update(cx, window, |w, cx| w.click(("letters", 0_usize), cx));
            assert!(!view.read_with(cx, |v, _| v.third));
        }
    }
}

#[gpui_kit::test]
fn the_material_and_the_mode_change_the_theme(cx: &mut TestAppContext) {
    init(cx);
    let tint = |cx: &mut TestAppContext, mode, material| {
        cx.update(|cx| {
            Theme::change(mode, None, cx);
            set_material(material, cx);
            let glass = Glass::of(cx);
            assert_eq!(Theme::global(cx).tokens.background, glass.window.into());
            // Other components need this one to stay opaque.
            assert_eq!(Theme::global(cx).colors.background.a, 1.0);
            glass.window
        })
    };
    let light = tint(cx, ThemeMode::Light, Material::Regular);
    let dark = tint(cx, ThemeMode::Dark, Material::Regular);
    assert!(light.a < 1.0 && dark.a < 1.0 && light.l > dark.l);
    assert_eq!(tint(cx, ThemeMode::Dark, Material::Solid).a, 1.0);
}

struct Tile(FocusHandle);

impl BasePanel for Tile {
    fn panel_name(&self) -> &'static str {
        "tile"
    }

    fn dump(&self, _: &App) -> PanelState {
        PanelState::new("tile")
    }
}

impl Panel for Tile {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "A tile"
    }
}

impl EventEmitter<PanelEvent> for Tile {}

impl Focusable for Tile {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.0.clone()
    }
}

impl Render for Tile {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().id("body").test_support().track_focus(&self.0).size_full()
    }
}

/// One panel on the left, and a group of two on the right.
fn dock(window: &mut Window, cx: &mut App) -> Entity<DockArea> {
    let area = dock_area("main", window, cx);
    let mut tabs = |count| {
        (0..count).fold(DockLayout::tabs(), |tabs, _| {
            let panel: Arc<dyn BasePanelView> = panel_handle(cx.new(|cx| Tile(cx.focus_handle())));
            tabs.panel_view(panel, cx)
        })
    };
    let layout = DockLayout::h_split().child(tabs(1), None).child(tabs(2), None);
    area.update(cx, |area, cx| area.set_center(layout, window, cx));
    area
}

#[gpui_kit::test]
fn dock_panels_are_apart_and_can_be_switched_and_closed(cx: &mut TestAppContext) {
    init(cx);
    let (window, _) = open(cx, dock);
    update(cx, window, |_, _| ());
    let (bodies, glass) = update(cx, window, |w, cx| {
        let mut bodies: Vec<_> = w.find_all("body").iter().map(|b| b.bounds()).collect();
        bodies.sort_by(|a, b| a.left().as_f32().total_cmp(&b.left().as_f32()));
        (bodies, Glass::of(cx))
    });
    assert_eq!(bodies.len(), 2, "each group shows one panel");
    let between = bodies[1].left() - bodies[0].right();
    // The gap, and the insets on both sides of it.
    assert!(between >= glass.gap + glass.inset * 2., "{between:?}");

    // Only the group on the right has a second tab.
    let selected = |w: &Window| w.find(("tab", 1_usize)).selected();
    assert_eq!(update(cx, window, |w, _| selected(w)), Some(false));
    update(cx, window, |w, cx| w.click(("tab", 1_usize), cx));
    assert_eq!(update(cx, window, |w, _| selected(w)), Some(true));

    // Close the only panel on the left.
    update(cx, window, |w, cx| {
        let buttons = w.find_all("close-panel");
        let centers = buttons.iter().map(|b| b.bounds().center());
        let close = centers.min_by(|a, b| a.x.as_f32().total_cmp(&b.x.as_f32())).unwrap();
        w.drag(close, close, cx);
    });
    assert_eq!(update(cx, window, |w, _| w.find_all("body").len()), 1);
}
