<div align="center">
  <img src="https://raw.githubusercontent.com/MasterKPG/rust-glass/main/media/header.png" alt="rust-glass" width="100%">
</div>

<h3 align="center">Liquid Glass controls for Rust, drawn on the GPU</h3>

<div align="center">

[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![License][license-badge]][license-url]
[![Tests][tests-badge]][tests-url]

**[Guide][guide] · [API docs][docs-url] · [Roadmap][roadmap] · [Changelog][changelog]**

</div>

[crates-badge]: https://img.shields.io/crates/v/rust-glass.svg
[crates-url]: https://crates.io/crates/rust-glass
[docs-badge]: https://img.shields.io/docsrs/rust-glass
[docs-url]: https://docs.rs/rust-glass
[license-badge]: https://img.shields.io/crates/l/rust-glass.svg
[license-url]: #license
[tests-badge]: https://img.shields.io/github/actions/workflow/status/MasterKPG/rust-glass/release.yml?branch=main&label=tests
[tests-url]: https://github.com/MasterKPG/rust-glass/actions/workflows/release.yml
[guide]: https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md
[roadmap]: https://github.com/MasterKPG/rust-glass/blob/main/ROADMAP.md
[changelog]: https://github.com/MasterKPG/rust-glass/blob/main/CHANGELOG.md

rust-glass is a UI framework that draws controls in the style of Apple's Liquid Glass. Glass bends, blurs and tints whatever is behind it, including other glass, and every control moves on springs. The API is immediate mode, like egui. It runs on Windows, macOS and Linux through wgpu.

**The project is early. Expect breaking changes between minor versions.**

