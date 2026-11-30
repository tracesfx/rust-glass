# Changelog

All notable changes are listed here. Format: Keep a Changelog.

## [Unreleased]

### Changed
- Faster start on Windows, measured on an RTX 3060: the text engine loads a fixed list of platform fonts (`FontSet::Platform`, the new default) instead of scanning every installed font. Start-up of the text engine went from about 115 ms to 5 ms, and the first frame's text from about 215 ms to under 10 ms, since font matching no longer runs over hundreds of faces. `FontSet::System` keeps the old behavior; macOS and Linux still scan, as they have no list yet.
- The renderer compiles its pipelines on several threads at once. With DirectX 12 and FXC this cuts start-up from about 3.2 to 2.1 seconds; Vulkan compiles fast either way.

### Added
- `FontSet`, `TextEngine::with_font_set`, `Context::with_font_set` and `Options::fonts`.
- `Options::present_mode`. On NVIDIA with Vulkan, `Mailbox` sets the swapchain up in about 20 ms instead of about 270 ms and uses about 45 MB less memory.
- `Platform`, `Idiom` and `ButtonOrder`, and the theme settings built on them: `Theme::platform`, `Theme::idiom`, `Theme::button_order` and `Theme::long_press`. Each starts from the platform the app is built for and can be changed at any time; `Theme::set_platform` switches the platform together with its button order. The Settings page of the showcase previews each platform and idiom.
- A press held still for `Theme::long_press` (0.5 seconds, as in UIKit and Flutter) opens context menus. With `Idiom::Desktop` this applies to touch screens, as Windows does; with `Idiom::Touch` to every press. A press that turned into a long press clicks nothing when it ends.
- With `Idiom::Touch` every control reacts within at least 44 by 44 points around its center, the default control size of iOS in Apple's guidelines.
- `Event::TouchDown` and `Input::touch` tell a press of a touch screen from a mouse button.
- `NavigationBar`, `LargeTitle`, `Toolbar` and `BarItem`, measured frame by frame on iOS 27 Mail recorded at 3x. The navigation bar has a round back button, 44 point glass buttons 16 points from the edges and 11 apart, and a title that blurs in once the large title scrolls under the bar buttons, its second line a few frames behind. A frosted scroll edge in the color of the content fades in over what scrolls beneath and ends in a straight line 10 points below the buttons. The toolbar lays out 48 point glass, 28 points from the sides and bottom, with a search field that takes the room left over.
- `Weight::Heavy`, used by large titles.
- `Theme::typography` and `Typography`: the fonts of large titles and bars. Sizes and places follow iOS 27, the weights are the app's choice. The defaults were measured on an iPhone with Bold Text on, so they are about one step heavier than iOS without it.
- `Painter::text_blurred` blurs only the text, in the shader, so text coming into focus leaves no blurred box over the content behind it.
- `Toolbar::search` makes the search field of a toolbar work: a click opens it, the other items fade out, the field stretches across the bar and takes the keyboard, and a round close button grows at the end, as in iOS 27 Mail. The close button or Escape closes it and clears the text. `BarResponse::searching` says when to show results. On a phone iOS also lifts the row above the keyboard; rust-glass targets desktops and the browser for now, so the field opens in place.
- `TextEdit::frameless` draws a field without its box, padding or focus ring, for text inside glass of your own, and `TextEdit::style` sets its font.
- `Toolbar::max_width` keeps a toolbar the width of a phone's in a wide window.
- The Inbox page fills the window like the Player; its Phone button shows it on a phone sized screen instead.
- `TextLayout::baseline`, the distance from the top of a layout to the baseline of its first line.
- `Painter::icon_with_stroke` draws an icon with thicker or thinner lines; `Icon::STROKE` is the regular width. Filled parts grow with the lines.
- `Icon::Mic`, `Icon::Filter` and `Icon::Compose`.
- `Material::edge_sides`: the dark line inside the outline follows the left and right edges, as iOS 27 draws buttons and bars, instead of fading on the side away from the light.
- An Inbox page in the showcase, and `--phone DIR` to render it as a 393 by 852 point phone screen at 3x, in light and dark. `--offsets FILE` replays a list of scroll positions frame by frame, to lay the result over a screen recording.
- `animation::Liquid` and `Flow`: glass that flows from one rectangle into another like a drop, fitted frame by frame to the menus of iOS 27. The outline and the volume move on separate springs, and the side that changes least takes what the volume leaves it, so a growing shape first swells into a round drop and then stretches out, and a shrinking one pulls in, bulges and drains with a small give. The point both rectangles share, such as the corner a menu shares with its button, stays put. `Context::flow` turns the bulges and overshoot off with `Theme::reduce_motion`.
- `popup_cover` tells a control drawn as a fill how much of it the glass of its popup covers.
- `--only a,b` in the showcase limits `--motion` to the clips named.
- `popup_from` and `PopupFrom` say what a popup grows out of. `PopupFrom::Glass` takes over the glass of the control that opened it: the popup starts with its shape, corners, material and press glow, turns into the menu, and flows back into the control when it closes, so there is only ever one piece of glass. `PopupFrom::Fill` fades in from a control drawn as a fill, and `PopupFrom::Point` grows from a point. `popup_shown` tells a control when to leave its glass to the popup.
- `Corner::Exact` gives corner radii and the exponent of the curve directly, and `Corner::blend` turns one kind of corner into another without a jump.
- `--motion` in the showcase also renders the slider and the tab bar thrown into each end, a menu, the color well and the context menu, frame by frame.
- The trace written with `RUST_GLASS_TRACE` shows the quality step of each frame.
- `--preview` in the showcase also renders a menu that grows out of its button and flows back, for the README.
- `GlassRenderer` draws rust-glass into textures of an app that owns its wgpu device: a game, an editor, or an app with its own event loop. `FrameInput` carries the size, scale, time and events of a frame. `GlassRenderer::run_ui` takes a closure, `run_app` an `App`.
- `Context::add_texture`, `replace_texture` and `texture_changed` draw a texture of the app like an image, so glass bends a 3D scene or a video.
- `WinitInput` turns winit window events into rust-glass events, and `cursor_icon` maps the cursor, for apps that run winit themselves.
- `Waker::new` and `Context::set_waker` let an embedding app decide what wakes its loop. `accessibility::from_accesskit_event` turns AccessKit requests into events.
- The `winit` feature, on by default, holds the window host (`run`, `Options`, `WinitInput`). Without it rust-glass does not depend on winit, its AccessKit adapter or the clipboard crate.
- `wgpu` is re-exported.
- `examples/embedded`: a wgpu app with its own window and animated scene, and a glass HUD over it.
- `SurfaceRole` names the part a piece of glass plays: `Control`, `ControlOverMedia`, `Bar`, `Toolbar`, `Sidebar`, `Panel`, `Card`, `Menu`, `Tooltip`, `Sheet`, `Dialog`, `Window`, `Toast`, `Lifted`, `Lens`, `Selection` and `SelectionLabels`. `Theme::material_for(role)` returns its material: the override in the new `Theme::roles` table if there is one, or else the preset field the role uses (`Theme::preset_for`). `RoleOverrides` is a fixed table with `set`, `get`, `remove`, `iter` and a const `with`, so reading it never allocates.
- `Panel::role` sets the role of a panel's glass. The default is `SurfaceRole::Panel`.
- A `serde` feature derives `Serialize` and `Deserialize` for `Color`, `Vec2`, `Rect`, `Corner`, `Material` and `Theme`. Themes and materials are written as the fields that differ from `Theme::default()` and `Material::REGULAR`, and a partial file starts from them. A material table of a theme starts from its preset, and a role from the preset it uses. Colors are `"#RRGGBB"` or `"#RRGGBBAA"` strings when 8 bits hold them exactly, and `[r, g, b, a]` arrays otherwise; both read back, and floats are written as short decimals. Unknown fields and roles are errors. `platform`, `idiom` and `button_order` are written as names such as `"macos"`, `"touch"` and `"primary_last"`; `typography` is not in theme files yet.
- A `toml` feature, which turns on `serde`, adds `Theme::from_toml`, `Theme::to_toml`, `Theme::load` and `Theme::save`. The default theme is an empty file.
- `Theme::to_rust_source` writes a Rust file with `pub fn theme() -> Theme` and, if given a material, `pub fn material() -> Material`, leaving out the defaults. `Theme::to_rust` and `Material::to_rust` return just the expression; a material is written on the preset it differs from least. A test compiles an exported file and checks that it builds the same theme.
- `Color::from_hex_str` and `Color::to_hex_string`.
- Glass Studio replaces the Material Lab of the showcase: a slider for the parameters of the lens, of each preset and of each role, the theme settings (accent, adaptive glass, contrast, transparency and motion, next to appearance and glass tint in the sidebar), a live preview on a set of real controls and on the rest of the window, and buttons that export `glass_theme.rs` and `glass-theme.toml`, copy the Rust to the clipboard and load the TOML file back. A `.toml` file dropped on the showcase loads as a theme.
- Glass in any shape. `GlassShape::ellipse` draws a true ellipse, `GlassShape::polygon`, `polygon_in`, `regular_polygon` and `star` closed polygons, convex or not, with rounded corners, and `GlassShape::path` and `segment` a pill along a line. `GlassShape::icon` gives glass the outline of any built in icon, and `GlassShape::mask` that of a `GlassMask`: a signed distance field made once from an alpha image (`Context::add_glass_mask`), an SVG path (`Context::add_glass_path`) or text (`Context::add_glass_text`). Every kind refracts, lights and casts its shadow along its own outline, and fuses with every other kind in the same `Glass`. `ShapeKind` is the new `GlassShape::kind` field. Polygon and path points go to the GPU in one buffer that is reused from frame to frame, the fields in one atlas texture.
- Glass Studio in the showcase has a shape picker for its lens: rounded rectangle, ellipse, star, hexagon, icon and text. `--capture` renders the lens in each shape.
- `GlassContainer` lays out glass shapes keyed by id as one surface: shapes closer than its spacing merge, a new shape splits off its neighbor and a removed one flows back in, and shapes move on springs. `Placed` gives each shape's rectangle and presence for content on top.
- `SplitView` with a sidebar and an inspector `SplitColumn` on glass, beside the content. Dividers resize a column within its range, rubber-band past the ends, close the column when dragged far past its smallest width, and take arrow keys; screen readers see them as splitters.
- `PageControl`: a row of dots for paged views, on a glass platter or plain. Click a dot, drag along the row to scrub, or use the arrow keys.
- Badges: `Button::badge` and `TabBar::badges` show a small red count, or a dot for an empty text, and screen readers read it as the value. `paint_badge` draws one anywhere.
- Concentric corners: `Corner::concentric(outer, padding)`, `Corner::inset`, and `Ui::concentric_corner`, which panels, cards, glass panels and split view columns set for their content. `Button::concentric` takes it.
- `Role::Toolbar`, `Role::Dialog` and `Role::Splitter` for screen readers.
- A Containers & Layout page in the showcase.
- rust-glass builds for `wasm32-unknown-unknown` and draws with WebGPU in the browser through `GlassRenderer`. `examples/web` is a page with glass panels, controls, a glass star and a tab bar over a moving backdrop, built with `examples/web/build.sh` and checked in headless Chromium.
- `Context::with_fonts` and `TextEngine::with_fonts` load font files before any text is shaped, for the browser, which has no system fonts. `TextEngine::add_font` makes a font the interface or monospace font when no font of that family is loaded.
- A `rust-glass-egui` crate: `EguiGlass` draws an egui frame through `egui_wgpu` into a texture and rust-glass glass over it, so glass bends and adapts to egui widgets. `wants_pointer` and `wants_keyboard` say which input belongs to the glass. A GPU test checks that glass changes the egui picture only inside its outline.
- `Context::wants_pointer` and `Context::wants_keyboard`, for hosts that share a window with another UI.
- An `image` feature: `Context::load_image` decodes PNG and JPEG bytes and `Context::load_image_file` reads a file, each returning an `ImageId`.
- A `persistence` feature: the `persist` module saves settings as JSON in the configuration folder of the platform (`load`, `save`, `config_dir`, files replaced in one step, defaults for missing or broken files), and `Options::remember_window` saves the size, place and maximized state of the window when the app ends and restores them at the next start. The showcase remembers its window, and `--quit-after SECONDS` closes it for automated runs.

