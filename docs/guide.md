# Guide

## Setting up

1. Call `gpui_glass::init` once, after `gpui_kit::init`. It puts the colours into GPUI Kit's light and dark
   themes. Change other parts of the themes, such as the font, before it.
2. Call `gpui_glass::apply` when a window opens. It chooses the material, tints the window and turns on the
   blur.
3. Call `apply` again when the window becomes active, because the user may have changed the system's
   transparency setting, and after every change between light and dark, because GPUI Kit's theme then forgets
   the tint.

```rust
use gpui_glass::Material;
use gpui_kit::{Context, Window};

struct Main {
    material: Material,
}

impl Main {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            gpui_glass::apply(this.material, window, cx);
        })
        .detach();
        Self { material: Material::Regular }
    }
}
```

## Materials

| Material | What it does |
| --- | --- |
| `Clear` | Lets the most of the desktop through |
| `Regular` | The default, with a stronger tint |
| `Solid` | Opaque surfaces |

`apply` uses `Solid` when `transparency_allowed` says no. `Material` implements serde's traits as `clear`,
`regular` and `solid`, so it can be part of a settings file.

`set_material` changes only the colours. Use it in tests, or when you set the window's background yourself.

## Surfaces

Import `GlassStyled` to paint any element.

| Method | For | Text on it |
| --- | --- | --- |
| `glass_panel` | A panel | Primary ink only |
| `glass_inner` | The content of a panel, on `glass_panel` | Any |
| `glass_card` | A toolbar or a sidebar | Any |
| `glass_overlay` | Messages, dialogs and tooltips | Any |

- Never put a panel or a card on another one. The surfaces would add up and hide the desktop.
- Never put text straight on the window's tint.
- `Glass::of(cx)` has the single colours, corner radii and gaps. Read it on every draw, because it depends on
  the mode and the material.

## Controls

- `segments` and `segment` make a segmented control from callbacks. They work anywhere.
- `segmented` makes one from a list, for a view that changes its own fields.
- `frame` is the content of a panel: a row of controls above a body. Its `quiet` controls show only on hover
  or with keyboard focus. It paints the inner surface, unless you call `bare`.
- `scroll` fades out its last lines while more follows. Call `without_fade` when it is not in a panel.

## Dock

`dock_area` creates GPUI Kit's `DockArea` with panels that have gaps between them. Layouts, dragging and
saving work as in GPUI Kit. Each panel keeps `half_gap` on every side, so give the dock the same padding to
make all gaps equal. [`examples/gallery.rs`](../examples/gallery.rs) has a complete one.

## Your own colours

Pass your own `GlassColors` to `init`. Then test them, because a desktop can be white or black:

```rust
use gpui_glass::{Glass, GlassColors, Material, contrast::{contrast, over}};
use gpui_kit::rgb;

let colors = GlassColors { accent: 0x0f766e, ..GlassColors::LIGHT };
for material in Material::ALL {
    for desktop in [0x000000, 0xffffff] {
        let glass = Glass::new(&colors, material);
        let panel = over(glass.inner, over(glass.panel, over(glass.window, rgb(desktop))));
        assert!(contrast(glass.ink, panel) >= 4.5);
        assert!(contrast(glass.accent, panel) >= 3.0);
    }
}
```

Text needs a contrast of at least 4.5, and large marks 3.
