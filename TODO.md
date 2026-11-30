# TODO

Short-term work. The long-term plan is in [ROADMAP.md](ROADMAP.md).

## In progress

### v0.5: components on shared primitives
Desktop forms follow macOS 27 and touch forms iOS 27. Window behavior follows the platform the app runs on. Defaults sit inside the window, and other styles, such as a floating sidebar, are options on the same component.

Done:
- [x] Navigation bar with large title, scroll edge and title handover; toolbar with round buttons and a search field
- [x] iOS 27 look of regular glass: thin dark line on the side edges, lighter dark glass
- [x] Search field in the toolbar that opens in place with a close button
- [x] Bar title blurs only its letters (`Painter::text_blurred`), fonts in `Theme::typography`, Inbox page across the window with a Phone button

#### 1. Idiom: desktop and touch
- [x] `Theme::platform`, `Theme::idiom`, `Theme::button_order` and `Theme::long_press`, picked from the target and open to override, with a preview on the Settings page
- [x] Context menus on a secondary click, and on a long press of a touch screen or with the touch idiom
- [x] Alert buttons in the order of the platform
- [x] 44 point targets with the touch idiom
- [ ] Desktop sizes measured from macOS 27
- [ ] Desktop form of the navigation bar and toolbar

#### 2. Glass container
Several shapes that merge and split as one surface, with ids that morph between states. `Glass::group` and `Context::morph` are the start.
- [x] `GlassContainer`: shapes keyed by id that merge within a spacing, split off and flow back in, and move on springs to a new place (fork, 2026-11-30)
- [ ] `Glass::shapes` as an inline list for one or two shapes, so glass stops allocating every frame (breaking change, lands with the container API)
- [ ] Toolbar groups: several items on one piece of glass
- [ ] Glass that merges and splits, as in the Photos search circle and the Safari bar
- [ ] Search tab that splits off the tab bar

#### 3. Layout constraints and concentric corners
- [ ] Flexible and fixed spacers, minimum and maximum sizes, items that share what is left of a row
- [x] Concentric corners: `Corner::concentric`, `Corner::inset`, `Ui::concentric_corner` and `Button::concentric`; panels, cards, glass panels and split view columns hand them down (fork, 2026-11-30)
- [ ] Toolbar spacers, and an overflow menu when the window gets too narrow
- [ ] Sidebar that runs edge to edge in the window, with a floating style as an option
- [x] `SplitView` with a sidebar and an inspector `SplitColumn`, dividers that resize within a range, close when dragged far past it and take arrow keys (fork, 2026-11-30)
- [ ] Sheet detents: medium and large, inset partial height sheets