### Changed
- Breaking: `alert` lays out its buttons in `Theme::button_order`. On Windows the primary button comes first, as in WinUI dialogs; on macOS and Linux it stays last, as in Apple's and GNOME's guidelines. The returned index still points into the list passed in, which runs from the cancel button to the primary one.
- Breaking: `Event` has a new variant, `Event::TouchDown`, and `Theme` new fields, so a struct literal without `..` needs them.
- A double click allows the same 6 points of movement as the start of a drag.
- Breaking: `Material::REGULAR` takes the look of iOS 27 bars and buttons, measured on screen recordings at 3x: no drop shadow, a crisp dark line along the outline that is darkest on the left and right edges (about a third as dark at the top and bottom, and kept over the rim on light glass), no shade under the top edge, and lighter dark glass (from 0.06 to 0.17 over black). `Material` has a new field, `edge_sides`, so a struct literal without `..` needs it. `CLEAR` and `THICK` keep their edges and shadows until they are checked against footage.
- Breaking: `Weight` has a new variant, `Weight::Heavy`.
- The README opens with the brand header, badges for crates.io, docs.rs, the license and the tests, links to the guide, API docs, roadmap and changelog, and a short section on what rust-glass does differently. The preview pictures and clips are rendered again from the current showcase.
- Thumbs and the tab bar blob change shape with their change of speed instead of their signed acceleration, so the shape is the mirror image whichever way they travel. Speeding up stretches them along their path, and a stop squeezes them narrow and tall as if they ran into a wall, at the left end as at the right. Before, a stop at the left end made them wide and flat.
- The filled part of a slider is empty with the thumb at the start and reaches the end of the track with the thumb at the end. It used to stop at the center of the thumb, short of both ends. Its start stays round as it grows from nothing.
- Every popup flows on `Liquid`. The glass of the control pinches into a small round drop, a little smaller than its short side and moved a little towards the menu, as in the iOS 27 footage. The drop swells round and stretches into the menu, and the menu rounds up, bulges and drains back into the control. While it flows the glass is a capsule, with round ends and straight sides, and it takes on its corners as it settles, so a long control such as the color well no longer turns into a wide oval. Before, the shape grew like a rectangle scaled from its corner. It now measures its content in the frame it opens, so it never turns towards a new shape halfway.
- A menu button or combo box on a glass card lifts its fill into the glass of its menu and takes it back as the menu lands, instead of fading the menu in over it.
- A context menu grows at the pointer from a small round drop.
- A `Liquid` shape that grows never gets wider than it is long on the way, unless it starts or ends that way. A menu about as tall as it is wide grows out of its drop as a circle; before, the volume ran ahead of the outline and it shot out into an oval almost three times as wide as tall.
- A press outside an open popup with the secondary button closes it too.
- Breaking: `context_menu`, `popup` and `popup_from` take the content as `FnMut` instead of `FnOnce`.
- The fill of a slider ends under the middle of the thumb, as on iOS, and only near the ends, once the edge of the lifted thumb passes the end of the track, does it ease to that end of the track. The track is 7 points shorter at each end, so the thumb runs past it as on iOS.
- A menu button, combo box and color well turn into their menu: the menu starts as the glass of the control, with its corners, and the color well's picker starts in its color. When the menu closes, its content blurs out, the glass flows back into the control with a small give, and the control's label comes back sharp on top of it. Before, the menu faded in over the control and the label snapped from blurred to sharp at the end.
- The content of a popup and of a window stays inside their rounded glass while they grow and shrink. It was cut by a plain rectangle, so for a few frames square corners of the content, such as the color pad of the picker, showed past the rounded glass.
- `Quality::Auto` leaves out the first 15 timed frames after the window was idle, while the GPU clocks up, and steps down after six slow frames in a row instead of three. Before, nearly every animation that started from rest stepped down partway through, which took away shadows, rainbow edges and the smooth blur filter for two seconds and changed the look of every edge during the motion.
- Breaking: `Corner` has a new variant, `Corner::Exact`, so a `match` on it needs an arm for it.
- The window host moved from `app.rs` to its own module. `App::window_created` exists only with the `winit` feature.
- Breaking: `Options` has a new field, `remember_window`, so a struct literal without `..` needs it.
- Breaking: `Theme` has a new field, `roles`, so a theme built field by field needs `..Theme::default()`.
- Built-in widgets ask the theme for the material of their role instead of reading `regular`, `clear`, `thick`, `lens`, `blob` and `blob_labels` directly. With no overrides they look the same as before, pixel for pixel in every showcase capture.
- `GlassShape` has a `kind` field and is `Clone` but no longer `Copy`, as polygons keep their points in an `Arc`. `GlassShape::new` makes the same rounded rectangles as before, and they draw exactly as fast.
- `WinitInput` and `cursor_icon` moved out of the window host and build on the web too; `run`, `Options` and `WindowIcon` exist only on native targets. The clipboard crate, the AccessKit adapter for winit and `pollster` are native only. Timing uses `web-time` in the browser.
- The showcase sidebar scrolls its pages when the window is too short for all of them.

