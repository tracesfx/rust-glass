//! Bars at the edges of a screen: a navigation bar whose title takes over
//! from a large title as it scrolls away, and a toolbar of glass buttons and a
//! search field. Sizes and timing are measured on iOS 27 Mail at 3x.

use crate::accessibility::Role;
use crate::animation::Tuning;
use crate::color::Color;
use crate::context::{Context, Cursor, Id, Order, Response, Sense};
use crate::geometry::{Rect, Vec2, vec2};
use crate::icon::Icon;
use crate::input::Key;
use crate::material::{Corner, Glass};
use crate::paint::Feather;
use crate::theme::{Surface, SurfaceRole};
use crate::ui::{Ui, Widget};
use crate::widgets::press::PressEffect;
use crate::widgets::text_edit::TextEdit;

/// Height of the glass buttons in a navigation bar.
const NAV_ITEM: f32 = 44.0;
/// Space between the edge of the screen and the bar buttons.
const NAV_MARGIN: f32 = 16.0;
/// Space between two bar buttons.
const GAP: f32 = 11.0;
/// How far the scroll edge reaches below the bar buttons.
const EDGE_BELOW: f32 = 10.0;
/// Height of the glass in a toolbar.
const TOOL_ITEM: f32 = 48.0;
/// Space between the toolbar and the sides and bottom of the screen.
const TOOL_MARGIN: f32 = 28.0;
/// Most items a bar keeps a rectangle for.
const MAX_ITEMS: usize = 8;

/// What a bar button shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarItem<'a> {
    /// A round button with an icon.
    Icon(Icon),
    /// A capsule with a text label.
    Text(&'a str),
    /// A search field that takes the room the other items leave. It reports a
    /// click like a button; open your search when it does.
    Search(&'a str),
}

/// What happened in a bar this frame.
#[derive(Clone, Copy, Debug)]
pub struct BarResponse {
    /// The back button was clicked.
    pub back: bool,
    /// Index of the item that was clicked.
    pub clicked: Option<usize>,
    /// Bottom of the bar's scroll edge, or top of a toolbar. Content behind it
    /// is covered.
    pub edge: f32,
    /// The toolbar's search is open: show results in place of the content.
    pub searching: bool,
    rects: [Rect; MAX_ITEMS],
    count: usize,
}

impl BarResponse {
    fn new(edge: f32) -> Self {
        Self {
            back: false,
            clicked: None,
            edge,
            searching: false,
            rects: [Rect::NOTHING; MAX_ITEMS],
            count: 0,
        }
    }
    fn push(&mut self, rect: Rect) {
        if self.count < MAX_ITEMS {
            self.rects[self.count] = rect;
            self.count += 1;
        }
    }
    /// Rectangle of item `index`, in the order they were given. The back
    /// button is not counted.
    pub fn item(&self, index: usize) -> Option<Rect> {
        (index < self.count).then(|| self.rects[index])
    }
}

/// The large title at the top of a scrolling screen, with an optional line
/// below it. Put it first in the scroll area under a [`NavigationBar`] and
/// pass its rectangle to [`NavigationBar::large_title`], so the bar shows
/// the title once this one scrolls away.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ui: &mut Ui) {
/// let title = ui.add(LargeTitle::new("Inbox").subtitle("12 Unread"));
/// # }
/// ```
pub struct LargeTitle<'a> {
    title: &'a str,
    subtitle: Option<&'a str>,
}

impl<'a> LargeTitle<'a> {
    /// Height the title takes, from the bottom of the bar buttons to just
    /// above the first row of content.
    pub const HEIGHT: f32 = 88.0;

    /// Creates a large title.
    pub fn new(title: &'a str) -> Self {
        Self { title, subtitle: None }
    }
    /// Adds a smaller line in the secondary color below the title.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }
}

