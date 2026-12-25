# gpui-glass

Glass surfaces, controls and a dock look for native apps made with [GPUI Kit](https://gpui-kit.com).
The blurred desktop shows through the window, and text stays readable over any desktop.

![A toolbar, a message and two docked panels in dark glass](docs/gallery.png)

- **Materials**: Clear, Regular and Solid, in light and dark.
- **Surfaces** for any element: panel, inner, card and overlay.
- **Controls**: segmented controls, a panel frame with controls that appear on hover, and a scroll area
  that fades out.
- **Dock**: GPUI Kit's dock, drawn as separate panels with gaps between them.
- **Contrast helpers**, to test your own colours on glass.

## Install

```toml
[dependencies]
gpui-glass = { git = "https://github.com/pragers/gpui-glass" }
gpui-kit = "1.1"
```

The crate is not on crates.io.

## Use

```rust,no_run
use gpui_glass::{Glass, GlassColors, GlassStyled, Material, card};
use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement, Render, Styled, TaskExt, Window,
    WindowOptions, div,
};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let glass = Glass::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(glass.gap)
            .p(glass.gap)
            .text_color(glass.ink)
            .child(card(cx).p(glass.padding).child("A toolbar"))
            .child(div().flex_1().glass_panel(cx).p(glass.padding).child("A panel"))
    }
}

fn main() {
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        gpui_glass::init(GlassColors::LIGHT, GlassColors::DARK, cx);
        let window = gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            gpui_glass::apply(Material::Regular, window, cx);
            cx.new(|_| Hello)
        });
        window.detach_and_log_err(cx);
    });
}
```

Call `apply` again when the window becomes active and after every change between light and dark.
The [guide](docs/guide.md) explains this, the surfaces and the dock. `cargo doc --open` shows the whole API.

To see everything at once:

```text
cargo run --example gallery -- dark
```

## Platforms

| System | Glass |
| --- | --- |
| Windows | Yes, unless transparency effects are off in the system settings |
| macOS | Meant to work, but not tried yet |
| Linux | Always solid, because blur depends on the compositor |

## Development

```text
cargo test
cargo clippy --all-targets -- -D warnings
```

The tests draw the controls and the dock in a headless window, and check the contrast of text over a white
and a black desktop.

## License

[MIT](LICENSE)