### Fixed
- A control in a `SettingsRow` that sizes itself to the room it gets, such as a segmented control with a width, takes its full width from the first frame instead of staying squeezed.
- The title of a navigation bar no longer leaves blurred boxes over the list while it comes in or leaves. It blurred everything behind it in a rectangle; now only the letters are blurred.
- A popup no longer leaves the control without glass for a frame when it hands the glass back.
- A right click elsewhere on the target of an open context menu no longer moves the open menu there in one jump. The open menu closes where it is and a new one grows at the new place.

## [0.4.0] - 2026-11-28

### Added
- `Quality` and `Context::quality` set how far glass may be simplified to keep up. Windows start at `Quality::Auto`: after three large frames over 14 ms of GPU time the glass steps down, and it steps back up after 120 frames with plenty of room. `Reduced` drops glass shadows, so glass covers only its body; at 4K on Intel UHD Graphics that makes a page 12 percent faster and opening a menu or a sheet about a fifth faster. `Low` also drops rainbow edges, light spilled onto edges and the bicubic blur filter. `FrameStats::quality` is the step a frame was drawn with. `Headless` draws at `Quality::Full`.
- `Headless::set_half_resolution` and `RUST_GLASS_NO_HALF=1` draw large blurred glass at full size everywhere, for comparison.
- The showcase takes `--quality full|reduced|low` for its headless renders, its Material Lab shows the quality step when it is not full, and the frame budget counts the heap allocations of a frame drawn in full.
- Only the part of the window that changed is drawn again. Each frame is compared with the last on a grid of tiles, and glass keeps the backdrop it captured while nothing under it changed. A still page now costs about 0.4 ms of GPU time instead of 3.5 to 5 ms at 1770 x 1170, and the Feedback page with its spinner 1.5 ms instead of 3.8. `RUST_GLASS_FULL_REDRAW=1` turns it off. Partial frames match full redraws pixel for pixel in every page and gesture of the capture run.
- `Context::request_repaint_after` asks for a frame later and lets the window sleep until then. `Context::waker` returns a `Waker` that wakes the window from another thread.
- `Context::hidden` and `Ui::hidden` run UI code without showing it: text is shaped and state kept, but nothing is painted, reacts, takes focus or asks for frames. Use it to prepare a page before it is shown.
- `Sense::Press` clicks when the button goes down. `nav_list` selects with it, like a sidebar on macOS, and runs the frame again so content drawn before the list shows the new page at once.
- `FrameInfo::last` and `FrameInfo::peak` give the last frame unsmoothed and the slowest of the last two seconds. `FrameStats` has `gpu_ms_last` and `redrawn_px`.
- `RUST_GLASS_TRACE=file` writes every frame with its timings and the time from input to the frame on screen.
- `ScrollArea::content_width` centers a narrower column in a vertical area and keeps the bar at the edge. `ScrollArea::bar_inset` moves the bar.
- `Ui::with_max_width` centers a column of at most a given width. `Ui::scroll_wheel` registers a scroll area cut to the clip.
- `Context::set_retention` and `TextEngine::set_retention` set how long unused state and text stay cached.
- `Material::liquidity` sets how liquid glass feels in motion: how far thumbs and the tab bar blob stretch and how long they wobble. The Material Lab has a slider for it.
- Pressed glass lights up where the pointer touches it, spreading through the body and catching the rim nearby, as on iOS 27: `Glass::glow`, set by `PressEffect::apply` for buttons, toolbars, menus, steppers, checkboxes, color wells and the tab bar.
- `Ui::drag_source_id` takes an id as it is, so an item keeps its state when it moves from one list to another.
- `--motion DIR` in the showcase renders drops, presses and the album view frame by frame, and the `reference` tool takes `store` to replay a tab bar at the scale of the iOS 27 clips.
- Window options: `Options::visible`, `Options::icon`, `Options::title_bar_follows_theme`, `Options::title_bar_colors`. `Context::hide_window` and `Context::show_window`. `App::close_requested` and `App::window_created`, and `winit` is re-exported.
- `Spring::step_within`, `Spring2d::step_within` and `SpringRect::step_within` stop a spring once the rest of its motion stays within a precision in the units of the value. `Spring::PRECISION` is what `step` uses.
- `Headless::set_full_redraw` draws every frame in full, to time the whole window.
- A frame budget for the showcase: `--bench FILE` times every page drawn in full and counts the passes, captured pixels and frames until rest of nine interactions, and `--compare BASE HEAD` fails when HEAD is more than 15 percent worse. Each push to dev is compared with the commit before it on the macOS runner.