impl Widget for LargeTitle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        // The title's baseline 54 points below the bar buttons, and the line
        // below it 22 points lower. Fonts come from the theme's typography.
        let rect = ui.allocate(vec2(ui.available_width(), Self::HEIGHT));
        let fonts = ui.ctx.theme.typography;
        let title = ui.layout_text(self.title, &fonts.large_title);
        let color = ui.surface.text_color();
        ui.painter().text(vec2(rect.min.x, rect.min.y + 54.0 - title.baseline), &title, color);
        if let Some(subtitle) = self.subtitle {
            let line = ui.layout_text(subtitle, &fonts.large_subtitle);
            let color = ui.surface.secondary_color();
            ui.painter().text(vec2(rect.min.x, rect.min.y + 76.0 - line.baseline), &line, color);
        }
        let id = ui.next_id();
        if let Some(n) = ui.access(id, Role::Heading, rect) {
            n.label(self.title);
        }
        Response::idle(id, rect, ui.ctx.input.pointer)
    }
}

/// The bar at the top of a screen: a back button, buttons at the trailing
/// edge, and a title that appears once the large title below has scrolled
/// under the bar buttons. Content under the bar is covered by a scroll edge that
/// fades in as soon as something scrolls beneath it, frosted in the color of
/// the background and cut straight 10 points below the buttons.
///
/// Draw it after the content, so it sits on top.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ctx: &mut Context, screen: Rect, large_title: Rect) {
/// let bar = NavigationBar::new("inbox bar")
///     .back(true)
///     .title("Inbox")
///     .trailing(&[BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)])
///     .large_title(large_title)
///     .show(ctx, screen);
/// if bar.back {
///     // Go back.
/// }
/// # }
/// ```
pub struct NavigationBar<'a> {
    id: Id,
    back: bool,
    title: &'a str,
    subtitle: Option<&'a str>,
    trailing: &'a [BarItem<'a>],
    large_title: Option<Rect>,
    scrolled: bool,
    top_inset: f32,
    edge_color: Option<Color>,
    screen_corner: f32,
}

