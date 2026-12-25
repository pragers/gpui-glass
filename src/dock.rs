//! The look of the dock: separate glass surfaces with a gap between them, and quiet controls.
//! GPUI Kit still does the dragging, splitting and resizing.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    Anchor, AnyElement, AnyView, App, AppContext, Axis, Div, Entity, Hsla, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    base::{ResizeHandleContext, ResizeHandleState},
    component::{
        IconName, Sizable, StyledExt,
        button::{Button, ButtonVariants},
        dock::{
            AnyDrag, BasePanelView, ClosePanel, DockArea, DockAreaRenderer, DockContext,
            DockPlacement, DockSkin, DragPanel, DropIndicator, PanelHandle, PanelState,
            TabGroupContext, TabGroupRenderer, ToggleZoom,
        },
        menu::{DropdownMenu, PopupMenuItem},
    },
    div,
    prelude::FluentBuilder,
    px, size,
};

use crate::{
    controls::GlassStyled,
    tokens::{BODY, CAPTION, Glass},
};

/// Names the hover group of a panel, so that its buttons appear with the pointer.
const TILE: &str = "tile";

/// Creates a dock with this look.
pub fn dock_area(
    id: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DockArea> {
    cx.new(|cx| {
        let skin = Skin { kit: DockSkin::new(cx) };
        DockArea::new(id, None, window, cx).with_renderer(Rc::new(skin))
    })
}

/// Half the space between panels. Each panel keeps it on every side.
pub fn half_gap(glass: &Glass) -> Pixels {
    glass.gap / 2.
}

struct Skin {
    kit: Rc<DockSkin>,
}

impl DockAreaRenderer for Skin {
    /// The line between two panels, which only shows while the pointer is on it.
    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let color = match handle.state() {
            ResizeHandleState::Idle => gpui_kit::transparent_black(),
            ResizeHandleState::Hovered => Glass::of(cx).edge,
            _ => Glass::of(cx).accent,
        };
        let line = div().flex_none().bg(color);
        Some(match handle.axis() {
            Axis::Horizontal => line.h_full().w(px(1.)).into_any_element(),
            Axis::Vertical => line.w_full().h(px(1.)).into_any_element(),
        })
    }

    fn closed_dock_extent(&self, placement: DockPlacement) -> Pixels {
        self.kit.closed_dock_extent(placement)
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.kit.render_dock(dock, content, window, cx)
    }

    fn build_placeholder(
        &self,
        state: &PanelState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<dyn BasePanelView>> {
        self.kit.build_placeholder(state, window, cx)
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(Tile::default())
    }
}

/// One group of panels.
#[derive(Default)]
struct Tile {
    scroll: ScrollHandle,
}

fn title(panel: &Arc<dyn BasePanelView>, window: &mut Window, cx: &mut App) -> AnyElement {
    match PanelHandle::of(panel) {
        Some(handle) => handle.title(window, cx),
        None => SharedString::from(panel.panel_name(cx)).into_any_element(),
    }
}

/// Lets panels be dropped here: before the panel at `ix`, or after the last one.
fn drop_target(
    element: Stateful<Div>,
    group: &Rc<TabGroupContext>,
    ix: Option<usize>,
    accent: Hsla,
) -> Stateful<Div> {
    if !group.is_droppable() {
        return element;
    }
    let (panels, items) = (group.clone(), group.clone());
    let last = group.panels().len().saturating_sub(1);
    element
        .drag_over::<DragPanel>(move |style, _, _, _| style.border_color(accent))
        .on_drop(move |drag: &DragPanel, window, cx| {
            let own = drag.source() == panels.node();
            panels.drop_panel(drag.clone(), ix.or(own.then_some(last)), true, window, cx);
        })
        .drag_over::<AnyDrag>(move |style, _, _, _| style.border_color(accent))
        .on_drop(move |item: &AnyDrag, window, cx| items.drop_item(item.clone(), None, window, cx))
}

impl Tile {
    /// Enlarge, close and the rest. They stay in place while hidden, so nothing moves on hover.
    fn controls(
        &self,
        group: &Rc<TabGroupContext>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let zoomed = group.is_zoomed();
        let zoomable = group.active_panel().is_some_and(|panel| panel.zoomable(cx));
        let focused = group
            .active_panel()
            .is_some_and(|panel| panel.focus_handle(cx).contains_focused(window, cx));
        let by_keyboard = focused && window.last_input_was_keyboard();
        let closing = group.active_panel().filter(|_| group.is_closable()).map(|p| p.panel_id(cx));
        let menu = group.clone();
        div()
            .flex()
            .flex_none()
            .gap_0p5()
            .occlude()
            .when(!zoomed && !by_keyboard, |this| {
                this.opacity(0.).group_hover(TILE, |style| style.opacity(1.))
            })
            .child(
                Button::new("panel-menu")
                    .xsmall()
                    .ghost()
                    .icon(IconName::Ellipsis)
                    .tooltip("Panel menu")
                    .dropdown_menu(move |list, _, _| {
                        let zoom = menu.clone();
                        let label = if zoomed { "Back to the layout" } else { "Fill the window" };
                        let list = list.item(
                            PopupMenuItem::new(label)
                                .disabled(!zoomable && !zoomed)
                                .on_click(move |_, window, cx| zoom.toggle_zoom(window, cx)),
                        );
                        let close = menu.clone();
                        list.item(PopupMenuItem::new("Close").disabled(closing.is_none()).on_click(
                            move |_, window, cx| {
                                if let Some(panel) = closing {
                                    close.close(panel, window, cx);
                                }
                            },
                        ))
                    })
                    .anchor(Anchor::TopRight),
            )
            .when_some(closing, |this, panel| {
                let group = group.clone();
                this.child(
                    Button::new("close-panel")
                        .xsmall()
                        .ghost()
                        .icon(IconName::Close)
                        .tooltip("Close this panel")
                        .on_click(move |_, window, cx| group.close(panel, window, cx)),
                )
            })
    }

    /// A tab, or the title when the group has one panel.
    fn tab(
        &self,
        group: &Rc<TabGroupContext>,
        ix: usize,
        alone: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let glass = Glass::of(cx);
        let Some(panel) = group.panels().get(ix) else { return div().into_any_element() };
        let selected = ix == group.active_ix();
        let text = title(panel, window, cx);
        let drag = group.is_draggable().then(|| group.drag_panel(ix, cx)).flatten();
        let dragged = panel.clone();
        let tab = div()
            .id(("tab", ix))
            .flex_none()
            .py(px(2.))
            .text_size(if alone { BODY } else { CAPTION })
            .when(alone, |this| this.font_medium())
            .when(!alone, |this| {
                this.px(px(8.))
                    .rounded_full()
                    .when(selected, |this| this.bg(glass.selected).font_medium())
            })
            .whitespace_nowrap()
            // The drop mark, which is there all the time so that the text does not move.
            .border_l_2()
            .border_color(gpui_kit::transparent_black())
            .text_color(glass.ink)
            .child(text)
            .when(!alone, |this| {
                let group = group.clone();
                this.role(Role::Tab)
                    .aria_selected(selected)
                    .tab_index(0)
                    .cursor_pointer()
                    .when(!selected, |this| this.hover(move |style| style.bg(glass.hover)))
                    .focus_visible(move |style| style.text_color(glass.accent))
                    .on_click(move |_, window, cx| group.select_tab(ix, window, cx))
            })
            .when_some(drag, |this, drag| {
                this.on_drag(drag, move |drag, offset, _, cx| {
                    cx.stop_propagation();
                    drag.set_drag_offset(offset);
                    drag.set_preview_size(size(px(120.), px(28.)));
                    let panel = dragged.clone();
                    cx.new(|_| Preview { panel })
                })
            });
        drop_target(tab, group, Some(ix), glass.accent).test_support().into_any_element()
    }
}

/// What follows the pointer while a panel is dragged.
struct Preview {
    panel: Arc<dyn BasePanelView>,
}

impl gpui_kit::Render for Preview {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        let glass = Glass::of(cx);
        div()
            .px_3()
            .py_1()
            .text_xs()
            .whitespace_nowrap()
            .glass_overlay(cx)
            .border_color(glass.accent)
            .child(title(&self.panel, window, cx))
    }
}