### Changed
- The inside of large blurred glass, such as sidebars, sheets and pages that blur as they appear, is shaded at half resolution and scaled up; the edge, where glass bends and catches the light, stays at full size. The picture is the same within one step of 8 bit color. At 4K on Intel UHD Graphics pages draw about 4 percent faster and the album and sheet transitions 5 to 11 percent.
- Breaking: `FrameStats` has a new field, `quality`, so it can only be built with `..Default::default()`.
- A frame allocates about a quarter less: the renderer keeps its lists from frame to frame, and widget state stored again for the same id is overwritten in place. A showcase page drawn in full now allocates about 330 times instead of about 450, nearly all of it inside wgpu.
- Springs stop once the rest of their motion stays within half a step of an 8 bit color, or a hundredth of a point for positions, instead of waiting for their speed to die out. Windows go idle sooner: a switch draws 61 frames after a click instead of 153, a tab bar tap 50 instead of 78, and buttons, menus, sheets, page changes and the album view 2 to 12 percent fewer.
- Glass blurred by more than about 3.3 pixels no longer copies the sharp scene before it reads it: the first level of its blur is filtered from the scene directly, since the shader never reads the sharp level for it. That covers panels, sheets and toolbars of the regular material. Captured pixels drop by about 70 percent on eight of the eleven showcase pages, and a page drawn in full takes about 5 percent less GPU time (Player 5.4 to 4.4 ms on Intel UHD Graphics at 1770 x 1170). The pictures are the same.
- The tab bar blob, refitted to iOS 27 footage in light and dark: with a wide refracting edge that pulls the content around it into a rainbow, no outline, a stretch as it lands and no wobble after. Held, it is 112 by 77 points, overhangs the bar by 7.5 points, stretches less and follows the pointer without overshooting the ends of the bar. It settles in under 0.4 s after a stop instead of about 1 s, and drops back into the selection faster after a tap.
- The selection of the tab bar at rest is a flat shade of the bar as on iOS 27: a little darker on light glass and much darker on dark glass, where it used to be lighter.
- The edge of glass reads as the surface curving away instead of a drawn line: the rim fades softly into the body, and a band along the edge turns slightly darker on light glass. On dark glass the band no longer lightens, and the soft part of the rim and the light spilled onto the edge are halved, so menus, sidebars and panels keep a fine rim without a glow along their edges.
- A dropped item flies on from where it was let go with the speed it had, stays lifted until it is over its place, then sets down. Its place stays empty until it lands, so the item is never seen twice or in place early.
- Widget state and the adaptive state of glass are dropped only after 1200 frames and five minutes without use, and shaped text after 240 frames and 30 seconds. Before, a window that drew all the time lost them within seconds, so a page you came back to paid its first frame again and lost its scroll position.
- Glass far apart is captured in separate rectangles instead of one that covers both, which halves the copied area on some pages.
- The glyph atlas grows to 4096 pixels before it is emptied, so a long animation of scaled text no longer re-rasterizes every visible glyph in one frame.
- A focused text field, a toast at rest and scroll bars waiting to fade no longer draw every frame. They ask for the frame they need.
- Text and icons wholly outside the clip are skipped before their glyphs are rasterized.
- `Headless::settle` also waits for frames asked for with `request_repaint_after`.