![Material lab with a clear lens over ribbons](https://raw.githubusercontent.com/MasterKPG/rust-glass/main/preview/lab-clear.jpg)

The tab bar selection lifts into a clear blob while you drag it:

![Dragging the tab bar selection](https://raw.githubusercontent.com/MasterKPG/rust-glass/main/preview/tabs.gif)

A button pinches into a drop that swells into its menu, and the menu flows back into it:

![A menu flowing out of its button and back](https://raw.githubusercontent.com/MasterKPG/rust-glass/main/preview/menu.gif)

The slider thumb turns into a lens and stretches with the motion:

![Dragging a slider](https://raw.githubusercontent.com/MasterKPG/rust-glass/main/preview/slider.gif)

The + button splits into drops that pull apart and fuse again:

![The + button splitting into drops](https://raw.githubusercontent.com/MasterKPG/rust-glass/main/preview/split.gif)

More pictures are in the [preview folder](https://github.com/MasterKPG/rust-glass/tree/main/preview).

## What rust-glass does differently

### Glass that sees what is under it
Each glass element samples what is already drawn below it, other glass included, bends it along a rounded bevel, splits its colors at the edge and blurs it. A framework that paints everything in one pass cannot do that, egui included, so rust-glass has its own renderer. Shapes of one element fuse like drops of liquid.

### Motion on springs
Every value moves on a spring, so any animation can be interrupted and looks the same at any frame rate. Thumbs stretch with their speed, menus grow out of their button as a drop and flow back into it, and elements morph from one view into another.

### Adapts like iOS
Small glass measures what is behind it and turns light or dark. The theme has the iOS 27 transparency setting, from clear to tinted, and settings for reduced transparency, reduced motion and increased contrast.

### Fast on integrated GPUs
Only the part of the window that changed is drawn, and an idle window uses no CPU. Large blurred glass draws its inside at half resolution, and the glass steps down by itself when the GPU cannot keep up. Every push to the development branch is checked against a frame budget in CI. On Intel UHD Graphics at 1770 by 1170, a page drawn in full takes 3 to 5 ms of GPU time and a still frame about 0.4 ms.

### Themes as data
Widgets ask the theme for the material of their role, such as toolbar, menu or sheet. A theme file in TOML changes only what it names (`toml` feature), and Glass Studio in the showcase exports a theme as Rust or TOML.

### Glass in any shape
Besides rounded rectangles, glass takes the outline of an ellipse, a rounded polygon or star, a path, any built in icon, or a distance field made from an image, an SVG path or text, and every kind fuses with the others.

### In your own renderer, the browser or egui
`GlassRenderer` draws into textures of an app that owns its wgpu device, such as a game, and glass bends the app's own scene. rust-glass builds for the browser with WebGPU (`examples/web`), and the `rust-glass-egui` crate puts glass over an egui interface.

### Everything a real app needs
Keyboard focus, screen readers through [AccessKit](https://accesskit.dev), text fields with undo and input methods, drag and drop, lists of any length that only lay out the visible rows, image decoding (`image` feature), and settings and window state that persist between runs (`persistence` feature).

Widgets: buttons, button groups, split button, slider, stepper, drag value, switch, checkbox, radio button, segmented control, tab bar, text fields, menus, combo box, context menu, color picker, progress bar, gauge, spinner, tooltip, toast, alert, modal, sheet, window, panel, navigation list, settings row, scroll area, drag source, drop zone, reorderable list, collapsing section, table, card, image, link, navigation bar, toolbar with search, split view with sidebar and inspector, glass container, page control and badges.

## Learn rust-glass

- [Set up a project](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#set-up-a-project) and [the app loop](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#the-app-loop)
- [Layout](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#layout), [widgets](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#widgets) and [menus, dialogs and windows](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#menus-dialogs-and-windows)
- [Theme](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#theme) and [materials](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#materials)
- [Your own widgets](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#custom-painting-and-your-own-widgets) and [animation](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#animation-and-repainting)
- [Testing without a window](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/GUIDE.md#testing-without-a-window)
- The [API reference](https://docs.rs/rust-glass) on docs.rs

## Install

You need Rust 1.90 or newer and a GPU with Vulkan, DirectX 12 or Metal.

```bash
cargo add rust-glass
```

To try the version in development: `cargo add rust-glass --git https://github.com/MasterKPG/rust-glass --branch dev`.

## Example

```rust
use rust_glass::prelude::*;

struct Hello {
    volume: f32,
    wifi: bool,
}

impl App for Hello {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        // Glass needs something behind it to bend.
        let screen = ctx.screen;
        ctx.background().gradient(screen.expand(64.0), 0.0, Color::INDIGO, Color::ORANGE, vec2(0.5, 0.5));

        let panel = Rect::from_center_size(screen.center(), vec2(360.0, 220.0));
        Panel::new("main", panel).padding(22.0).show(ctx, |ui| {
            ui.heading("Hello");
            ui.slider(&mut self.volume, 0.0..=1.0);
            ui.toggle(&mut self.wifi, "Wi-Fi");
            if ui.prominent_button("Reset").clicked() {
                self.volume = 0.5;
            }
        });
    }
}

fn main() -> Result<(), String> {
    run(Options::default(), Hello { volume: 0.3, wifi: true })
}
```

## Showcase

The showcase has a page for every group of widgets, and Glass Studio: a slider for every material and theme setting, a live preview on real controls, and export as a Rust file or a TOML theme file.

```bash
git clone https://github.com/MasterKPG/rust-glass
cd rust-glass
cargo run --release -p showcase
```

Drop an image on the window to use it as the wallpaper, or a `.toml` theme file to load it. To render every page to PNG without a window and print timings, run `cargo run --release -p showcase -- --capture captures`. `--bench FILE` writes the frame budget of every page and of a set of interactions, and `--compare BASE HEAD` fails when HEAD is more than 15 percent worse than BASE.

## How the glass is drawn

1. The scene is drawn into a texture. Before a pass with glass, the area behind the glass is copied and scaled down into a chain of smaller copies for blurring.
2. A shader computes the distance to the outline of each glass shape. Near the outline it samples the backdrop further inwards, along the curve of a rounded bevel. Red bends a little more than blue.
3. Blur mixes two levels of the scaled copies, so its radius can animate smoothly.
4. Rim light, edge, glow and shadow come from the same distance.
5. Draws that do not overlap share a pass. A page with 28 glass elements needs 3 passes.

A renderer that draws egui apps with glass widgets is planned, see the [roadmap](https://github.com/MasterKPG/rust-glass/blob/main/ROADMAP.md#egui-integration).

## Platforms

- Windows: tested by hand on Vulkan and DirectX 12.
- macOS (Metal) and Linux (Vulkan): every push runs the tests and renders every page in CI. The renders match Windows except for the text, which uses each platform's own font.
- The browser (WebGPU): `examples/web`, checked in headless Chromium on SwiftShader. Not yet tried on a real GPU in a browser.
- Screen readers: tested with Windows UI Automation. VoiceOver and Orca have not been tried yet.

Contributions are not open.

## License

MIT or Apache-2.0, at your option: [LICENSE-MIT](https://github.com/MasterKPG/rust-glass/blob/main/LICENSE-MIT), [LICENSE-APACHE](https://github.com/MasterKPG/rust-glass/blob/main/LICENSE-APACHE).

rust-glass is an independent project, not affiliated with Apple. It contains no Apple code, fonts, icons or images.
