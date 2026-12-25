//! What the system and the window have to do for glass.

use gpui_kit::{App, Window, WindowBackgroundAppearance};

use crate::tokens::{Material, set_material};

/// Whether the system lets a window show what is behind it. Ask again when the window becomes
/// active, which costs less than watching for changes.
#[cfg(windows)]
pub fn transparency_allowed() -> bool {
    windows::UI::ViewManagement::UISettings::new()
        .and_then(|settings| settings.AdvancedEffectsEnabled())
        .unwrap_or(false)
}

/// Whether the system lets a window show what is behind it. On Linux the blur depends on the
/// compositor, so the window stays solid there.
#[cfg(not(windows))]
pub fn transparency_allowed() -> bool {
    cfg!(target_os = "macos")
}

/// Makes the app and this window of `material`, or of [`Material::Solid`] when the system does not
/// allow transparency. Call it again after every change between light and dark.
pub fn apply(material: Material, window: &mut Window, cx: &mut App) {
    let material = if transparency_allowed() { material } else { Material::Solid };
    set_material(material, cx);
    window.set_background_appearance(match material {
        Material::Solid => WindowBackgroundAppearance::Opaque,
        _ => WindowBackgroundAppearance::Blurred,
    });
    window.refresh();
}