### Fixed
- A new line in a multi-line text field put the caret two lines down until the next character was typed: the empty last line was laid out twice.
- The selection of a segmented control at rest sat a pixel low at some display scales, leaving a hair of the track above it. Its inset is now a whole number of pixels, the same above and below.
- A click that changes what is shown without starting an animation is drawn at once. The window used to wait for the next input, so the album view of the showcase opened only when the pointer moved.
- A card dropped in the other list of the showcase lands from where it was let go instead of appearing in place.
- A scroll area shorter than its scroll bar no longer panics.
- Widgets inside hidden content no longer join the Tab order.

## [0.3.0] - 2026-11-26

### Added
- `Gauge::thickness`, `Gauge::label_size` and `Gauge::label_padding`. The label of a gauge shrinks until it fits inside the ring with the padding to spare, so a word like "Battery" no longer touches it.
- `ProgressBar::track` sets the color of the unfilled part.
- Drag sources lift onto their glass plate as soon as they are pressed, follow the pointer into the drag without a jump, and settle back into place when let go.
- `Vec2::abs`.
- Pages of the showcase come into focus as they appear, using `Painter::blur`.
- `Context::morph` moves an element from the view that showed it to the view that shows it now. In the showcase, album covers grow from the grid into a detail view and back.
- Scroll areas scroll to show a widget that gets focus from the keyboard or a screen reader.
- The items of a reorderable list move apart to make room for the dragged item, where a line used to mark the spot.
- `Painter::blur` blurs what is already painted in a rectangle, and `Material::blur` is the glass behind it.
- Menus, popups, alerts and sheets bring their content into focus as they form, instead of only fading it in.
- A mask added while another is active is combined with it. A segmented control or tab bar inside a scroll area now fades at its edge like everything else.
- `Context::remove_image` frees an image.
- API docs for every public item. Pushes to dev fail when the docs have warnings.

