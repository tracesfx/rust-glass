# Guide

How to build an app with rust-glass. Every Rust block on this page is compiled by `cargo test`.

- [Set up a project](#set-up-a-project)
- [The app loop](#the-app-loop)
- [Put things on screen](#put-things-on-screen)
- [Layout](#layout)
- [Scrolling and long lists](#scrolling-and-long-lists)
- [Drag and drop](#drag-and-drop)
- [Widgets](#widgets)
- [Menus, dialogs and windows](#menus-dialogs-and-windows)
- [Images and wallpaper](#images-and-wallpaper)
- [Theme](#theme)
- [Materials](#materials)
- [Custom painting and your own widgets](#custom-painting-and-your-own-widgets)
- [Animation and repainting](#animation-and-repainting)
- [Keyboard, clipboard and links](#keyboard-clipboard-and-links)
- [Settings that outlive the app](#settings-that-outlive-the-app)
- [Accessibility](#accessibility)
- [Testing without a window](#testing-without-a-window)
- [Inside your own wgpu app](#inside-your-own-wgpu-app)
- [In the browser](#in-the-browser)
- [With egui](#with-egui)
- [Common problems](#common-problems)

## Set up a project

You need Rust 1.90 or newer and a GPU with Vulkan, DirectX 12 or Metal.

```bash
cargo new hello-glass
cd hello-glass
cargo add rust-glass
```

Replace `src/main.rs` with:

```rust,no_run
use rust_glass::prelude::*;

struct Hello {
    volume: f32,
    wifi: bool,
}

impl App for Hello {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        // Something colorful for the glass to bend.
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
    let options = Options { title: "Hello".into(), size: (640.0, 420.0), ..Default::default() };
    run(options, Hello { volume: 0.3, wifi: true })
}
```

Run it with `cargo run --release`. For debug builds, let Cargo optimize the dependencies. Loading the system fonts and shaping text is slow without it:

```toml
[profile.dev.package."*"]
opt-level = 3
```

## The app loop

Implement `App` for your state and pass it to `run`.

- `setup(&mut self, ctx)` runs once before the first frame. Upload images and change the theme here.
- `update(&mut self, ctx, info)` runs for every frame. It reads input, changes your state and describes the whole screen. When the size of something had to be guessed, it runs again for the same frame without input.
- `file_dropped(&mut self, ctx, path)` runs when a file is dropped on the window.
- `close_requested(&mut self, ctx)` runs when the user closes the window. Return `false` to keep running, for example after `ctx.hide_window()` for an app that lives in the tray. `ctx.show_window()` brings it back.
- `window_created(&mut self, window)` runs once with the `winit` window, for platform calls rust-glass does not make itself. The crate re-exports `winit`.

The API is immediate mode: widgets take a reference to your data, draw it, and return a `Response`. There are no widget objects to keep around and no callbacks.

```rust
use rust_glass::prelude::*;

fn counter(ui: &mut Ui, n: &mut i32) {
    ui.label(&format!("Count: {n}"));
    if ui.button("Add one").clicked() {
        *n += 1;
    }
}
```

The fields of `Options` are `title`, `size` and `min_size` in points, `vsync`, `low_power`, which prefers the integrated GPU on machines with two, `visible` (false starts the app hidden), `icon` for the window and task bar, and `title_bar_follows_theme` and `title_bar_colors` for the title bar on Windows.

`FrameInfo` holds timings of recent frames (`ui_ms`, `encode_ms`, `gpu`, `interval_ms`) in case you want to show them. These are smoothed, so one slow frame barely moves them. `info.last` has the last frame as measured and `info.peak` the slowest values of the last two seconds, which is what to look at for a hitch. `gpu.gpu_ms` is `None` where the GPU cannot measure time. `gpu.redrawn_px` tells how much of the window the last frame drew again.

Set the environment variable `RUST_GLASS_TRACE` to a file name to have every frame written there, with its timings and the time from input to the frame on screen:

```text
t=46.676 frame ui 0.21 encode 0.70 gpu 1.45 interval 16.6 ms, 3 passes, 486 kpx redrawn, 486 kpx captured, press to present 4.3 ms
```

All lengths are in points. `ctx.screen` is the window, `ctx.pixels_per_point` the number of pixels per point.

## Put things on screen

`ctx` is the window. A `Ui` is a region that hands out space to widgets. You get a `Ui` from one of these:

- `region(ctx, id, rect, |ui| ...)`: a part of the window without a surface of its own. Use it for page content.
- `Panel::new(id, rect).show(ctx, |ui| ...)`: a floating glass panel. Use it for sidebars and toolbars.
- `Window::new(title).show(ctx, |ui| ...)`: a glass window the user can drag and fold.
- `popup`, `modal`, `sheet` and `context_menu`, covered below.

`TabBar::new(..).show_at(ctx, id, center)` places a floating tab bar directly.

Layers are stacked by `Order`: background, content, bars, windows, modals, popups, toasts, tooltips. Within one order, the layer that was clicked last is on top.

Glass shows whatever is drawn below it, so put content in a region and float controls above it. A typical screen is a scrolling page with bars on top:

```rust
use rust_glass::prelude::*;

#[derive(Default)]
struct Mail {
    tab: usize,
    folder: usize,
}

impl App for Mail {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen = ctx.screen;
        let side = rect(14.0, 14.0, 220.0, screen.height() - 28.0);
        let main = Rect { min: vec2(side.max.x + 14.0, 0.0), max: screen.max };

        region(ctx, "page", main.shrink2(vec2(20.0, 0.0)), |ui| {
            // Content scrolls below the tab bar and ends above it.
            ScrollArea::new().insets(24.0, 110.0).show(ui, |ui| {
                ui.heading("Inbox");
                for i in 1..=30 {
                    ui.label(&format!("Message {i}"));
                    ui.separator();
                }
            });
        });

        Panel::new("side", side).show(ctx, |ui| {
            nav_list(ui, &mut self.folder, &[(Icon::Mail, "Inbox"), (Icon::Trash, "Trash")]);
        });

        let tabs = [(Icon::Mail, "Mail"), (Icon::Calendar, "Calendar"), (Icon::Search, "Search")];
        let center = vec2(main.center().x, screen.max.y - 60.0);
        TabBar::new(&mut self.tab, &tabs).show_at(ctx, Id::new("tabs"), center);
    }
}
```

A button placed on a glass panel draws as a plain fill, because glass on glass muddies both. For blocks of text or groups of controls inside a page, use `ui.card` instead of glass.

## Layout

A `Ui` places widgets from top to bottom. These change that:

```rust
use rust_glass::prelude::*;

fn layout(ui: &mut Ui) {
    // Side by side, centered vertically.
    ui.horizontal(|ui| {
        ui.button("One");
        ui.button("Two");
    });
    // A row in the middle, and one at the right edge.
    ui.horizontal_centered(|ui| ui.button("Middle"));
    ui.horizontal_right(|ui| ui.button("Right"));

    // Three columns of the same width.
    ui.grid(3, 16.0, |ui, column| {
        ui.label(&format!("Column {column}"));
    });

    // A column of fixed width inside a row.
    ui.horizontal(|ui| {
        ui.vertical(180.0, |ui| {
            ui.strong("Title");
            ui.secondary("Subtitle");
        });
        ui.button("Open");
    });

    ui.padded(vec2(20.0, 10.0), |ui| ui.label("Inset"));
    ui.card(|ui| ui.label("On a card"));
    section(ui, "Title", |ui| {
        ui.label("On a card under a title");
    });
    ui.space(12.0);
    ui.separator();

    // Gap between widgets, from here on in this region.
    ui.spacing = 6.0;
}
```

`ui.available_width()` and `ui.available_height()` tell how much room is left. `ui.in_rect(id, rect, |ui| ...)` ignores the flow and lays out in a rectangle you choose. `ui.align = Align::Center` centers the widgets of a vertical layout.

`ui.add_enabled(condition, |ui| ...)` dims everything inside and blocks input while the condition is false.

Most widgets get their identity from their position in the layout. If widgets come and go, give the changing part its own `in_rect` with a stable id, or the state of the widgets after it moves along (a running animation, keyboard focus, an open menu).

## Scrolling and long lists

`ScrollArea::new()` scrolls vertically, `ScrollArea::horizontal()` sideways and `ScrollArea::both()` on two axes. An area fills the remaining height unless you call `.height(h)`. Two scroll areas in one `Ui` need different ids.

```rust
use rust_glass::prelude::*;

fn scrolling(ui: &mut Ui, photos: &[String], rows: &[String]) {
    // A row of cards. Children sit side by side.
    ScrollArea::horizontal().id("photos").height(140.0).fade_sides(24.0, 24.0).show(ui, |ui| {
        for p in photos {
            ui.button(p);
        }
    });

    // A table wider and taller than the view.
    ScrollArea::both().id("table").height(300.0).content_width(1600.0).show(ui, |ui| {
        ui.label("Wide content");
    });

    // A long list: only the rows in view are laid out.
    ScrollArea::new().id("rows").height(400.0).show_rows(ui, 28.0, rows.len(), |ui, range| {
        for i in range {
            ui.label(&rows[i]);
        }
    });
}
```

The wheel scrolls the innermost area under the pointer that scrolls on that axis. A horizontal row inside a page leaves the vertical wheel to the page and takes sideways swipes. Shift with the wheel scrolls sideways.

`show_rows` takes the height of one row and the number of rows, and calls your closure with the range that is visible, plus one row on each side. Each row has to be exactly that tall. The cost of a frame then depends on the height of the view, not on the length of the list, so a hundred thousand rows scroll as smoothly as ten.

`.fade(top, bottom)` and `.fade_sides(left, right)` dissolve content at the edges, `.insets(top, bottom)` keeps room for floating bars, and `scroll_offset` and `set_scroll_offset` in `widgets::scroll` save and restore the position.

For a readable column in a wide window, give a vertical area the full width and `.content_width(w)`. The column is centered and the scroll bar stays at the edge of the window. `.bar_inset(d)` moves the bar away from the edge. Outside a scroll area, `ui.with_max_width(w, ...)` centers a column the same way.

A widget of your own that scrolls registers its rectangle with `ui.scroll_wheel(id, rect, x, y)`, which cuts it to the clip of the `Ui` and returns the wheel movement it receives.

## Drag and drop

`ui.drag_source(id, payload, |ui| ...)` makes its content draggable. A press lifts the content onto a glass plate and its place in the layout fades. Once the pointer moves a few points, the plate follows it. When the button is let go, the plate keeps the speed it had, flies on to the place of the item and sets down there; the item in the list stays hidden until it has landed. An item that can move from one list to another needs the same id in both, so it lands from where it was let go: give it one with `ui.drag_source_id(Id::new(key), payload, |ui| ...)`, which uses the id as it is. `ui.drop_zone::<P, _>(id, min_size, |ui| ...)` lights up while a payload of type `P` is over it and returns the payload in the frame it is dropped. Escape cancels a drag.

```rust
use rust_glass::prelude::*;

struct Board {
    todo: Vec<String>,
    done: Vec<String>,
}

fn board(ui: &mut Ui, b: &mut Board) {
    ui.horizontal(|ui| {
        ui.vertical(240.0, |ui| {
            for (i, task) in b.todo.iter().enumerate() {
                // The id must follow the item, not its position.
                ui.drag_source(("task", task.as_str()), i, |ui| {
                    ui.button(task);
                });
            }
        });
        let (_, dropped) = ui.drop_zone::<usize, _>("done", vec2(240.0, 200.0), |ui| {
            for task in &b.done {
                ui.label(task);
            }
        });
        if let Some(i) = dropped {
            b.done.push(b.todo.remove(i));
        }
    });
}

fn tasks(ui: &mut Ui, list: &mut Vec<String>) {
    // Drag items up and down to change the order. The others make room.
    ui.reorder("tasks", list, |ui, task| {
        ui.label(task);
    });
}
```

The payload can be any type that is `Clone` and `'static`. Zones only react to their own type, so a list of files and a list of colors on one screen do not mix. For your own drop targets, `ctx.dragged::<P>()`, `ctx.drag_over::<P>(rect)` and `ctx.take_drop::<P>(rect)` are the parts the zone is built from.

Files dropped on the window from outside arrive in `App::file_dropped`.

## Widgets

Most widgets have a short form on `Ui` and a builder with more options, added with `ui.add`.

```rust
use rust_glass::prelude::*;

#[derive(Default)]
struct Form {
    name: String,
    password: String,
    notes: String,
    query: String,
    volume: f32,
    steps: f32,
    size: f32,
    count: i32,
    wifi: bool,
    agree: bool,
    choice: usize,
    range: usize,
    quality: usize,
    tags: usize,
}

fn form(ui: &mut Ui, f: &mut Form, color: &mut Color) {
    // Text
    ui.heading("Heading");
    ui.subheading("Subheading");
    ui.label("Body text. Wraps at the width of the region.");
    ui.secondary("Less important");
    ui.caption("Small");

    // Buttons
    ui.horizontal(|ui| {
        ui.button("Regular");
        ui.prominent_button("Primary");
        ui.add(Button::new("Clear").clear());
        ui.add(Button::new("Plain").plain());
        ui.add(Button::new("Delete").icon(Icon::Trash).tinted(Color::RED));
        ui.add(Button::new("Large").large());
        ui.icon_button(Icon::Plus).on_hover_text(ui, "New item");
    });
    if let Some(i) = ButtonGroup::new(&[(Icon::Share, "Share"), (Icon::Copy, "Copy")]).show(ui) {
        println!("clicked {i}");
    }
    let drops = [(Icon::Camera, Color::ORANGE), (Icon::Photo, Color::GREEN)];
    if let Some(i) = SplitButton::new(Icon::Plus, &drops).show(ui) {
        println!("picked {i}");
    }

    // Values
    ui.slider(&mut f.volume, 0.0..=1.0);
    ui.add(Slider::new(&mut f.steps, 0.0..=8.0).step(1.0).width(300.0).tint(Color::PURPLE));
    ui.add(Stepper::new(&mut f.count, 0..=10));
    ui.add(DragValue::new(&mut f.size).range(0.0..=100.0).speed(0.5).suffix(" pt"));
    ui.color_picker(color);

    // Choices
    ui.toggle(&mut f.wifi, "Wi-Fi");
    ui.checkbox(&mut f.agree, "Agree");
    ui.radio(&mut f.choice, 0, "First");
    ui.radio(&mut f.choice, 1, "Second");
    ui.segmented(&mut f.range, &["Day", "Week", "Month"]);
    ui.add(Segmented::new(&mut f.tags, &["All", "Photos", "Links"]).fit());
    ComboBox::new(&mut f.quality, &["Low", "High"]).width(160.0).show(ui);

    // Text input
    ui.text_edit(&mut f.name, "Name");
    ui.search_field(&mut f.query, "Search");
    ui.add(TextEdit::new(&mut f.password).hint("Password").password());
    ui.add(TextEdit::new(&mut f.notes).hint("Notes").rows(4).width(400.0));

    // Status
    ui.progress(0.4);
    ui.add(ProgressBar::new(0.4).height(4.0).tint(Color::GREEN).track(Color::gray(0.8)));
    // The label shrinks until it fits inside the ring with the padding to spare.
    ui.add(Gauge::new(0.7, "Battery").size(80.0).thickness(8.0).label_padding(8.0));
    ui.spinner();

    // Grouping
    section(ui, "Network", |ui| {
        SettingsRow::new("Wi-Fi").icon(Icon::Wifi, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(&mut f.wifi));
        });
    });
    ui.collapsing("Details", |ui| {
        ui.label("Hidden until opened");
    });
    table(ui, &["Name", "Size"], &[vec!["readme".into(), "4 KB".into()]]);
}
```

A `Response` tells what happened: `clicked()`, `changed()`, `hovered()`, and fields such as `held`, `double_clicked`, `secondary_clicked`, `delta` and `rect`.

`Icon::ALL` lists the built in icons. They are vectors and stay sharp at any size.

## Bars

`NavigationBar` sits at the top of a screen with a round back button, buttons at the trailing edge and a title. Put a `LargeTitle` first in the scroll area below it and pass its rectangle on: the bar shows its own title once the large title has scrolled under the bar buttons, and a frosted scroll edge in the color of your content covers what scrolls beneath it. `Toolbar` puts round buttons, capsules and a search field along the bottom, each its own piece of glass. Both are measured on iOS 27 Mail. Draw them after the content. In a wide window, `Toolbar::max_width` keeps the row centered at the width you give. `Toolbar::search(&mut query)` turns the search item into a field that opens across the bar with a close button, as in iOS 27 Mail; while `BarResponse::searching` is true, show results instead of your content.

The fonts of large titles and bars come from `ctx.theme.typography`. Sizes follow iOS; choose the weights for your app, for example `ctx.theme.typography.large_title = TextStyle::new(34.0).weight(Weight::Bold)`. The defaults are a step heavier, as measured on a phone with Bold Text on.

```rust
use rust_glass::prelude::*;

const TRAILING: [BarItem<'static>; 2] = [BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)];
const TOOLS: [BarItem<'static>; 3] =
    [BarItem::Icon(Icon::Filter), BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];

fn inbox(ctx: &mut Context, screen: Rect) {
    let mut title = Rect::NOTHING;
    region(ctx, "inbox", screen, |ui| {
        // Content starts below the bar buttons and ends above the toolbar.
        ScrollArea::new().insets(16.0 + 44.0, 28.0 + 48.0 + 16.0).show(ui, |ui| {
            title = ui.add(LargeTitle::new("Inbox").subtitle("4 Unread")).rect;
            ui.label("First message");
        });
    });
    let bar = NavigationBar::new("inbox").back(true).title("Inbox").trailing(&TRAILING).large_title(title).show(ctx, screen);
    if bar.clicked == Some(0) {
        // Select was clicked.
    }
    let tools = Toolbar::new("inbox", &TOOLS).show(ctx, screen);
    if tools.clicked == Some(0) {
        // Filter.
    }
}
```

## Menus, dialogs and windows

`MenuButton` turns into its menu when clicked. Items do not close it on their own, so close it when one was chosen:

```rust
use rust_glass::prelude::*;

fn options(ui: &mut Ui, sort: &mut usize) {
    let mut close = false;
    let menu = MenuButton::new("Options").icon(Icon::Sliders).show(ui, |ui| {
        for (i, name) in ["Sort by name", "Sort by date"].iter().enumerate() {
            if ui.add(MenuItem::new(name).checked(*sort == i)).clicked() {
                *sort = i;
                close = true;
            }
        }
        ui.separator();
        close |= ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked();
    });
    if close {
        ui.ctx.set_popup(menu.id, false);
    }
}
```

The other overlays take a `&mut bool` that says whether they are open. Call them every frame, also while closed, so they can animate out:

```rust
use rust_glass::prelude::*;

#[derive(Default)]
struct Overlays {
    confirm: bool,
    details: bool,
    inspector: bool,
}

fn overlays(ctx: &mut Context, o: &mut Overlays) {
    // Listed from cancel to primary; the alert lays them out in the
    // platform's order.
    let buttons = ["Cancel", "Delete"];
    let picked = alert(ctx, Id::new("confirm"), &mut o.confirm, "Delete file?", "It is gone for good.", &buttons);
    if picked == Some(1) {
        ctx.toast(Some(Icon::Check), "Deleted");
    }

    // Rises from the bottom edge and can be flicked away.
    sheet(ctx, Id::new("details"), &mut o.details, 460.0, 320.0, |ui| {
        ui.heading("Details");
    });

    Window::new("Inspector").pos(vec2(300.0, 120.0)).width(260.0).open(&mut o.inspector).show(ctx, |ui| {
        ui.label("Drag me by the title. Double click to fold.");
    });
}
```

`modal` is an `alert` with your own content. Escape closes menus, alerts, modals and sheets.

`context_menu(ui.ctx, &response, width, |ui| ...)` opens a menu on a right click on the widget that returned `response`. It grows at the pointer out of a small drop and shrinks back into it. A right click elsewhere on the widget while it is open closes it where it is and opens a new one at the new place, so the content closure is an `FnMut` that may run twice in a frame while the old menu leaves. `response.on_hover_text(ui, "text")` shows a tooltip.

A control of your own can open a menu that grows out of its glass with `popup_from`. Pass `PopupFrom::Glass` with the shape, corners, material, darkness and press glow of the control: the glass first pinches into a small round drop, the drop swells round and stretches into the menu, and the menu flows back into the control when it closes, and its content stays inside its rounded shape. Skip painting the control's glass while `popup_shown(ctx, id)` is true, so there is only ever one piece of glass. `PopupFrom::Fill` lifts a control drawn as a fill, such as a button on a glass card, into the glass of the menu: fade the fill by `1.0 - popup_cover(ctx, id)`. `PopupFrom::Point` grows from a point.

Popups flow like a drop of liquid, fitted frame by frame to the menus of iOS 27. The press throws the glass out of the control, the volume pours in ahead of the outline so the drop first swells round, and it then stretches into the menu and pulls its short side back. On the way home the outline pulls in first, the side bulges, and the drop drains into the control and lands with a small give. The motion is `animation::Liquid`, with `Flow::GROW` and `Flow::SHRINK`; use it for glass of your own that changes shape. With `Theme::reduce_motion` it moves without bulges or overshoot.

## Images and wallpaper

`ctx.add_image(width, height, rgba)` uploads 8 bit RGBA pixels and returns an `ImageId`. Upload each image once, for example in `setup`, and free it with `ctx.remove_image(id)` when it is no longer needed. With the `image` feature, `ctx.load_image(&bytes)` decodes a PNG or JPEG and `ctx.load_image_file(path)` reads one from disk; both return an `ImageId` or an error that says what went wrong.

```rust
use rust_glass::prelude::*;

struct Gallery {
    photo: ImageId,
}

impl App for Gallery {
    fn setup(&mut self, ctx: &mut Context) {
        let (w, h) = (64, 64);
        let pixels = (0..w * h).flat_map(|i| [(i % w * 4) as u8, (i / w * 4) as u8, 160, 255]).collect();
        self.photo = ctx.add_image(w, h, pixels);
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        // Wallpaper. The scene is a bit larger than the window, so cover that too.
        let whole = rect(0.0, 0.0, 1.0, 1.0);
        let screen = ctx.screen.expand(64.0);
        ctx.background().image(screen, 0.0, self.photo, whole, Color::WHITE);

        region(ctx, "page", ctx.screen.shrink(40.0), |ui| {
            ui.image(self.photo, vec2(160.0, 160.0), 18.0);
        });
    }
}
```

## Theme

`ctx.theme` is a plain struct. Change it in `setup` or at any time in `update`.

```rust
use rust_glass::prelude::*;

fn configure(ctx: &mut Context) {
    ctx.theme.dark = true;
    ctx.theme.accent = Color::PINK;
    ctx.theme.glass_tint = 0.2;
    ctx.theme.body_size = 15.0;
}
```

| Field | Default | Meaning |
| --- | --- | --- |
| `dark` | `false` | Dark content. Small glass elements decide for themselves from what is behind them. |
| `accent` | `Color::BLUE` | Prominent buttons, links, focus rings. |
| `glass_tint` | `0.35` | 0 is the clearest glass, 1 is fully tinted. Also sets how clear the lifted lenses are. |
| `adaptive` | `true` | Small glass switches between light and dark with its backdrop. |
| `reduce_transparency` | `false` | Denser surfaces. |
| `reduce_motion` | `false` | No overshoot. |
| `increase_contrast` | `false` | Stronger edges. |
| `platform` | `Platform::current()` | Windows, macOS or Linux conventions. `set_platform` also sets `button_order`. |
| `idiom` | `Idiom::current()` | `Desktop` for a pointer, `Touch` for fingers: every control reacts within 44 points and any long press opens a context menu. |
| `button_order` | from the platform | `PrimaryFirst` on Windows, `PrimaryLast` on macOS and Linux. |
| `long_press` | `0.5` | Seconds a press is held before it opens a context menu. |
| `regular`, `clear`, `thick`, `lens`, `blob`, `blob_labels` | presets | Materials used by the widgets. |
| `control_height`, `spacing` | `36`, `10` | Sizes in points. |
| `body_size`, `caption_size`, `title_size` | `14`, `12`, `24` | Font sizes. |
| `roles` | empty | Materials for single surface roles, below. |

### Surface roles

Widgets do not read the preset fields directly. Each asks for the material of its role with `theme.material_for(role)`. A role uses one of the preset fields, unless `theme.roles` sets a material of its own. So a theme can give toolbars less blur than buttons, or sheets more than menus, without touching the other widgets.

| Role | Preset | Used by |
| --- | --- | --- |
| `Control` | `regular` | Buttons, fields, menu buttons, steppers, checkboxes, color wells |
| `ControlOverMedia` | `clear` | Clear buttons |
| `Bar` | `regular` | The tab bar |
| `Toolbar` | `regular` | Button groups and split buttons |
| `Sidebar`, `Panel`, `Card` | `thick` | `Panel` (with `.role(..)`), glass cards |
| `Menu`, `Tooltip` | `thick` | Popups, menus, combo boxes, tooltips |
| `Sheet`, `Dialog`, `Window`, `Toast` | `thick` | Sheets, alerts and modals, windows, toasts |
| `Lifted` | `regular` | The plate under a dragged item |
| `Lens` | `lens` | Lifted thumbs, the loupe of the color picker |
| `Selection`, `SelectionLabels` | `blob`, `blob_labels` | The lifted tab bar selection |

```rust
use rust_glass::prelude::*;

fn tune(ctx: &mut Context) {
    let toolbar = Material { blur: 3.0, ..ctx.theme.regular };
    ctx.theme.roles.set(SurfaceRole::Toolbar, toolbar);
    // Changing a preset changes every role that uses it and has no material of its own.
    ctx.theme.thick.blur = 14.0;
    assert_eq!(ctx.theme.material_for(SurfaceRole::Sheet).blur, 14.0);
}

// Your own glass asks for a role too.
fn sidebar(ctx: &mut Context, r: Rect) {
    Panel::new("sidebar", r).role(SurfaceRole::Sidebar).show(ctx, |ui| {
        ui.label("Library");
    });
}
```

### Theme files

With the `toml` feature, a theme reads from and writes to a TOML file, so one look can be shared by many apps. `cargo add rust-glass --features toml`.

```rust
use rust_glass::prelude::*;

#[cfg(feature = "toml")]
fn load_theme(ctx: &mut Context) -> Result<(), String> {
    ctx.theme = Theme::load("glass-theme.toml")?;
    ctx.theme.save("copy.toml")
}
```

A file names only what it changes. Everything else keeps its default, and a material table changes only the fields it names: `[thick]` starts from `Material::THICK`, and a role starts from the preset it uses. `to_toml` and `save` write only the values that differ from the defaults. Colors are hex strings, `"#RRGGBB"` or `"#RRGGBBAA"`, or `[r, g, b, a]` arrays from 0 to 1. A tint of `"#00000000"` means no tint. Misspelled fields and unknown roles are errors.

```toml
accent = "#FF2D6F"
glass_tint = 0.2

[thick]
blur = 14

[roles.toolbar]
blur = 3.0
tint = "#30B0C766"
```

The `serde` feature alone derives `Serialize` and `Deserialize` for `Theme`, `Material`, `Color`, `Corner`, `Vec2` and `Rect`, for other formats. Themes and materials there are written the same way: only what differs from `Theme::default()` and `Material::REGULAR`.

`theme.to_rust_source(Some(&material))` writes the same as a Rust file with `pub fn theme() -> Theme` and `pub fn material() -> Material`, leaving out the defaults. `theme.to_rust()` and `material.to_rust()` give just the expression.

A long press of a touch screen opens context menus with either idiom, as on Windows. To preview another platform, switch it in `setup`:

```rust
use rust_glass::prelude::*;

fn preview(ctx: &mut Context) {
    ctx.theme.set_platform(Platform::Windows);
    ctx.theme.idiom = Idiom::Touch;
}
```

Text uses the interface font of the platform. `ctx.text.add_font(bytes)` registers a font file, and `ctx.text.sans = "Family".into()` switches to it.

## Materials

A `Material` holds every parameter of the glass. Presets: `REGULAR` for controls and bars, `CLEAR` for controls over photos and video, `THICK` for menus and panels, `LENS` for lifted thumbs, `BLOB` for the tab bar selection.

Start from a preset and change what you need. The Glass Studio page of the showcase has a slider for every field, previews the result on real controls, and exports it as Rust or TOML.

```rust
use rust_glass::prelude::*;

const ICE: Material = Material { blur: 1.5, refraction: 30.0, depth: 22.0, ..Material::CLEAR };

fn toolbar(ctx: &mut Context) {
    let r = rect(40.0, 40.0, 300.0, 60.0);
    Panel::new("bar", r).corner(Corner::Capsule).material(ICE).adaptive().show(ctx, |ui| {
        ui.label("Over a photo");
    });

    // Colored glass. The alpha is the strength.
    let tint = Material::REGULAR.tinted(Color::TEAL.alpha(0.6));
    Panel::new("teal", rect(40.0, 120.0, 300.0, 60.0)).material(tint).show(ctx, |ui| {
        ui.label("Teal");
    });

    // Used by every widget whose role uses the regular preset from now on.
    ctx.theme.regular.dispersion = 0.2;
}
```

Parameters that change the look the most:

- `refraction` and `depth`: how far the edge bends light, and how wide the bent zone is.
- `dispersion`: color fringes, as a fraction of the bend.
- `blur`: blur radius of the backdrop.
- `light_range` and `dark_range`: the brightness range the backdrop is squeezed into. A narrow range near white keeps dark text legible over anything.
- `rim`, `dark_edge`, `inner_glow`: light on the edge.
- `shadow`, `shadow_radius`, `shadow_tint`: the shadow, and how much color it carries.
- `glass_tint_response`: how much the `glass_tint` setting applies. Set it to 0 for a lens that sits above its own label, or the label turns milky.
- `liquidity`: how liquid the glass feels in motion, from 0 (rigid) to 1. Thumbs read it from the `Lens` role, the tab bar from the `Selection` role. Liquid glass stretches more as it speeds up and slows down, and wobbles longer before it settles.

A press lights the glass where it touches, the way iOS does. Buttons get it through `PressEffect::apply`; for your own glass, set `glass.glow = Some((position, strength))` or call `.glow(position, strength)`.

`.adaptive()` lets a panel switch between light and dark with its backdrop. Keep that for small panels.

## Glass in any shape

Most glass is a rounded rectangle, but a `GlassShape` can take any outline. The glass bends, lights and shadows along that outline, and shapes of every kind in one `Glass` fuse with each other like drops:

- `GlassShape::new(rect, corner)`: a rounded rectangle, the cheapest kind.
- `GlassShape::ellipse(rect)`: a true ellipse.
- `GlassShape::polygon(&points, rounding)`: any closed polygon, convex or not, with rounded corners. `regular_polygon(rect, sides, rounding)` and `star(rect, arms, inner, rounding)` make the usual ones. `polygon_in(rect, points, rounding)` takes points in the unit square of `rect` in an `Arc`, so the shape moves and grows with `rect` and painting it allocates nothing.
- `GlassShape::path(&points, width)` and `segment(a, b, width)`: a pill along a line.
- `GlassShape::icon(rect, icon)`: any icon of the built in set. Filled ones such as `Icon::Heart` look best.
- `GlassShape::mask(rect, mask)`: a distance field made once from an alpha image (`ctx.add_glass_mask`), a vector path in SVG syntax (`ctx.add_glass_path`) or text (`ctx.add_glass_text`). Use it for logos and glass lettering. `mask.fit(rect)` keeps its aspect ratio.

```rust
use rust_glass::prelude::*;

#[derive(Default)]
struct Logo {
    word: Option<GlassMask>,
}

impl Logo {
    fn show(&mut self, ctx: &mut Context) {
        // Fields are made once and kept.
        let word = *self
            .word
            .get_or_insert_with(|| ctx.add_glass_text("Glass", &TextStyle::new(120.0).weight(Weight::Bold)));
        let r = rect(40.0, 40.0, 160.0, 160.0);
        let shapes = vec![
            GlassShape::star(r, 5, 0.5, 8.0),
            // Close enough to fuse with the star.
            GlassShape::ellipse(r.translate(vec2(150.0, 30.0)).shrink(20.0)),
            GlassShape::icon(r.translate(vec2(320.0, 0.0)), Icon::Heart),
        ];
        let mut glass = Glass::group(shapes, Material::CLEAR).fuse(24.0);
        ctx.prepare_glass(Id::new("logo"), &mut glass, false);
        let lettering = Glass::group(
            vec![GlassShape::mask(word.fit(rect(40.0, 230.0, 480.0, 140.0)), word)],
            Material::CLEAR,
        );
        let layer = ctx.layer(Id::new("logo"), Order::Content);
        let mut p = ctx.painter(layer, Rect::EVERYTHING);
        p.glass(&glass);
        p.glass(&lettering);
    }
}
```

Rounded rectangles cost what they always did. The other kinds cost a little more where they are drawn: a polygon about as much per corner as a rectangle, a mask one texture lookup. Their inside is never drawn at half resolution. A mask is computed on the CPU when it is made (a few milliseconds) and stays in memory for the life of the context, so make masks once, not every frame. The Glass Studio of the showcase has a shape picker for its lens.

## Custom painting and your own widgets

`ui.painter()` draws into the current region. A widget is a struct with a `ui` method:

```rust
use rust_glass::prelude::*;

struct Stars<'a> {
    rating: &'a mut usize,
}

impl Widget for Stars<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut r = ui.allocate_response(vec2(150.0, 30.0), Sense::Click);
        if r.clicked()
            && let Some(p) = r.pointer
        {
            *self.rating = (((p.x - r.rect.min.x) / 30.0) as usize + 1).min(5);
            r.changed = true;
        }
        let off = ui.surface.strong_fill_color();
        let mut p = ui.painter();
        for i in 0..5 {
            let center = vec2(r.rect.min.x + 15.0 + 30.0 * i as f32, r.rect.center().y);
            let color = if i < *self.rating { Color::YELLOW } else { off };
            p.icon(center, 24.0, Icon::Star, color);
        }
        r
    }
}

fn rate(ui: &mut Ui, rating: &mut usize) {
    if ui.add(Stars { rating }).changed() {
        ui.ctx.toast(None, format!("{rating} stars"));
    }
}
```

The painter has `fill`, `gradient`, `stroke`, `shadow`, `line`, `arc`, `image`, `icon`, `text`, `text_centered`, `glass` and `blur`. `blur` softens what is already painted in a rectangle, for content that comes into focus as it appears. `ui.surface` gives the text and fill colors that fit what the widget is drawn on.

For a glass element of your own, `ui.glass` measures the backdrop and returns the surface to pick the label color from:

```rust
use rust_glass::prelude::*;

fn badge(ui: &mut Ui, text: &str) {
    let layout = ui.layout_text(text, &TextStyle::new(13.0).weight(Weight::Semibold));
    let r = ui.allocate(layout.size + vec2(28.0, 14.0));
    let id = ui.next_id();
    let material = ui.ctx.theme.material_for(SurfaceRole::Control);
    let surface = ui.glass(id, r, Corner::Capsule, material, true);
    ui.painter().text_centered(r, &layout, surface.text_color(), 1.0);
}

// Two shapes in one element fuse like drops.
fn drops(ui: &mut Ui, gap: f32) {
    let r = ui.allocate(vec2(200.0, 60.0));
    let left = GlassShape::new(rect(r.min.x, r.min.y, 60.0, 60.0), Corner::Capsule);
    let right = GlassShape::new(rect(r.min.x + 60.0 + gap, r.min.y, 60.0, 60.0), Corner::Capsule);
    let mut glass = Glass::group(vec![left, right], ui.ctx.theme.material_for(SurfaceRole::Control)).fuse(20.0);
    let id = ui.next_id();
    ui.ctx.prepare_glass(id, &mut glass, true);
    ui.painter().glass(&glass);
}
```

`ctx.get`, `ctx.try_get` and `ctx.set` store small state for a widget under its id and type. State of a widget that is no longer drawn is dropped after a while, so keep anything that matters in your own struct.

## Animation and repainting

The window draws only when there is input or something asked for another frame. `ctx.animate` stores a spring under an id and asks for frames until it settles:

```rust
use rust_glass::prelude::*;

fn bar(ui: &mut Ui, open: bool) {
    let id = ui.make_id("bar");
    let width = ui.ctx.animate(id, if open { 240.0 } else { 80.0 }, Tuning::PRESS);
    let r = ui.allocate(vec2(240.0, 40.0));
    let r = Rect::from_min_size(r.min, vec2(width, r.height()));
    let accent = ui.ctx.theme.accent;
    ui.painter().fill(r, Corner::Capsule, accent);
}
```

Tunings: `SNAP` (no overshoot), `SMOOTH`, `PRESS` and `BOUNCY`, or `Tuning::new(response, damping)`, with the same meaning as a SwiftUI spring.

A spring stops, and the window goes idle, once the rest of its motion stays within `Spring::PRECISION` (0.002) of the target: half a step of an 8 bit color for opacity, a few thousandths of a pixel for a position in points. A spring you keep yourself whose units are larger, such as a speed in points per second, can stop sooner with `step_within`:

```rust
use rust_glass::prelude::*;

fn settle_speed(speed: &mut Spring, dt: f32) -> bool {
    // A tenth of a point per second makes no visible difference.
    speed.step_within(0.0, Tuning::SMOOTH, dt, 0.1)
}
```

`ctx.morph(key, view, rect)` moves an element from one view to another, such as a cover that grows from a grid into a detail page. Call it from whichever view draws the element, with the same key, and draw the element at the rectangle it returns. While the view stays the same the result is `rect`, so scrolling and layout changes follow at once. When the target moves during the trip, the element moves along with it. `ctx.is_morphing(key)` is true while the element is on its way, for example to draw it above the rest of the page.

Call `ctx.request_repaint()` in every frame while something else moves, such as a video. `ctx.dt` is the time since the last frame in seconds and `ctx.time` the time since start.

Something that changes now and then, such as a level meter, a clock or a blinking caret, asks for one frame later with `ctx.request_repaint_after(duration)`. The window sleeps until then. A background thread wakes the window with a `Waker`:

```rust
use rust_glass::prelude::*;
use std::time::Duration;

fn meter(ui: &mut Ui, level: f32) {
    ui.progress(level);
    // 25 readings a second, and no frames in between.
    ui.ctx.request_repaint_after(Duration::from_millis(40));
}

fn start_download(ctx: &Context) {
    let waker = ctx.waker();
    std::thread::spawn(move || {
        // ... the work ...
        if let Some(w) = waker {
            w.wake();
        }
    });
}
```

Only the part of the window that changed is drawn again. Glass keeps the backdrop it captured as long as nothing under it changed, so a meter that moves next to glass redraws the meter and the glass that sees it, not the window. `RUST_GLASS_FULL_REDRAW=1` draws every frame in full, for comparison.

Large blurred glass, such as a sidebar, a sheet or a page that blurs as it appears, draws its smooth inside at half resolution and scales it up. Only the edge, where the glass bends and catches the light, is drawn at full size. The picture stays the same within one step of 8 bit color. `RUST_GLASS_NO_HALF=1` turns it off.

On a GPU that cannot keep up, a window lowers the quality of its glass by itself, and raises it again once there is room. `ctx.quality` sets how far it may go:

```rust
use rust_glass::prelude::*;

fn configure(ctx: &mut Context) {
    // Never simplify, whatever the GPU.
    ctx.quality = Quality::Full;
}

fn status(ui: &mut Ui, info: &FrameInfo) {
    if info.gpu.quality != Quality::Full {
        ui.caption("Glass simplified to keep up");
    }
}
```

| Value | Meaning |
| --- | --- |
| `Auto` | The default for windows. Full quality, one step lower after six large frames in a row over `Quality::AUTO_BUDGET_MS` (14 ms) of GPU time, and back up after 120 frames with plenty of room. The first frames after the window was idle do not count, as the GPU is still clocking up. Needs a GPU that can time frames. |
| `Full` | Always full quality. `Headless` starts with it. |
| `Reduced` | Glass casts no shadow, so it covers only its body. On integrated GPUs glass costs by the pixels it covers, so this saves the most: about 12 percent of a 4K frame on Intel UHD Graphics, and a fifth of opening a menu or a sheet. |
| `Low` | Also no rainbow edges, no light spilled onto edges, and plain filtered blur. |

`info.gpu.quality` is the step a frame was drawn with.

Widgets that select, such as the rows of `nav_list`, react when the button goes down (`Sense::Press`), not when it is released. When input changes state that was already drawn earlier in the same frame, for example the page next to a sidebar drawn before it, call `ctx.request_relayout()`: the frame runs again before it is shown. `nav_list` does that for you.

To have a page ready before it is shown, draw it inside `ctx.hidden(...)` with the same ids as when it is shown. Text is shaped and widget state is kept, but nothing is painted, nothing reacts and nothing asks for frames:

```rust
use rust_glass::prelude::*;

fn settings_page(ui: &mut Ui) {
    ui.heading("Settings");
}

fn warm_up(ctx: &mut Context, area: Rect) {
    ctx.hidden(|ctx| region(ctx, "settings", area, settings_page));
}
```

The state of widgets that are not drawn is kept for five minutes and 1200 frames, whichever is later (`ctx.set_retention`). Shaped text is kept for 30 seconds and 240 frames (`ctx.text.set_retention`). A window that draws all the time therefore keeps a page it left a moment ago, scroll position included.

## Keyboard, clipboard and links

Tab and Shift+Tab move the focus, and scroll areas scroll to show the focused widget. Space and Enter press, arrow keys move sliders, segments and tabs.

```rust
use rust_glass::input::Key;
use rust_glass::prelude::*;

fn shortcuts(ctx: &mut Context, saved: &mut bool) {
    // Control on Windows and Linux, Command on macOS.
    if ctx.input.modifiers.command && ctx.input.take_key(Key::Char('s')) {
        *saved = true;
        ctx.toast(Some(Icon::Check), "Saved");
    }
}

fn links(ui: &mut Ui) {
    ui.hyperlink("Source code", "https://github.com/MasterKPG/rust-glass");
    if ui.button("Copy").clicked() {
        ui.ctx.copy_text("text for the clipboard");
    }
}

fn quit(ctx: &mut Context) {
    // Handled by the window after this frame.
    ctx.host_commands.push(rust_glass::context::HostCommand::Close);
}
```

`take_key` consumes the press, so a widget drawn later does not see it. `ctx.input` also has the pointer position, buttons, scroll and typed text.

Text fields undo with Ctrl+Z and redo with Ctrl+Shift+Z or Ctrl+Y (Command on macOS). Typing undoes a word at a time, while paste, cut and deleting a selection are steps of their own. When the app changes the text itself, the history of that field starts over.

Input methods for Chinese, Japanese, Korean and other scripts work in every text field. The text being composed shows underlined at the caret, and the candidate window of the system opens next to it.

## Settings that outlive the app

With the `persistence` feature, `rust_glass::persist` saves small values as JSON in the configuration folder of the platform (`%APPDATA%`, `~/Library/Application Support` or `~/.config`), under a folder named after your app:

```rust,ignore
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Settings { volume: f32, shuffle: bool }

let mut settings: Settings = persist::load("my-app", "settings"); // default if missing or broken
settings.volume = 0.8;
persist::save("my-app", "settings", &settings)?;
```

`#[serde(default)]` lets an older file without a new field still load. Files are replaced in one step, so a crash while saving keeps the old one. `Options { remember_window: Some("my-app".into()), .. }` makes the window of `run` save its size, place and maximized state when the app ends and start with them next time. A theme saves with `theme.save(path)` (the `toml` feature).

## Accessibility

Screen readers see every built in widget with its role, name, value and state, and can operate it: press buttons, flip switches, move sliders, pick tabs and segments, and set the text of fields. The tree goes to the platform through [AccessKit](https://accesskit.dev). It is built only while a screen reader listens, so an app without one pays nothing.

It has been checked with Windows UI Automation. VoiceOver on macOS and Orca on Linux have not been tried yet.

Widgets without text of their own, such as a slider, need a name:

```rust
use rust_glass::prelude::*;

fn volume(ui: &mut Ui, v: &mut f32) {
    let r = ui.slider(v, 0.0..=1.0);
    ui.ctx.access_label(r.id, "Volume");
}
```

`SettingsRow` names the controls at its end after its title, so a settings list needs nothing extra. Your own widgets describe themselves with `ui.access`, which returns `None` while no screen reader listens:

```rust
use rust_glass::accessibility::Role;
use rust_glass::prelude::*;

fn star(ui: &mut Ui, on: &mut bool) {
    let r = ui.allocate_response(vec2(28.0, 28.0), Sense::Click);
    if r.clicked {
        *on = !*on;
    }
    if let Some(n) = ui.access(r.id, Role::CheckBox, r.rect) {
        n.label("Favorite").toggled(*on);
    }
    ui.ctx.focusable(r.id);
    ui.painter().icon(r.rect.center(), 20.0, Icon::Star, Color::YELLOW.fade(if *on { 1.0 } else { 0.3 }));
}
```

A click from a screen reader arrives through `Response::clicked` like any other. Steps on sliders arrive as arrow keys. New text for a field arrives through `ctx.take_access_text(id)`, which `TextEdit` handles. In tests, `ctx.set_accessibility(true)` turns the tree on, `ctx.access_nodes()` lists what was described and `Event::Access` sends a request.

## Testing without a window

`Headless` runs an app with scripted input and fixed time steps, and returns pixels. It needs a GPU but no window:

```rust,no_run
use rust_glass::headless::Headless;
use rust_glass::input::Event;
use rust_glass::prelude::*;

fn screenshot(app: &mut impl App) -> Result<Vec<u8>, String> {
    let mut h = Headless::new(1280, 800, 1.0)?;
    app.setup(&mut h.ctx);
    h.settle(app, 2.0);
    h.step(app, 1.0 / 60.0, &[Event::PointerMoved(vec2(100.0, 100.0))]);
    h.step(app, 1.0 / 60.0, &[Event::PointerDown]);
    h.step(app, 1.0 / 60.0, &[Event::PointerUp]);
    h.settle(app, 2.0);
    Ok(h.pixels()) // RGBA, 1280 * 800 * 4 bytes
}
```

`h.set_full_redraw(true)` draws every frame in full, so `h.info.gpu` times the whole window rather than the part that changed. `Headless` draws at `Quality::Full`, so renders are the same on every machine; set `h.ctx.quality` to render another step, and `h.set_half_resolution(false)` to draw large blurred glass at full size everywhere.

For logic only, drive a `Context` with `begin_frame` and `end_frame`. That needs no GPU. [tests/interaction.rs](https://github.com/MasterKPG/rust-glass/blob/main/crates/rust-glass/tests/interaction.rs) does it for the built in widgets.

## Inside your own wgpu app

`run` opens a window and owns the event loop. A game, an editor or any app that already has a wgpu device draws rust-glass with `GlassRenderer` instead. It takes your device and queue, runs a frame of UI with the input you pass, and renders into a texture view you choose:

```rust,no_run
use rust_glass::prelude::*;
use rust_glass::{FrameInput, GlassRenderer, wgpu};

struct Overlay {
    glass: GlassRenderer,
    ctx: Context,
    scene: ImageId,
}

impl Overlay {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, scene: wgpu::TextureView) -> Self {
        let mut ctx = Context::new();
        // The app's own picture, for the glass to bend.
        let scene = ctx.add_texture(scene);
        Self { glass: GlassRenderer::new(device, queue, format), ctx, scene }
    }

    fn frame(&mut self, target: &wgpu::TextureView, size: (u32, u32), time: f64, events: &[rust_glass::input::Event]) {
        // Call this whenever you drew into the scene texture.
        self.ctx.texture_changed(self.scene);
        let scene = self.scene;
        self.glass.run_ui(&mut self.ctx, FrameInput::new(size, 1.0, time, events), |ctx, _| {
            let screen = ctx.screen.expand(64.0);
            ctx.background().image(screen, 0.0, scene, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
            Panel::new("hud", rect(20.0, 20.0, 240.0, 80.0)).show(ctx, |ui| {
                ui.heading("Score 120");
            });
        });
        self.glass.render(&mut self.ctx, target, size.0, size.1);
    }
}
```

What to know:

- Glass bends what was drawn below it in the same frame. Render your scene into a texture, add it with `ctx.add_texture(view)`, and draw it as the background. `ctx.replace_texture` swaps the view after a resize. Damage tracking cannot see inside your texture, so call `ctx.texture_changed(id)` after each change.
- The view must be a filterable float format without `Srgb`, and the target view too: rust-glass writes colors as stored. `format.remove_srgb_suffix()` gives the matching format.
- The render covers the whole target, and the work is submitted to your queue. Draw anything that goes over the UI after it.
- `WinitInput` turns winit window events into rust-glass events if you run winit yourself: `input.on_window_event(&event, window.scale_factor())` returns whether to redraw, `input.take_events()` gives the events of the next frame. Close, redraw and dropped files stay with you. `cursor_icon(ctx.cursor)` gives the cursor to set.
- After a frame, `glass.wants_frame(&mut ctx)` tells whether the UI animates, and `ctx.repaint_deadline()` when it wants a frame later. `ctx.host_commands` holds clipboard and link requests for you to carry out, and `ctx.set_waker(Waker::new(...))` decides what wakes your loop.
- With your own AccessKit adapter, send `ctx.access_update(title)` after each frame and turn requests into events with `accessibility::from_accesskit_event`.
- Without the window host, build with `default-features = false`. That leaves out winit, its AccessKit adapter and the clipboard crate.

[examples/embedded](https://github.com/MasterKPG/rust-glass/blob/main/examples/embedded/src/main.rs) is a whole app: its own window, event loop and animated shader, with glass panels and a tab bar over it. Run it with `cargo run --release -p embedded`.

## In the browser

rust-glass runs on `wasm32-unknown-unknown` with WebGPU, through `GlassRenderer`. The window host `run` is native only, so a web app sets up its canvas and GPU itself, as in the previous section, with these differences:

- Adapter and device come from `await`, not `pollster`: start the app with `wasm_bindgen_futures::spawn_local` and fill in the renderer when the device arrives.
- The browser has no system fonts. Make the context with `Context::with_fonts(vec![regular, bold])` with the bytes of your font files; text needs at least one font, and shaping text without one panics.
- With the default `winit` feature, `WinitInput` and `cursor_icon` work on a winit canvas as on the desktop. There is no clipboard crate on the web: `WinitInput::copy_text` does nothing and paste comes from the browser's paste event, which is yours to handle.
- Keep the `wgpu::Instance` as long as the device, and do not drop textures that a queued copy still reads: on WebGPU a dropped texture is destroyed at once.

[examples/web](https://github.com/MasterKPG/rust-glass/blob/main/examples/web/src/lib.rs) is a whole page: a canvas that fills the window, glass panels, a glass star and a tab bar over a moving backdrop. Build it with `examples/web/build.sh` (it needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` at the version in `Cargo.lock`), serve `examples/web` over HTTP and open it in a browser with WebGPU.

## With egui

The `rust-glass-egui` crate puts glass over an egui interface. egui draws in one pass and glass has to see what is below it, so `EguiGlass` draws egui into a texture first, through `egui_wgpu`, and rust-glass draws that texture as its backdrop with glass over it:

```rust,ignore
let mut eg = rust_glass_egui::EguiGlass::new(&device, &queue, format);
// Each frame, after running egui and tessellating its output:
eg.run(&device, FrameInput::new(size, ppp, time, &glass_events), |ctx, _| {
    TabBar::new(&mut tab, &tabs).show_at(ctx, Id::new("tabs"), center);
});
eg.render(&device, &queue, &paint_jobs, &textures_delta, ppp, &target_view, width, height);
```

Give rust-glass every event, and egui only pointer events while `eg.wants_pointer()` is `false`, so a click on glass does not reach the egui widget below it. egui-wgpu 0.37 uses wgpu 30, as rust-glass does; the two have to agree on the wgpu version. For now egui is always below the glass: glass widgets inside egui's layout, with egui content over glass, are the next step in the roadmap.

## Common problems

**The glass looks like a flat gray sheet.** There is nothing behind it. Put an image, a gradient or scrolling content below.

**Glass near the window border looks wrong.** The scene is larger than the window, so glass at the border has something to bend. Extend the wallpaper with `ctx.screen.expand(64.0)`.

**A menu stays open after a click on an item.** Close it with `ui.ctx.set_popup(menu.id, false)`.

**Two panels share their state.** Their ids are equal. Ids of panels, regions and overlays have to be unique in the window. Windows use their title.

**A dialog disappears without an animation.** It is called only while open. Call it every frame and let the `bool` decide.

**An animation stops halfway.** Nothing asks for the next frame. Use `ctx.animate` or call `ctx.request_repaint()`.

**The page shows the old selection for one frame after a click.** The page is drawn before the control that changed it. Call `ctx.request_relayout()` when the selection changes, or draw the control first.

**Something lingers on screen that should be gone.** Run with `RUST_GLASS_FULL_REDRAW=1`. If that fixes it, the part of the window drawn again missed it; please report it with the steps.

**Glass lost its shadow on a slow machine.** The window stepped down its quality to keep up. Set `ctx.quality = Quality::Full` to keep the full look at any frame rate.

**A screen reader reads a control without a name.** It has no text of its own. Name it with `ui.ctx.access_label(response.id, "Name")`.

**A dragged item jumps back to another one.** Its `drag_source` id comes from its position. Use something that belongs to the item, such as its name or key.

**`run` returns an error about the adapter or the surface.** The driver offers none of Vulkan, DirectX 12 and Metal, or the window cannot be drawn to. Update the GPU driver.
