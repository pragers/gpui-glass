//! Glass surfaces for apps made with GPUI Kit: a window that lets the blurred desktop through,
//! panels, controls that look right on them, and a dock of separate panels.
//!
//! Call [`init`] once after `gpui_kit::init`, and [`apply`] for a window when it opens, when it
//! becomes active and after every change between light and dark. Then paint with [`GlassStyled`] and
//! the controls here, or read single values from [`Glass::of`].
//!
//! Whoever holds a panel paints [`Glass::panel`], which is clear enough to see the desktop through.
//! Only primary ink is readable straight on it, so [`frame`] puts a panel's content on the denser
//! [`Glass::inner`]. An app with colours of its own can test them with [`contrast`].

#![warn(missing_docs)]

pub mod contrast;
mod controls;
mod dock;
mod panel;
mod system;
mod tokens;

pub use controls::{GlassStyled, Segment, card, segment, segmented, segments, shadow};
pub use dock::{dock_area, half_gap};
pub use panel::{Frame, MOTION, Scroll, frame, scroll, spring};
pub use system::{apply, transparency_allowed};
pub use tokens::{BODY, CAPSULE, CAPTION, Glass, GlassColors, Material, init, set_material};

/// Compiles and runs the code in the documentation.
#[cfg(doctest)]
mod documentation {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../docs/guide.md")]
    struct Guide;
}