### Fixed
- A collapsing section no longer stalls one spacing short of closed and then jumps shut. Opening starts without a jump too.
- Menus, combo boxes and context menus fade out together with their shape. The glass no longer lingers over the button at a third of its strength and vanishes at the end, and a context menu no longer leaves a dot behind.
- The blur that brings popups, alerts and sheets into focus fades with them, instead of outlasting them and disappearing at once.
- Button labels no longer shake when a press is released. The release settles without a wobble, labels never shrink below their size at rest, and scaled text lands on the same pixel it rests on.
- An element that morphs between views follows its target when the target moves, settles as soon as it is in place, and the album cover's shadow sinks back as it lands.

### Changed
- The guide describes how drag sources lift on press and how a morph follows a target that moves. The README lists morphs and content blur, and points to the planned egui integration.
- The progress bar is a flat capsule in one color, 6 points high, without a gradient or gloss.
- The album view of the showcase opens faster, and morphs travel on slightly quicker springs.
- New preview pictures and clips of the rebuilt showcase, including the album view and the Lists page. The preview run writes the crop of each clip next to its frames.
- Breaking: each widget has its own module, such as `widgets::menu`, `widgets::dialog` and `widgets::toggle`. The old `bars`, `controls`, `overlay`, `gel` and `dnd` modules are gone. The prelude still exports every widget.
- Breaking: `Checkbox`, `Radio`, `ProgressBar`, `Gauge`, `Spinner`, `Image`, `Collapsing`, `ColorPicker`, `Stepper`, `SplitButton`, `TabBar` and `ComboBox` are created with `new` and builder methods instead of struct literals. `Row` is now `SettingsRow`.
- Breaking: renamed modules `anim` to `animation`, `geom` to `geometry`, `access` to `accessibility` and `icons` to `icon`.
- Breaking: renamed `Spring::x` and `Spring::v` to `value` and `velocity`, `Spring::at` to `Spring::new`, `Spring2` to `Spring2d`, `Context::animate2` to `animate_vec2` and `Context::tune` to `tuning`.
- Breaking: renamed `Context::ppp` to `pixels_per_point`, `Context::host` to `host_commands`, `HostCmd` to `HostCommand`, `Context::copy` to `copy_text`, `Context::adapt` to `backdrop` and its result `Adapted` to `Backdrop`.
- Breaking: renamed `Ui::max` to `max_rect`, `Ui::alloc` to `allocate`, `Ui::alloc_interact` to `allocate_response`, `Ui::text_with` to `styled_text` and `Response::tip` to `on_hover_text`.
- Breaking: renamed `Theme::frost` to `glass_tint`, `Material::frosts` to `glass_tint_response`, `Material::chroma` to `dispersion`, `Material::bleed` to `light_spill`, `Glass::lit` to `brightness`, `Corner::Round` to `Corner::Circular` and `Tuning::GEL` to `Tuning::PRESS`. The `knob` and `track` color setters of sliders and segmented controls are now `thumb_color` and `track_color`.
- Breaking: the colors of `Surface` end in `_color` (`text_color`, `secondary_color`, `fill_color`, `strong_fill_color` and so on), and `Surface::dark` is `darkness`. `Theme::text` and `Theme::background` are `text_color` and `background_color`.
- Breaking: renamed `Theme::body`, `caption` and `title` to `body_size`, `caption_size` and `title_size`, and `Theme::high_contrast` to `increase_contrast`.
- Breaking: renamed `Context::clear` to `clear_color`, `Context::ime` to `ime_area`, `Input::secondary` to `secondary_clicked`, `Input::double` to `double_clicked`, `Cursor::ResizeH` to `ResizeHorizontal` and `PressEffect::press` to `amount`.
- Breaking: `FrameStats::gpu_ms` is an `Option`. It is `None` where the GPU cannot measure time, such as the virtual machines of the macOS runners.
- Parameters of public functions have full names, such as `rect` and `color` instead of `r` and `c`.
- Shorter README and roadmap. The guide uses the new names and says which screen readers have been tried. Its examples compile again after the renames.
- Breaking: `Panel::flips` is now `Panel::adaptive`.
- `section` draws its title inside the card, so it stays readable over any wallpaper. Cards are a little more opaque.
- The showcase puts every group of widgets on a card with a title and a one line explanation, labels every control, and draws page titles on a soft shade. Debug timings moved from the sidebar to the Material Lab, and the Reference page left the showcase (the `reference` binary still replays the reference gestures).
- Breaking: the renderer, draw lists and glyph atlas are no longer public. `Context::center` is removed, use `ctx.screen.center()`.