impl TabGroupRenderer for Tile {
    fn frame(&self, group: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let glass = Glass::of(cx);
        let gap = half_gap(&glass);
        let (zoom, close) = (group.clone(), group.clone());
        div()
            .id("tile")
            .group(TILE)
            .relative()
            .p(gap)
            .on_action(move |_: &ToggleZoom, window, cx| zoom.toggle_zoom(window, cx))
            .on_action(move |_: &ClosePanel, window, cx| {
                let panel = close.active_panel().filter(|_| close.is_closable());
                if let Some(panel) = panel.map(|p| p.panel_id(cx)) {
                    close.close(panel, window, cx);
                }
            })
            // Drawn by a child, because the frame itself also covers the gap.
            .child(div().absolute().inset(gap).glass_panel(cx))
    }

    fn content_frame(&self, _: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        // The panel's own surface follows the round corners of this one.
        let inset = Glass::of(cx).inset;
        div().id("tile-content").relative().mx(inset).mb(inset)
    }

    fn render_tab_bar(
        &self,
        group: &TabGroupContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let glass = Glass::of(cx);
        let group = Rc::new(group.clone());
        let visible: Vec<usize> =
            (0..group.panels().len()).filter(|ix| group.panels()[*ix].visible(cx)).collect();
        let alone = visible.len() == 1;
        let tabs: Vec<_> =
            visible.into_iter().map(|ix| self.tab(&group, ix, alone, window, cx)).collect();
        let rest = div().id("tab-rest").flex_1().min_w_8().self_stretch().border_l_2();
        let rest = rest.border_color(gpui_kit::transparent_black());
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .pl(glass.padding - px(2.))
            .pr_2()
            .py(px(6.))
            .child(
                div()
                    .id("tabs")
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .when(!alone, |this| this.ml(px(-8.)))
                    .gap_1()
                    .overflow_x_scroll()
                    .track_scroll(&self.scroll)
                    .when(!alone, |this| this.role(Role::TabList))
                    .children(tabs)
                    .child(drop_target(rest, &group, None, glass.accent)),
            )
            .child(self.controls(&group, window, cx))
            .into_any_element()
    }

    fn render_active_panel(
        &self,
        panel: AnyView,
        _: &TabGroupContext,
        _: &mut Window,
        _: &mut App,
    ) -> AnyElement {
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(div().absolute().size_full().child(panel))
            .into_any_element()
    }

    /// Where a dragged panel would land.
    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let glass = Glass::of(cx);
        let to = indicator.to();
        Some(
            div()
                .absolute()
                .left(to.origin().x)
                .top(to.origin().y)
                .w(to.size().width)
                .h(to.size().height)
                .bg(glass.accent.opacity(0.18))
                .border_1()
                .border_color(glass.accent)
                .rounded(glass.radius)
                .into_any_element(),
        )
    }
}
