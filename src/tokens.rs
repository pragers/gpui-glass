//! The colours and measures of glass, for light and dark.

use std::rc::Rc;

use gpui_kit::{
    App, Global, Hsla, Pixels, SharedString,
    component::{ActiveTheme, Theme, ThemeConfig},
    px, rgb,
};
use serde::{Deserialize, Serialize};

/// The text size of a panel's content.
pub const BODY: Pixels = px(13.);
/// The text size of labels and notes.
pub const CAPTION: Pixels = px(12.);
/// Makes a button a capsule.
pub const CAPSULE: Pixels = px(99.);

/// The colours that glass is made of in one mode, as RGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassColors {
    /// Whether these are for dark mode.
    pub dark: bool,
    /// Panels, menus and dialogs.
    pub surface: u32,
    /// Behind the panels.
    pub window: u32,
    /// Primary text.
    pub ink: u32,
    /// Labels and notes. Never put it straight on [`Glass::panel`].
    pub secondary: u32,
    /// Borders of opaque surfaces.
    pub border: u32,
    /// The raised segment of a segmented control.
    pub selected: u32,
    /// Primary actions, focus and drop targets.
    pub accent: u32,
    /// Text on `accent`.
    pub on_accent: u32,
}

impl GlassColors {
    /// The default for light mode.
    pub const LIGHT: Self = Self {
        dark: false,
        surface: 0xffffff,
        window: 0xf2f2f5,
        ink: 0x1d1d1f,
        secondary: 0x55555a,
        border: 0xe5e5ea,
        selected: 0xffffff,
        accent: 0x1b64be,
        on_accent: 0xffffff,
    };

    /// The default for dark mode.
    pub const DARK: Self = Self {
        dark: true,
        surface: 0x28282b,
        window: 0x161618,
        ink: 0xf5f5f7,
        secondary: 0xbcbcc1,
        border: 0x3d3d41,
        selected: 0x55555a,
        accent: 0x6aabf1,
        on_accent: 0x1d1d1f,
    };

    /// Those of the current mode, as given to [`init`].
    fn of(cx: &App) -> Self {
        let default = Modes { light: Self::LIGHT, dark: Self::DARK };
        let modes = cx.try_global::<Modes>().copied().unwrap_or(default);
        if cx.theme().is_dark() { modes.dark } else { modes.light }
    }

    fn put_into(&self, theme: &ThemeConfig) -> Rc<ThemeConfig> {
        let mut theme = theme.clone();
        let hex = |c| Some(SharedString::from(format!("#{c:06x}")));
        theme.colors.background = hex(self.surface);
        theme.colors.foreground = hex(self.ink);
        theme.colors.muted_foreground = hex(self.secondary);
        theme.colors.border = hex(self.border);
        theme.colors.popover = hex(self.surface);
        theme.colors.primary = hex(self.accent);
        theme.colors.primary_foreground = hex(self.on_accent);
        theme.colors.ring = hex(self.accent);
        theme.radius = Some(8);
        Rc::new(theme)
    }
}

/// What [`init`] was given.
#[derive(Clone, Copy)]
struct Modes {
    light: GlassColors,
    dark: GlassColors,
}

impl Global for Modes {}

/// How much of the blurred desktop the surfaces let through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    /// The most.
    Clear,
    /// Less, with a stronger tint.
    #[default]
    Regular,
    /// Nothing. Use it when the system turns transparency off or cannot blur.
    Solid,
}

impl Global for Material {}

/// What the window, a panel and its inner surface together let through. With more, marks of medium
/// brightness, such as a red line, fall below a contrast of 3 to 1 over a black desktop.
const LEAK: f32 = 0.09;

impl Material {
    /// All of them, for a settings menu.
    pub const ALL: [Self; 3] = [Self::Clear, Self::Regular, Self::Solid];

    /// An English name to show.
    pub fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Regular => "Regular",
            Self::Solid => "Solid",
        }
    }

    /// Solid until [`set_material`] is called, because the window has to support the others.
    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or(Self::Solid)
    }

    /// How much the window's tint and a panel each cover. White text needs a little more over a
    /// white desktop than black text over a black one.
    fn cover(self, dark: bool) -> (f32, f32) {
        match (self, dark) {
            (Self::Clear, false) => (0.15, 0.45),
            (Self::Clear, true) => (0.25, 0.55),
            (Self::Regular, false) => (0.4, 0.55),
            (Self::Regular, true) => (0.35, 0.57),
            (Self::Solid, _) => (1.0, 1.0),
        }
    }
}