impl<'a> NavigationBar<'a> {
    /// Creates an empty bar.
    pub fn new(id: impl std::hash::Hash) -> Self {
        Self {
            id: Id::new(("navigation bar", Id::new(id).0)),
            back: false,
            title: "",
            subtitle: None,
            trailing: &[],
            large_title: None,
            scrolled: false,
            top_inset: NAV_MARGIN,
            edge_color: None,
            screen_corner: 0.0,
        }
    }
    /// Shows a round back button at the leading edge.
    pub fn back(mut self, on: bool) -> Self {
        self.back = on;
        self
    }
    /// Sets the title shown in the bar.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
    /// Adds a smaller line below the title.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }
    /// Sets the buttons at the trailing edge, from left to right.
    pub fn trailing(mut self, items: &'a [BarItem<'a>]) -> Self {
        self.trailing = items;
        self
    }
    /// Where the [`LargeTitle`] is this frame. The bar shows its own title
    /// and the scroll edge once the large title has gone under the bar
    /// buttons. Without a
    /// large title the bar title always shows.
    pub fn large_title(mut self, rect: Rect) -> Self {
        self.large_title = Some(rect);
        self
    }
    /// Tells the bar that content has scrolled under it, for screens without
    /// a large title.
    pub fn scrolled(mut self, scrolled: bool) -> Self {
        self.scrolled = scrolled;
        self
    }
    /// Space above the buttons. The default is 16; on a phone it is the
    /// height of the status bar.
    pub fn top_inset(mut self, inset: f32) -> Self {
        self.top_inset = inset;
        self
    }

    /// Sets the color of the scroll edge. Use the color behind your content;
    /// the default is the theme's background color.
    pub fn edge_color(mut self, color: Color) -> Self {
        self.edge_color = Some(color);
        self
    }

    /// Corner radius of the screen, so the scroll edge follows its rounded
    /// top corners. The default is 0.
    pub fn screen_corner(mut self, radius: f32) -> Self {
        self.screen_corner = radius;
        self
    }

    /// Shows the bar across the top of `screen`.
    pub fn show(self, ctx: &mut Context, screen: Rect) -> BarResponse {
        let id = self.id;
        let top = screen.min.y + self.top_inset;
        let edge = top + NAV_ITEM + EDGE_BELOW;
        let mut response = BarResponse::new(edge);
        let layer = ctx.layer(id, Order::Bar);

        // The scroll edge comes in when the large title has gone under it,
        // and the title follows it in. iOS 27 Mail at 60 fps: the edge takes
        // about 6 frames, the title blurs in over the next 10, its second
        // line a few frames behind.
        // Measured: the handover starts when the bottom of the large title,
        // where the first row begins, passes the bottom of the bar buttons.
        let under = match self.large_title {
            Some(r) => r.max.y <= top + NAV_ITEM,
            None => self.scrolled,
        };
        let cover = ctx.animate_bool(id.with("edge"), under, Tuning::new(0.12, 1.0));
        let title_on = match self.large_title {
            Some(_) => under && cover > 0.6,
            None => true,
        };
        let title = ctx.animate_bool(id.with("title"), title_on, Tuning::new(0.2, 1.0));
        let second = ctx.animate_bool(id.with("subtitle"), title_on && title > 0.4, Tuning::new(0.2, 1.0));

        let band = Rect { min: screen.min, max: vec2(screen.max.x, edge) };
        let background = self.edge_color.unwrap_or(ctx.theme.background_color());
        if cover > 0.001 {
            let mut p = ctx.painter(layer, screen);
            let mask = match self.screen_corner {
                r if r > 0.0 => p.add_mask(screen, r, false, Feather::default()),
                _ => 0,
            };
            // Content shows through about 6 percent at the top and 13 at the
            // edge, softened.
            p.with_mask(mask, |p| {
                p.blur(band, 0.0, 6.0 * cover);
                let (top, bottom) = (background.alpha(0.94 * cover), background.alpha(0.86 * cover));
                p.gradient(band, 0.0, top, bottom, vec2(0.0, 1.0));
            });
        }
        ctx.interact(id.with("block"), band, screen, layer, Sense::Hover);

        let mut x = screen.min.x + NAV_MARGIN;
        if self.back {
            let rect = Rect::from_min_size(vec2(x, top), Vec2::splat(NAV_ITEM));
            let (r, _) = bar_button(
                ctx,
                layer,
                id.with("back"),
                rect,
                BarItem::Icon(Icon::ChevronLeft),
                1.0,
                1.0,
                true,
            );
            response.back = r.clicked();
            x = rect.max.x + 12.0;
        }

        // Trailing items, laid out from the right edge.
        let label = ctx.theme.typography.bar_label;
        let mut right = screen.max.x - NAV_MARGIN;
        let mut rects = [Rect::NOTHING; MAX_ITEMS];
        for (i, item) in self.trailing.iter().enumerate().rev().take(MAX_ITEMS) {
            let width = match item {
                BarItem::Icon(_) => NAV_ITEM,
                BarItem::Text(t) | BarItem::Search(t) => ctx.text.layout(t, &label).size.x + 36.0,
            };
            rects[i] = Rect::from_min_size(vec2(right - width, top), vec2(width, NAV_ITEM));
            right -= width + GAP;
        }
        for (i, item) in self.trailing.iter().enumerate().take(MAX_ITEMS) {
            let (r, _) = bar_button(ctx, layer, id.with(("item", i)), rects[i], *item, 1.0, 1.0, true);
            if r.clicked() {
                response.clicked = Some(i);
            }
            response.push(rects[i]);
        }

        // The title, 17 point bold with its baseline a little above the
        // middle of the buttons, and a 12 point line below it.
        if title > 0.002 && !self.title.is_empty() {
            let center = top + NAV_ITEM * 0.5;
            // Room for the blur to spread above and below.
            let room = Rect { min: vec2(x - 12.0, top - 12.0), max: vec2(right, top + NAV_ITEM + 12.0) };
            let color = ctx.theme.text_color();
            let secondary = Surface::Content { dark: ctx.theme.dark }.secondary_color();
            let main = ctx.text.layout(self.title, &ctx.theme.typography.bar_title);
            let baseline = if self.subtitle.is_some() { center - 4.7 } else { center + 6.0 };
            let at = vec2(x, baseline - main.baseline);
            let mut p = ctx.painter(layer, room);
            p.opacity = title;
            p.text_blurred(at, &main, color, 6.0 * (1.0 - title));
            if let Some(line) = self.subtitle {
                let line = ctx.text.layout(line, &ctx.theme.typography.bar_subtitle);
                let at = vec2(x, baseline + 19.7 - line.baseline);
                let mut p = ctx.painter(layer, room);
                p.opacity = second;
                p.text_blurred(at, &line, secondary, 6.0 * (1.0 - second));
            }
        }
        response
    }
}