#### 4. Presentations that grow out of their control
Menus already flow out of their control through `popup_from`; the rest moves onto it.
- [ ] Sheets that grow out of their button
- [ ] Confirmation dialog that grows out of its button
- [ ] Popover (the fork's unfinished `wip/components` branch has an arrowed popover, left out because it does not flow on `Liquid` like `popup_from`)
- [ ] Context menu with a preview of its target
- [ ] Menu sections, inline pickers, a palette row and nested submenus

#### 5. Bars driven by scrolling
`ScrollArea` publishes its offset and speed, and bars read them.
- [ ] Large title stretch when the list is pulled down past the top
- [ ] Tab bar that minimizes on scroll, with the mini player as bottom accessory
- [ ] Desktop toolbar over scrolling content

#### Components on the primitives
- [ ] Date and time pickers: graphical and wheel for touch, a desktop form
- [ ] Wheel picker
- [x] `PageControl`: click, drag to scrub, arrow keys (fork, 2026-11-30)
- [ ] Slider with tick marks and a neutral value
- [ ] Swipe actions and edit mode in lists
- [ ] Table with sortable and resizable columns, and an outline list with disclosure rows
- [ ] Token field
- [x] Badges on buttons (`Button::badge`) and tab bar items (`TabBar::badges`), read as values by screen readers (fork, 2026-11-30)
- [ ] Badges on sidebar rows and toolbar items
- [ ] Inactive windows: how glass and controls change when the window loses focus
- [ ] Check `CLEAR` and `THICK` against the footage: clear glass over photos, menus and sheets

#### References
The iOS 27 recordings are in `references/videos/v0.5/`. Render with `--phone DIR`, track the scroll of a recording with frame matching, and replay it with `--offsets FILE` to compare frame by frame.
- [ ] Batch 2 iPhone recordings: pickers, page control, swipe actions, palette menus, slider ticks, badges, iPad sidebar
- [ ] macOS 27 recordings at 60 fps and full size screenshots: toolbars, sidebar, split views, sheets, alerts, popovers, menus, pickers, tables, scrolling under the toolbar, inactive windows

## Next
- [x] Web build (fork, 2026-11-30): rust-glass on wasm32 with WebGPU through `GlassRenderer`, `examples/web`, fonts through `Context::with_fonts`
- [ ] The showcase itself on the web, on a static page (GitHub Pages): it needs its pages without `run`, the `image` crate without files, and a font
- [ ] Clipboard on the web: copy through `navigator.clipboard`, paste from the browser's paste event
- [ ] AccessKit on the web (no adapter for winit's canvas yet)
- [ ] Check `examples/web` in a browser with a real GPU; headless Chromium here renders it on SwiftShader, and only offscreen (`?capture`), since presenting a WebGPU canvas there loses the GPU connection
- [ ] Try the accessibility tree with VoiceOver on macOS (needs a Mac)
- [ ] Try the accessibility tree with Orca on Linux (needs a Linux desktop)
- [ ] Touch gestures with momentum
- [ ] The first frames of a full page blur cost about 24 ms on Intel UHD while the GPU clocks up from idle (album view). The sharp copy is gone and the inside is drawn at half resolution; what is left is the clock
- [ ] At 4K on Intel UHD a render pass over the scene costs about 7 ms even when it draws nothing (Vulkan and DirectX 12 alike), likely the driver resolving a compressed target at the low clock of the bench. Try fewer scene passes, or a scene texture without compression
- [ ] Partial frames differ from full redraws by 1 or 2 steps of 8 bit color on a few thousand pixels of some pages (Buttons, Segments, Text Fields, Menus, Feedback, Windows); it was already so before v0.4. Find the pass that reads differently
- [ ] `Ui::reorder` builds ids by hashing each item, so two equal items share an id. Take a key per item instead
- [ ] The renderer drops glass probes past 512 and clamps passes past 64 without a word: grow the buffers or log it
- [ ] Check after a few pushes whether the frame budget on the macOS runner is steady enough at 15 percent, or needs a third run per side

### Glass in any shape
- [ ] Glass shapes add 3 heap allocations per frame on every page (about 335 to 338), even with only rounded rectangles; find them in the point and shape lists of the renderer
- [ ] Check on a real GPU (Intel UHD) that rounded rectangles cost what they did; lavapipe shows all pages within 2 percent

### Glass Studio
- [ ] `Theme::typography` in theme files and in the Rust export (it needs serde for `TextStyle`)
- [ ] Load an exported Rust file back by parsing the values it wrote (TOML loads already)
- [ ] Save the lens material in the TOML file too, or a second file, so a Load restores the whole session
- [ ] A file dialog for export and load, instead of fixed names in the current folder
- [ ] Tune the role of the glass under the pointer: click a control in the preview to pick its role

### Motion
- [ ] Check on the Windows desktop whether edges still look pixelated during morphs now that `Quality::Auto` ignores the clock up after idle; run with `RUST_GLASS_TRACE` to see the quality step of each frame
- [ ] Sheets and alerts could open on `Liquid` too, and the split button could use it for its drops
- [ ] The reference only shows menus from round buttons: check a menu from a long control (a pill like the color well) against iOS footage, especially whether it closes through a drop as it opens
- [ ] Per-corner give for a landing drop: iOS menus land lopsided for a frame or two, ours stay symmetric
- [ ] The album and `Context::morph` could squeeze and stretch with their change of speed like thumbs

### Speed
- [ ] Several damage rectangles instead of one, for two things that animate far apart
- [ ] The Lists & Drag page allocates about 960 times per frame against about 330 elsewhere: find what its rows allocate

## Backlog
- [ ] Drag and drop between windows and to other apps
- [ ] Image tests against stored reference renders
- [x] egui, first step (fork, 2026-11-30): `rust-glass-egui` with `EguiGlass`, egui drawn into a texture with glass over it
- [ ] egui, next step: glass widgets inside egui's layout with egui drawing over glass, through a renderer that takes egui's paint jobs in order (see the roadmap)
- [ ] An eframe example (eframe 0.37 is on wgpu 30 too)
- [ ] Bevy plugin: Bevy 0.20 (`bevy_render` 0.20.1) is on wgpu 30, so `GlassRenderer` can draw with Bevy's `RenderDevice` and `RenderQueue` into a camera's target, with the 3D scene added as a texture for glass to bend. Not started

## Done (recent)
- [x] Image loading and app helpers (fork, 2026-11-30): `image` feature with `Context::load_image` and `load_image_file`; `persistence` feature with the `persist` module and `Options::remember_window`, checked in a window under Xvfb
- [x] Glass in any shape (2026-11-30): ellipses, rounded polygons, stars, paths, icons and distance field masks from alpha images, SVG paths and text, fused with each other; a shape picker in Glass Studio; a headless test that each kind bends only inside its outline
- [x] Themes as data and Glass Studio (2026-11-30): `serde` and `toml` features with partial theme files and hex colors; `SurfaceRole` and `Theme::material_for` with a per-role override table, used by every built-in widget with the same pixels as before; Glass Studio with a slider for every material and theme setting, a live preview, export as Rust and TOML, copy and load; a test that compiles an exported file
- [x] Platform and idiom (2026-11-30): `Platform`, `Idiom` and `ButtonOrder` in the theme, alert buttons in the platform's order, long press for context menus, 44 point touch targets, a platform preview on the Settings page; `card` and `glass_panel` share one layout, and one press slop serves taps, double clicks, long presses and drags
- [x] README header, badges and links, a section on what rust-glass does differently, a menu clip, and the preview rendered again (2026-11-28)
- [x] Menu drops (2026-11-28): popups grow out of a small round drop the control pinches into, flowing glass is a capsule instead of an oval, a growing drop stays round, a second right click closes the open context menu and opens a new one
- [x] Liquid motion (2026-11-28): `Liquid` fitted to the iOS 27 menu clip (about 4 px off per frame); every popup flows on it, fills on glass cards lift into their menu, context menus grow from a small drop; slider fill under the middle of the thumb until the ends, track shorter than the thumb's travel as on iOS
- [x] Motion pass (2026-11-28): thumbs and the tab bar blob shaped by change of speed, the same both ways and squeezed at either end; slider fill that reaches both ends; menus, combo boxes and the color well that grow out of their control's glass and flow back into it; context menus from the pointer; popup and window content kept inside the rounded glass; `Quality::Auto` that ignores the GPU clocking up after idle
- [x] v0.4 speed work (2026-11-28): the inside of large blurred glass drawn at half resolution (4 percent faster pages at 4K, album and sheet transitions 5 to 11 percent, same picture within one step of 8 bit color); `Quality` with an automatic step that drops glass shadows first (12 to 16 percent at 4K, a fifth of a menu or sheet opening); renderer lists and widget state reused from frame to frame (about 450 allocations per frame down to about 330, the rest inside wgpu), with the count in the frame budget
- [x] Fixes (2026-11-28): caret after a new line in multi-line fields, segmented selection centered at every scale, dark glass edges without a light band, a tighter tab bar blob checked against the iOS 27 clips
- [x] Speed pass (2026-11-27): frame budget per page and per interaction, checked in CI against the commit before; blurred glass skips the sharp copy (captures down about 70 percent); springs stop once their motion no longer shows (a switch rests after 61 frames instead of 153). Shader variants without the lens were measured and dropped: the branches are the same across a draw, so they cost nothing to skip
- [x] Tweaks pass against iOS 27 footage (2026-11-27): tab bar blob refraction, rainbow edge, size and settle; resting selection shade; soft glass edge; press glow; `Material::liquidity` in the Material Lab; drops that land where they were let go; album view that opened only when the pointer moved
- [x] Field report from building EqualizeR (2026-11-26): damage tracking with backdrops kept per pass, timed repaints and a waker, hidden drawing for warm pages, press to select in sidebars, unsmoothed and peak frame timings with a trace file, time-based cache retention, a growing glyph atlas, scroll area column and bar options, no panic in short scroll areas, window options for icon, start hidden, title bar and close
- [x] Docs pass for the v0.3 release: guide, README and roadmap (2026-11-26)
- [x] Polish pass (2026-11-26): gauge labels fit their ring with padding, flat progress bar, collapsing sections without a stall, menus and context menus that close in one motion, overlay blur that fades with the overlay, button labels without shake, a grab animation for drag sources, and album morphs that settle as soon as they are in place
- [x] Preview pictures and clips rendered again from the new showcase (2026-11-26)
- [x] Content blur during transitions: overlays, showcase pages and the album view (2026-11-26)
- [x] Elements morph from one view into another with `Context::morph` (2026-11-26)
- [x] Focus from the keyboard or a screen reader scrolls the widget into view (2026-11-26)
- [x] Reordered lists make room for the dragged item (2026-11-26)
- [x] Menus, alerts and sheets blur their content while they form (2026-11-26)
- [x] Nested masks combine, so a segmented control fades at the edge of a scroll area (2026-11-26)
- [x] Shorter README, roadmap and guide (2026-11-26), guide examples checked by the doc tests
- [x] Showcase that is easier to read: titled cards, labeled controls (2026-11-26)
- [x] API docs for every public item (2026-11-26)
- [x] Clear names and one module per widget (2026-11-26)
- [x] Compared the macOS and Linux renders from CI with Windows: glass matches, only the fonts differ (2026-11-26)
- [x] Accessibility tree through AccessKit, checked with Windows UI Automation (2026-11-26)
- [x] Horizontal and two axis scrolling, wheel routed per axis (2026-11-26)
- [x] Lists that lay out only the visible rows (2026-11-26)
- [x] Drag and drop, reorderable lists (2026-11-26)
- [x] Undo and redo in text fields, input method preview (2026-11-26)
- [x] Showcase on DirectX 12 renders like Vulkan; macOS and Linux run in CI (2026-11-26)
- [x] Public repository, license, guide, v0.1.0 on crates.io and GitHub (2026-11-25)
- [x] Releases from pushes to main (2026-11-25)
- [x] Renderer, material, springs, text, input and layout (2026-11-25)
- [x] Slider and segmented control matched frame by frame to the reference clips (2026-11-25)
- [x] Tab bar blob refitted to the clip (2026-11-25)
- [x] Pass planning by overlap, from up to 22 passes to 3 (2026-11-25)