## [0.2.0] - 2026-11-26

### Added
- Accessibility through AccessKit. Screen readers see every built in widget with its role, name, value and state, and can press buttons, flip switches, move sliders and steppers, pick tabs and segments and set the text of fields. The tree is built only while a screen reader listens. `Ui::access` describes your own widgets and `Context::access_label` names controls without text.
- Rows of a settings list give their title to the switch, slider or stepper at their end.
- Horizontal scrolling with `ScrollArea::horizontal()` and scrolling on both axes with `ScrollArea::both()`. The wheel goes to the innermost area that scrolls on its axis, so a row of cards inside a page leaves vertical scrolling to the page. Shift turns the wheel sideways.
- `ScrollArea::show_rows` lays out only the visible rows of a long list. A hundred thousand rows cost as much as ten.
- `ScrollArea::fade_sides`, `width`, `content_width`, and `scroll_offset` and `set_scroll_offset` to save and restore a position.
- Drag and drop: `Ui::drag_source` lifts its content onto a glass plate that follows the pointer, `Ui::drop_zone` accepts payloads of one type and lights up under them, `Ui::reorder` reorders a list by dragging. Escape cancels a drag.
- Undo and redo in text fields with Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y (Command on macOS). Typing undoes a word at a time.
- Input method composition shows underlined at the caret, and the candidate window opens next to it.
- `Ui::scope` and `Ui::scope_id` lay out a group of widgets as one, `Ui::reserve` sets a minimum size.
- Lists & Drag page in the showcase.
- Tests and headless renders on macOS and Linux for every push to dev.