/// A row of glass at the bottom of a screen: round buttons, capsules and a
/// search field that takes the room left over. Each item is its own piece of
/// glass, 48 points tall, 28 points from the sides and bottom.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ctx: &mut Context, screen: Rect) {
/// let items = [BarItem::Icon(Icon::Filter), BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];
/// let bar = Toolbar::new("inbox tools", &items).show(ctx, screen);
/// if bar.clicked == Some(1) {
///     // Open the search.
/// }
/// # }
/// ```
pub struct Toolbar<'a> {
    id: Id,
    items: &'a [BarItem<'a>],
    max_width: f32,
    query: Option<&'a mut String>,
}

/// Whether a toolbar's search is open.
#[derive(Clone, Copy, Default)]
struct Search {
    open: bool,
    /// The field takes the keyboard focus in the next frame it is shown.
    focus: bool,
}

impl<'a> Toolbar<'a> {
    /// Creates a toolbar with `items`, from left to right.
    pub fn new(id: impl std::hash::Hash, items: &'a [BarItem<'a>]) -> Self {
        Self { id: Id::new(("toolbar", Id::new(id).0)), items, max_width: f32::INFINITY, query: None }
    }
    /// Keeps the row at most `width` points wide, centered, so a search
    /// field does not stretch across a wide window. The default has no limit.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }
    /// Makes the [`BarItem::Search`] item a working search field that edits
    /// `query`. A click opens it: the other items fade out, the field
    /// stretches across the bar and takes the keyboard, and a round close
    /// button appears at the end. The close button or Escape closes it and
    /// clears `query`. [`BarResponse::searching`] tells you to show results.
    pub fn search(mut self, query: &'a mut String) -> Self {
        self.query = Some(query);
        self
    }

    /// Shows the toolbar along the bottom of `screen`.
    pub fn show(self, ctx: &mut Context, screen: Rect) -> BarResponse {
        let id = self.id;
        let layer = ctx.layer(id, Order::Bar);
        let top = screen.max.y - TOOL_MARGIN - TOOL_ITEM;
        let mut response = BarResponse::new(top);
        let label = ctx.theme.typography.bar_label;
        let n = self.items.len().min(MAX_ITEMS);
        let mut widths = [0.0f32; MAX_ITEMS];
        let mut fixed = GAP * n.saturating_sub(1) as f32;
        let mut flexible = 0;
        for (i, item) in self.items.iter().take(n).enumerate() {
            widths[i] = match item {
                BarItem::Icon(_) => TOOL_ITEM,
                BarItem::Text(t) => ctx.text.layout(t, &label).size.x + 36.0,
                BarItem::Search(_) => {
                    flexible += 1;
                    0.0
                }
            };
            fixed += widths[i];
        }
        let span = (screen.width() - TOOL_MARGIN * 2.0).min(self.max_width);
        let room = (span - fixed).max(0.0);
        let left = screen.center().x - span * 0.5;

        // An open search takes the whole row but a round close button at
        // the end, as in iOS 27 Mail.
        let mut state: Search = ctx.get(id.with("search"));
        let searchable = self.query.is_some();
        if !searchable {
            state.open = false;
        }
        let mut closed = false;
        if state.open && ctx.input.take_key(Key::Escape) {
            state.open = false;
            closed = true;
        }
        let open = ctx.animate_bool(id.with("open"), state.open, Tuning::new(0.32, 0.86));
        let fade = ctx.animate_bool(id.with("fade"), state.open, Tuning::new(0.1, 1.0));
        let wide = Rect::from_min_size(vec2(left, top), vec2(span - TOOL_ITEM - GAP, TOOL_ITEM));

        let mut x = left;
        let mut field = None;
        for (i, item) in self.items.iter().take(n).enumerate() {
            let search = searchable && matches!(item, BarItem::Search(_));
            let width = if matches!(item, BarItem::Search(_)) { room / flexible as f32 } else { widths[i] };
            let rest = Rect::from_min_size(vec2(x, top), vec2(width, TOOL_ITEM));
            x += width + GAP;
            response.push(rest);
            let moving = open > 0.001 || fade > 0.001;
            let (rect, alpha) = match (search, moving) {
                (true, true) => (lerp_rect(rest, wide, open), 1.0),
                (false, true) => (rest, 1.0 - fade),
                _ => (rest, 1.0),
            };
            if alpha <= 0.001 {
                continue;
            }
            let hint = !(search && state.open);
            let scale = TOOL_ITEM / NAV_ITEM;
            let (r, surface) = bar_button(ctx, layer, id.with(("item", i)), rect, *item, scale, alpha, hint);
            if search && state.open {
                field = Some((rect, surface));
            }
            if r.clicked() && !state.open {
                response.clicked = Some(i);
                if search {
                    state = Search { open: true, focus: true };
                }
            }
        }

        if let Some(query) = self.query {
            if let Some((rect, surface)) = field {
                // The text sits where the hint was, up to the microphone.
                let room = Rect {
                    min: vec2(rect.min.x + 43.0, rect.min.y),
                    max: vec2(rect.max.x - 48.0, rect.max.y),
                };
                let height = ctx.theme.control_height;
                let room = Rect::from_center_size(room.center(), vec2(room.width().max(1.0), height));
                let hint = self.items.iter().find_map(|i| match i {
                    BarItem::Search(h) => Some(*h),
                    _ => None,
                });
                let mut ui = Ui::new(ctx, layer, id.with("field"), room);
                ui.surface = surface;
                let style = ui.ctx.theme.typography.search_hint;
                let edit = TextEdit::new(query)
                    .hint(hint.unwrap_or(""))
                    .frameless()
                    .style(style)
                    .width(room.width());
                let r = ui.add(edit);
                if state.focus {
                    ui.ctx.set_focus(Some(r.id));
                    state.focus = false;
                }
            }
            if open > 0.001 || state.open {
                let rect = Rect::from_min_size(vec2(left + span - TOOL_ITEM, top), Vec2::splat(TOOL_ITEM));
                let rect = Rect::from_center_size(rect.center(), rect.size() * (0.7 + 0.3 * open.min(1.0)));
                let close = BarItem::Icon(Icon::Close);
                let (r, _) =
                    bar_button(ctx, layer, id.with("close"), rect, close, TOOL_ITEM / NAV_ITEM, fade, true);
                if r.clicked() && state.open {
                    state.open = false;
                    closed = true;
                }
            }
            if closed {
                query.clear();
                ctx.set_focus(None);
            }
        }
        ctx.set(id.with("search"), state);
        response.searching = state.open;
        response
    }
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect { min: a.min.lerp(b.min, t), max: a.max.lerp(b.max, t) }
}