/// Surfaces and spacing. Without glass, every surface is opaque.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    /// The tint behind everything. Never put text straight on it.
    pub window: Hsla,
    /// The surface of a panel, a bar or a sidebar. Never put one on another, and put only text in
    /// primary ink on it.
    pub panel: Hsla,
    /// Goes on `panel` below charts and secondary text. Clear when `panel` is opaque.
    pub inner: Hsla,
    /// The toolbar and the sidebar: `panel` and `inner` in one, so any text is readable on it.
    pub card: Hsla,
    /// The 1 px border of a panel.
    pub edge: Hsla,
    /// Menus, tooltips and dialogs.
    pub overlay: Hsla,
    /// The opaque colour that the surfaces above are made from.
    pub surface: Hsla,
    /// Primary text.
    pub ink: Hsla,
    /// Goes on a control under the pointer.
    pub hover: Hsla,
    /// Goes on a control while it is pressed.
    pub pressed: Hsla,
    /// The fill of a capsule, or the track of a segmented control.
    pub control: Hsla,
    /// The raised segment of a segmented control.
    pub selected: Hsla,
    /// The one colour for primary actions, focus and drop targets.
    pub accent: Hsla,
    /// Text on `accent`.
    pub on_accent: Hsla,
    /// Of a panel.
    pub radius: Pixels,
    /// Of a control or a segment inside a panel.
    pub control_radius: Pixels,
    /// Between the edge of a panel and its content's surface, whose corners follow the panel's.
    pub inset: Pixels,
    /// Between panels, and around them.
    pub gap: Pixels,
    /// Inside a panel.
    pub padding: Pixels,
}

impl Glass {
    /// Those of the current mode and material.
    pub fn of(cx: &App) -> Self {
        Self::new(&GlassColors::of(cx), Material::of(cx))
    }

    /// Those of any colours and material, for tests.
    pub fn new(colors: &GlassColors, material: Material) -> Self {
        let c = |hex: u32| -> Hsla { rgb(hex).into() };
        let solid = material == Material::Solid;
        let (window, panel) = material.cover(colors.dark);
        let inner = if solid { 0.0 } else { 1.0 - LEAK / ((1.0 - window) * (1.0 - panel)) };
        let white = |share: f32| gpui_kit::white().opacity(share);
        let edge = match (colors.dark, solid) {
            (_, true) => c(colors.border),
            (false, false) => white(0.7),
            (true, false) => white(0.16),
        };
        Self {
            window: c(colors.window).opacity(window),
            panel: c(colors.surface).opacity(panel),
            inner: c(colors.surface).opacity(inner),
            card: c(colors.surface).opacity(if solid { 1.0 } else { 1.0 - LEAK / (1.0 - window) }),
            edge,
            overlay: c(colors.surface).opacity(if solid { 1.0 } else { 0.97 }),
            surface: c(colors.surface),
            ink: c(colors.ink),
            hover: c(colors.ink).opacity(0.06),
            pressed: c(colors.ink).opacity(0.1),
            control: c(colors.ink).opacity(0.08),
            selected: c(colors.selected),
            accent: c(colors.accent),
            on_accent: c(colors.on_accent),
            radius: px(16.),
            control_radius: px(8.),
            inset: px(4.),
            gap: px(8.),
            padding: px(16.),
        }
    }

    /// The corners of `inner`, which follow the panel's.
    pub fn inner_radius(&self) -> Pixels {
        self.radius - self.inset
    }
}

/// Puts these colours into both themes of GPUI Kit. Call it once, after `gpui_kit::init`. Change
/// other parts of the themes, such as the font, before it, because it applies them too.
pub fn init(light: GlassColors, dark: GlassColors, cx: &mut App) {
    cx.set_global(Modes { light, dark });
    Theme::update(cx, |theme| {
        theme.light_theme = light.put_into(&theme.light_theme);
        theme.dark_theme = dark.put_into(&theme.dark_theme);
    });
    Theme::change(Theme::global(cx).mode, None, cx);
    set_material(Material::of(cx), cx);
}

/// Changes the material without asking the system or telling the window, which
/// [`apply`](crate::apply) does. Call it again after every change between light and dark, because the
/// theme then forgets the window's tint.
pub fn set_material(material: Material, cx: &mut App) {
    cx.set_global(material);
    let window = Glass::of(cx).window;
    // The window's root paints this token. `Theme::update` would copy it to `colors.background`,
    // which other components need to stay opaque.
    cx.global_mut::<Theme>().tokens.background = window.into();
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::{contrast, over};

    #[test]
    fn text_is_readable_over_any_desktop() {
        for colors in [GlassColors::LIGHT, GlassColors::DARK] {
            for (material, desktop) in
                Material::ALL.into_iter().flat_map(|m| [0x000000, 0xffffff].map(|d| (m, d)))
            {
                let g = Glass::new(&colors, material);
                let window = over(g.window, rgb(desktop));
                let outer = over(g.panel, window);
                assert!(contrast(g.ink, outer) >= 4.5, "{}", contrast(g.ink, outer));
                let (panel, card) = (over(g.inner, outer), over(g.card, window));
                let overlay = over(g.overlay, rgb(desktop));
                let controls =
                    [over(g.hover, panel), over(g.control, panel), over(g.control, card)];
                for text in [g.ink, rgb(colors.secondary).into()] {
                    for below in [panel, card, overlay].into_iter().chain(controls) {
                        let ratio = contrast(text, below);
                        assert!(ratio >= 4.5, "{ratio} for {text:?} on {below:?}");
                    }
                }
                assert!(contrast(g.ink, g.selected.into()) >= 4.5);
                assert!(contrast(g.on_accent, g.accent.into()) >= 4.5);
                assert!(contrast(g.accent, panel) >= 3.0);
            }
        }
    }

    #[test]
    fn solid_lets_nothing_through() {
        for colors in [GlassColors::LIGHT, GlassColors::DARK] {
            let g = Glass::new(&colors, Material::Solid);
            assert!([g.window, g.panel, g.card, g.overlay, g.edge].iter().all(|c| c.a == 1.0));
        }
    }
}