### Changed
- The input method is enabled only while a text field has focus.
- `Context::scroll_area` routes wheel input per axis. `Context::scroll_area_axes` takes the axes an area scrolls on.

## [0.1.1] - 2026-11-25

### Changed
- Development moved to the dev branch. Merging it into main makes a release.

## [0.1.0] - 2026-11-25

First public release.

### Added
- Guide on how to build an app, also part of the API docs. Its examples are compiled by the tests.
- License: MIT or Apache-2.0, at your option.
- Published on crates.io. Later versions are released from pushes to main.
- Glass material with refraction, dispersion, variable blur, adaptive tint, rim light, inner glow and color carrying shadow. Presets: regular, clear, thick, lens.
- Renderer on wgpu where glass refracts everything drawn below it, including other glass.
- Immediate mode layout, input routing with layers, keyboard focus and spring animation.
- Components: buttons, slider, switch, segmented control, tab bar, text fields, menus, pickers, progress, toasts, alerts, sheets, windows, scroll area and more.
- Settings for frost, light and dark, reduced transparency, reduced motion and increased contrast.
- Showcase app with a live material editor, and headless capture with timings.
- Preview folder with pictures and three clips (tab bar, slider, + button), rendered with `--preview`.
- Tab bar selection lifts into a clear blob that stands proud of the bar, with rainbow caps. It gets milkier towards the tinted end of the transparency setting.
- Windows open centered and fit the monitor.
- Image mipmaps, so scaled down pictures stay smooth.

### Changed
- The light spot under the pointer is gone and the virtual light no longer follows the mouse. A press only brightens the surface evenly and slightly.
- Edges, rims and masks use a wider anti-aliasing profile, the strongly bent zone at the rim is supersampled, and resting controls sit on whole pixels.
- Thumbs change shape with acceleration instead of speed, fitted to the reference footage. Slider, switch and segment thumbs keep their area.
- The default transparency sits between ultra clear and tinted.
- Showcase pages form with a short transition.
- The tab bar blob is wider and flatter (104 by 72.4 points), squeezes as a whole with squarer shoulders, and follows a softer spring. Size, outline and motion are fitted to the reference clip.
- The caps of the blob taper along its corners and carry rainbows only there. The labels under it bend in a pass of their own.

### Fixed
- Sliders, switches and segmented controls stay in place while their window is dragged.
- The drops of a split button separate completely once open.
- Menus stay attached to a button that scrolls or moves.
- Springs no longer jump the last fraction of a point when they settle.

[Unreleased]: https://github.com/MasterKPG/rust-glass/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/MasterKPG/rust-glass/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/MasterKPG/rust-glass/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/MasterKPG/rust-glass/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/MasterKPG/rust-glass/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/MasterKPG/rust-glass/releases/tag/v0.1.0