/// One piece of glass in a bar. `scale` grows the icons with the item,
/// `alpha` fades it, and `hint` draws the hint of a search field; leave it
/// out when a text field draws the text.
#[allow(clippy::too_many_arguments)]
fn bar_button(
    ctx: &mut Context,
    layer: usize,
    id: Id,
    rect: Rect,
    item: BarItem,
    scale: f32,
    alpha: f32,
    hint: bool,
) -> (Response, Surface) {
    let rect = rect.snap(ctx.pixels_per_point);
    let sense = if alpha > 0.5 { Sense::Click } else { Sense::Hover };
    let r = ctx.interact(id, rect, Rect::EVERYTHING, layer, sense);
    let name = match item {
        BarItem::Icon(icon) => icon.name(),
        BarItem::Text(t) | BarItem::Search(t) => t,
    };
    let role = if matches!(item, BarItem::Search(_)) { Role::TextInput } else { Role::Button };
    if let Some(n) = ctx.access_node(id, role, rect, layer) {
        n.label(name);
    }
    ctx.focusable(id);
    if r.hovered && alpha > 0.5 {
        ctx.cursor = Cursor::Pointer;
    }
    let press = PressEffect::update(ctx, &r, 1.0);
    let mut glass = Glass::new(press.rect, Corner::Capsule, ctx.theme.material_for(SurfaceRole::Toolbar));
    let backdrop = ctx.prepare_glass(id, &mut glass, true);
    press.apply(&mut glass);
    let surface = backdrop.surface();
    let (color, faint) = (surface.text_color(), surface.secondary_color());
    let c = press.rect.center();
    let k = press.scale;
    let mut p = ctx.painter(layer, Rect::EVERYTHING);
    p.opacity = alpha;
    p.glass(&glass);
    match item {
        BarItem::Icon(icon) => {
            let (size, stroke) = glyph(icon);
            p.icon_with_stroke(c, size * scale.min(1.0) * k, icon, color, stroke);
        }
        BarItem::Text(t) => {
            let text = ctx.text.layout(t, &ctx.theme.typography.bar_label);
            let mut p = ctx.painter(layer, Rect::EVERYTHING);
            p.opacity = alpha;
            p.text_centered(Rect::from_center_size(c, text.size), &text, color, k);
        }
        BarItem::Search(words) => {
            // Measured: the glass 23 points in from the left, the hint from
            // 43, the microphone 26 points in from the right.
            let left = press.rect.min.x;
            let (size, stroke) = glyph(Icon::Search);
            p.icon_with_stroke(vec2(left + 23.0, c.y), size * k, Icon::Search, color, stroke);
            let (size, stroke) = glyph(Icon::Mic);
            p.icon_with_stroke(vec2(press.rect.max.x - 26.0, c.y), size * k, Icon::Mic, color, stroke);
            if hint {
                let text = ctx.text.layout(words, &ctx.theme.typography.search_hint);
                let at = vec2(left + 43.0, c.y - text.size.y * 0.5);
                let mut p = ctx.painter(layer, Rect::EVERYTHING);
                p.opacity = alpha;
                p.text(at, &text, faint);
            }
        }
    }
    if ctx.shows_focus(id) {
        let ring = ctx.theme.accent.alpha(0.85 * alpha);
        ctx.painter(layer, Rect::EVERYTHING).stroke(rect.expand(3.5), Corner::Capsule, 2.5, ring);
    }
    (r, surface)
}

/// Size and line width of an icon in a bar. Bar icons are bold: lines about
/// 3 points wide, measured on iOS 27 Mail at 3x (the back chevron 20 points
/// tall, the ellipsis dots 5.3 points wide and 8.3 apart, the magnifier 17.3
/// points).
fn glyph(icon: Icon) -> (f32, f32) {
    match icon {
        Icon::ChevronLeft | Icon::ChevronRight => (27.4, 3.76),
        Icon::Ellipsis => (29.3, 2.64),
        Icon::Search => (21.6, 3.2),
        _ => (25.0, 2.9),
    }
}
