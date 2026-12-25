//! Measures whether colours are readable on glass, for tests.

use gpui_kit::{Hsla, Rgba};

/// The colour of `top` painted over an opaque colour.
pub fn over(top: Hsla, below: Rgba) -> Rgba {
    let (t, a) = (Rgba::from(top), top.a);
    let mix = |t: f32, b: f32| t * a + b * (1.0 - a);
    Rgba { r: mix(t.r, below.r), g: mix(t.g, below.g), b: mix(t.b, below.b), a: 1.0 }
}

/// The contrast ratio of WCAG 2. Text needs at least 4.5, and large marks 3.
pub fn contrast(a: Hsla, b: Rgba) -> f32 {
    let light = |c: Rgba| {
        let f = |v: f32| {
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    };
    let (a, b) = (light(over(a, b)), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
