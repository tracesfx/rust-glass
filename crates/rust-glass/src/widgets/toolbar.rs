//! Toolbars: items grouped on pieces of glass, spacers and an overflow menu.

use crate::accessibility::Role;
use crate::animation::Tuning;
use crate::color::Color;
use crate::context::{Context, Cursor, Id, Order, Response, Sense};
use crate::geometry::{Rect, vec2};
use crate::icon::Icon;
use crate::input::Key;
use crate::material::Corner;
use crate::text::{TextStyle, Weight};
use crate::ui::Ui;
use crate::widgets::container::{GlassContainer, GlassShapes};
use crate::widgets::menu::MenuItem;
use crate::widgets::popup::{popup, tooltip};
use crate::widgets::press::PressEffect;

/// One item of a [`Toolbar`]: an icon, a text label, or both.
#[derive(Clone, Copy, Debug)]
pub struct ToolbarItem<'a> {
    icon: Option<Icon>,
    label: &'a str,
    show_label: bool,
    selected: bool,
    prominent: bool,
    enabled: bool,
    badge: Option<&'a str>,
}

impl<'a> ToolbarItem<'a> {
    /// An item that shows `icon`. The label is its tooltip, its name for
    /// screen readers and its row in the overflow menu.
    pub fn new(icon: Icon, label: &'a str) -> Self {
        Self { icon: Some(icon), label, show_label: false, selected: false, prominent: false, enabled: true, badge: None }
    }
    /// An item that shows only its label, such as "Done".
    pub fn text(label: &'a str) -> Self {
        Self { icon: None, show_label: true, ..Self::new(Icon::Ellipsis, label) }
    }
    /// Shows the label next to the icon.
    pub fn with_label(mut self) -> Self {
        self.show_label = true;
        self
    }
    /// Draws the item as switched on, for items that toggle a mode.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    /// Puts the item on glass in the accent color, for the main action. Its
    /// group is tinted as a whole, so give it a group of its own.
    pub fn prominent(mut self) -> Self {
        self.prominent = true;
        self
    }
    /// Dims the item and ignores clicks while `enabled` is false.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Shows a small red badge with `text`, such as a count, at the top
    /// right of the item. An empty text shows a dot.
    pub fn badge(mut self, text: &'a str) -> Self {
        self.badge = Some(text);
        self
    }
}

#[derive(Clone, Copy, Debug)]
enum Entry<'a> {
    Item(ToolbarItem<'a>),
    Fixed(f32),
    Flexible,
}

/// A bar of items on glass. Items next to each other share one piece of
/// glass. A fixed space splits them into separate pieces, and a flexible
/// space pushes the items after it to the end. Items that do not fit move,
/// from the end, into a menu behind a "More" button.
///
/// Groups are shapes of one [`GlassContainer`], so when an item moves into
/// the menu its piece of glass shrinks and the "More" button splits off it.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ui: &mut Ui, bold: &mut bool) {
/// let clicked = Toolbar::new()
///     .item(Icon::ChevronLeft, "Back")
///     .item(Icon::ChevronRight, "Forward")
///     .flexible_space()
///     .add(ToolbarItem::new(Icon::Pencil, "Bold").selected(*bold))
///     .item(Icon::Share, "Share")
///     .fixed_space()
///     .add(ToolbarItem::new(Icon::Check, "Done").prominent())
///     .show(ui);
/// if clicked == Some("Bold") {
///     *bold = !*bold;
/// }
/// # }
/// ```
#[derive(Clone, Debug, Default)]
pub struct Toolbar<'a> {
    entries: Vec<Entry<'a>>,
    id: Option<Id>,
    label: &'a str,
    height: Option<f32>,
    menu_width: f32,
}

/// Width of a fixed space between two pieces of glass, in points.
pub const TOOLBAR_FIXED_SPACE: f32 = 12.0;

impl<'a> Toolbar<'a> {
    /// Creates an empty toolbar.
    pub fn new() -> Self {
        Self { entries: Vec::new(), id: None, label: "Toolbar", height: None, menu_width: 220.0 }
    }
    /// Adds an item with an icon. Its label shows as a tooltip.
    pub fn item(self, icon: Icon, label: &'a str) -> Self {
        self.add(ToolbarItem::new(icon, label))
    }
    /// Adds an item with only a text label.
    pub fn text_item(self, label: &'a str) -> Self {
        self.add(ToolbarItem::text(label))
    }
    /// Adds an item. Labels must be unique within the toolbar.
    pub fn add(mut self, item: ToolbarItem<'a>) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }
    /// Ends the current piece of glass and leaves a gap of
    /// [`TOOLBAR_FIXED_SPACE`].
    pub fn fixed_space(self) -> Self {
        self.space(TOOLBAR_FIXED_SPACE)
    }
    /// Ends the current piece of glass and leaves a gap of `width` points.
    pub fn space(mut self, width: f32) -> Self {
        self.entries.push(Entry::Fixed(width.max(0.0)));
        self
    }
    /// Ends the current piece of glass and takes the width left over, shared
    /// with the other flexible spaces.
    pub fn flexible_space(mut self) -> Self {
        self.entries.push(Entry::Flexible);
        self
    }
    /// Gives the toolbar an id of its own. Toolbars added to a `Ui` get one
    /// from their position.
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
    /// Sets the name screen readers announce for the bar. The default is
    /// "Toolbar".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
    /// Sets the height. The default is the control height plus 8.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    /// Sets the width of the overflow menu. The default is 220.
    pub fn menu_width(mut self, width: f32) -> Self {
        self.menu_width = width;
        self
    }

    /// Adds the toolbar to `ui`, as wide as the space left if it has a
    /// flexible space, otherwise as wide as its items. Returns the label of
    /// the item that was clicked, in the bar or in its overflow menu.
    pub fn show(self, ui: &mut Ui) -> Option<&'a str> {
        let h = self.height.unwrap_or(ui.ctx.theme.control_height + 8.0);
        let avail = ui.available_width();
        let natural = self.natural_width(ui.ctx, h);
        let flexible = self.entries.iter().any(|e| matches!(e, Entry::Flexible));
        let w = if flexible { avail } else { natural.min(avail) };
        let rect = ui.allocate(vec2(w, h));
        let id = match self.id {
            Some(id) => id,
            None => ui.next_id(),
        };
        self.draw(ui, id, rect)
    }

    /// Shows the toolbar floating above the content, laid out along `rect`
    /// and centered on its height. Returns the label of the clicked item.
    pub fn show_at(self, ctx: &mut Context, id: Id, rect: Rect) -> Option<&'a str> {
        let id = Id::new(("toolbar", id.0));
        let layer = ctx.layer(id, Order::Bar);
        let mut ui = Ui::new(ctx, layer, id, rect);
        let h = self.height.unwrap_or(ui.ctx.theme.control_height + 8.0);
        let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), h));
        self.draw(&mut ui, id, bar)
    }

    fn item_width(&self, ctx: &mut Context, item: &ToolbarItem, h: f32) -> f32 {
        if !item.show_label {
            return h;
        }
        let tw = ctx.text.layout(item.label, &label_style(ctx)).size.x;
        let icon = if item.icon.is_some() { 25.0 } else { 0.0 };
        (tw + icon + 30.0).max(h)
    }

    fn natural_width(&self, ctx: &mut Context, h: f32) -> f32 {
        self.entries
            .iter()
            .map(|e| match e {
                Entry::Item(i) => self.item_width(ctx, i, h),
                Entry::Fixed(w) => *w,
                Entry::Flexible => TOOLBAR_FIXED_SPACE,
            })
            .sum()
    }

    fn draw(self, ui: &mut Ui, id: Id, rect: Rect) -> Option<&'a str> {
        let h = rect.height();
        let ctx = &mut *ui.ctx;
        // Hide items from the end until the rest and the "More" button fit.
        let widths: Vec<f32> = self
            .entries
            .iter()
            .map(|e| match e {
                Entry::Item(i) => self.item_width(ctx, i, h),
                Entry::Fixed(w) => *w,
                Entry::Flexible => 0.0,
            })
            .collect();
        let mut shown: Vec<bool> = vec![true; self.entries.len()];
        let gap_of = |e: &Entry| match e {
            Entry::Flexible => TOOLBAR_FIXED_SPACE,
            _ => 0.0,
        };
        let total = |shown: &[bool], more: bool| -> f32 {
            let mut w: f32 = 0.0;
            for (i, e) in self.entries.iter().enumerate() {
                if shown[i] {
                    w += widths[i] + gap_of(e);
                }
            }
            if more { w + TOOLBAR_FIXED_SPACE + h } else { w }
        };
        let mut overflow = false;
        if total(&shown, false) > rect.width() + 0.5 {
            overflow = true;
            for i in (0..self.entries.len()).rev() {
                if total(&shown, true) <= rect.width() + 0.5 {
                    break;
                }
                shown[i] = false;
            }
        }
        // Spacers next to hidden items, or at the end, are dropped too.
        let last_item = (0..self.entries.len()).rev().find(|i| shown[*i] && matches!(self.entries[*i], Entry::Item(_)));
        for (i, s) in shown.iter_mut().enumerate() {
            if !matches!(self.entries[i], Entry::Item(_)) && last_item.is_none_or(|l| i > l) {
                *s = false;
            }
        }
        let flex_count = self.entries.iter().enumerate().filter(|(i, e)| shown[*i] && matches!(e, Entry::Flexible)).count();
        let used = total(&shown, overflow)
            - self.entries.iter().enumerate().filter(|(i, e)| shown[*i] && matches!(e, Entry::Flexible)).count() as f32
                * TOOLBAR_FIXED_SPACE;
        let flex = if flex_count > 0 { ((rect.width() - used) / flex_count as f32).max(TOOLBAR_FIXED_SPACE) } else { 0.0 };

        // Cells and groups.
        struct Cell<'b> {
            item: ToolbarItem<'b>,
            rect: Rect,
            group: usize,
        }
        let mut cells: Vec<Cell> = Vec::new();
        let mut groups: Vec<(Rect, bool)> = Vec::new();
        let mut x = rect.min.x;
        let mut open_group = false;
        for (i, e) in self.entries.iter().enumerate() {
            if !shown[i] {
                continue;
            }
            match e {
                Entry::Item(item) => {
                    let r = Rect::from_min_size(vec2(x, rect.min.y), vec2(widths[i], h));
                    if !open_group {
                        groups.push((r, false));
                        open_group = true;
                    }
                    let g = groups.len() - 1;
                    groups[g].0 = groups[g].0.union(r);
                    groups[g].1 |= item.prominent;
                    cells.push(Cell { item: *item, rect: r, group: g });
                    x += widths[i];
                }
                Entry::Fixed(w) => {
                    x += w;
                    open_group = false;
                }
                Entry::Flexible => {
                    x += flex;
                    open_group = false;
                }
            }
        }
        let more_rect = overflow.then(|| Rect::from_min_size(vec2(rect.max.x - h, rect.min.y), vec2(h, h)));
        let hidden: Vec<ToolbarItem> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                Entry::Item(item) if !shown[i] => Some(*item),
                _ => None,
            })
            .collect();

        // Input.
        let layer = ui.layer;
        let mut clicked = None;
        let accent = ui.ctx.theme.accent;
        if let Some(n) = ui.access(id, Role::Toolbar, rect) {
            n.label(self.label);
        }
        let mut item_ids: Vec<Id> = Vec::with_capacity(cells.len() + 1);
        let mut responses: Vec<Response> = Vec::with_capacity(cells.len() + 1);
        for c in &cells {
            let iid = id.with(("item", c.item.label));
            let enabled = c.item.enabled && ui.enabled;
            let r = if enabled { ui.interact(iid, c.rect, Sense::Click) } else { ui.ctx.interact(iid, c.rect, ui.clip, layer, Sense::Hover) };
            if let Some(n) = ui.access(iid, Role::Button, c.rect) {
                n.label(c.item.label);
                n.disabled = !enabled;
                if c.item.selected {
                    n.selected(true);
                }
                if let Some(b) = c.item.badge {
                    n.value(b);
                }
            }
            if enabled {
                ui.ctx.focusable(iid);
                if r.hovered {
                    ui.ctx.cursor = Cursor::Pointer;
                }
            }
            if r.clicked && enabled {
                clicked = Some(c.item.label);
            }
            if r.hovered && !c.item.show_label {
                tooltip(ui.ctx, iid, c.rect, c.item.label);
            }
            item_ids.push(iid);
            responses.push(r);
        }
        let more_id = id.with("more");
        if let Some(mr) = more_rect {
            let r = ui.interact(more_id, mr, Sense::Click);
            ui.ctx.focusable(more_id);
            if r.hovered {
                ui.ctx.cursor = Cursor::Pointer;
            }
            if r.clicked && !ui.ctx.popup_open(more_id) {
                ui.ctx.set_popup(more_id, true);
            }
            let open = ui.ctx.popup_open(more_id);
            if let Some(n) = ui.access(more_id, Role::Button, mr) {
                n.label("More").expanded(open);
            }
            item_ids.push(more_id);
            responses.push(r);
        } else if ui.ctx.popup_open(more_id) {
            ui.ctx.set_popup(more_id, false);
        }
        // Left and right move the focus along the bar.
        if let Some(at) = responses.iter().position(|r| r.focused) {
            let n = responses.len();
            if ui.ctx.input.take_key(Key::Right) {
                ui.ctx.set_focus(Some(item_ids[(at + 1) % n]));
            } else if ui.ctx.input.take_key(Key::Left) {
                ui.ctx.set_focus(Some(item_ids[(at + n - 1) % n]));
            }
        }

        // Glass: one shape per group, keyed by its first item, plus the
        // "More" button.
        let mut shapes = GlassShapes::default();
        let group_key = |g: usize| cells.iter().find(|c| c.group == g).map_or("", |c| c.item.label);
        for (g, (r, prominent)) in groups.iter().enumerate() {
            if *prominent {
                shapes.add_tinted(("group", group_key(g)), *r, Corner::Capsule, tinted_color(accent));
            } else {
                shapes.add(("group", group_key(g)), *r, Corner::Capsule);
            }
        }
        if let Some(mr) = more_rect {
            shapes.add("more", mr, Corner::Capsule);
        }
        let presses: Vec<PressEffect> = responses
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let enabled = cells.get(i).is_none_or(|c| c.item.enabled) && ui.enabled;
                PressEffect::update(ui.ctx, r, if enabled { 1.0 } else { 0.0 })
            })
            .collect();
        let container = GlassContainer::new(id).spacing(TOOLBAR_FIXED_SPACE * 0.5);
        let (glass, keys, placed) = container.layout(ui.ctx, shapes);
        let on_glass = ui.surface.is_glass();
        let mut surface = ui.surface;
        let mut press: f32 = 0.0;
        if let Some(mut g) = glass {
            // A piece swells around the item pressed on it.
            for (i, p) in presses.iter().enumerate() {
                press = press.max(p.amount);
                if p.amount.abs() < 0.001 {
                    continue;
                }
                let key = match cells.get(i) {
                    Some(c) => Id::new(("group", group_key(c.group))),
                    None => Id::new("more"),
                };
                if let Some(k) = keys.iter().position(|k| *k == key) {
                    g.shapes[k].rect = g.shapes[k].rect.union(p.rect.shrink2(vec2(0.0, 1.0)));
                }
            }
            if on_glass {
                let fill = ui.surface.fill_color();
                let mut p = ui.painter();
                for s in &g.shapes {
                    p.fill(s.rect, s.corner, s.tint.unwrap_or(fill));
                }
            } else {
                let a = ui.ctx.prepare_glass(id, &mut g, true);
                surface = a.surface();
                g.brightness = 0.02 * press.max(0.0);
                g.glow = presses.iter().filter_map(|p| p.glow).max_by(|a, b| a.1.total_cmp(&b.1));
                ui.painter().glass(&g);
            }
        }

        // Content. Each item slides on its own spring when the layout
        // changes.
        let text = surface.text_color();
        let hl = surface.fill_color();
        let strong = surface.strong_fill_color();
        let style = label_style(ui.ctx);
        for (i, c) in cells.iter().enumerate() {
            let p = &presses[i];
            let target = c.rect.center().x;
            let cx = ui.ctx.animate(item_ids[i].with("x"), target, Tuning::new(0.42, 0.86));
            let offset = vec2(cx - target, 0.0);
            let r = p.rect.translate(offset);
            let prominent = groups[c.group].1;
            let enabled = c.item.enabled && ui.enabled;
            let presence = placed.get(("group", group_key(c.group))).map_or(1.0, |s| s.presence);
            let mut color = if prominent {
                Color::WHITE
            } else if c.item.selected {
                accent
            } else {
                text
            };
            if !enabled {
                color = color.fade(0.35);
            }
            color = color.fade(presence);
            let mut painter = ui.painter();
            if c.item.selected && !prominent {
                painter.fill(c.rect.translate(offset).shrink(4.0), Corner::Capsule, strong.fade(presence));
            }
            painter.fill(c.rect.translate(offset).shrink(4.0), Corner::Capsule, hl.fade(p.hover * 0.8 * presence));
            let k = p.scale;
            let layout = c.item.show_label.then(|| ui.ctx.text.layout(c.item.label, &style));
            let tw = layout.as_ref().map_or(0.0, |l| l.size.x);
            let iw = if c.item.icon.is_some() { 19.0 } else { 0.0 };
            let gap = if layout.is_some() && c.item.icon.is_some() { 6.0 } else { 0.0 };
            let mut x = r.center().x - (tw + iw + gap) * k * 0.5;
            let cy = r.center().y;
            let mut painter = ui.painter();
            if let Some(icon) = c.item.icon {
                painter.icon(vec2(x + iw * k * 0.5, cy), 19.0 * k, icon, color);
                x += (iw + gap) * k;
            }
            if let Some(l) = &layout {
                painter.text_centered(Rect::from_center_size(vec2(x + tw * k * 0.5, cy), l.size), l, color, k);
            }
            if let Some(b) = c.item.badge {
                let at = vec2(r.center().x + 11.0, r.min.y + 9.0);
                crate::widgets::badge::paint_badge(&mut ui.painter(), at, b, presence);
            }
            ui.focus_ring(item_ids[i], c.rect.shrink(2.0), Corner::Capsule);
        }
        if let Some(mr) = more_rect {
            let p = presses[cells.len()];
            let presence = placed.get("more").map_or(1.0, |s| s.presence);
            let r = placed.rect("more").unwrap_or(mr);
            let mut painter = ui.painter();
            painter.fill(mr.shrink(4.0), Corner::Capsule, hl.fade(p.hover * 0.8 * presence));
            painter.icon(r.center(), 19.0 * p.scale, Icon::Ellipsis, text.fade(presence));
            ui.focus_ring(more_id, mr.shrink(2.0), Corner::Capsule);
            let mut pick = None;
            popup(ui.ctx, more_id, mr, self.menu_width, |ui| {
                for item in &hidden {
                    let mut row = MenuItem::new(item.label).checked(item.selected);
                    if let Some(icon) = item.icon {
                        row = row.icon(icon);
                    }
                    let r = ui.add_enabled(item.enabled, |ui| ui.add(row));
                    if r.clicked {
                        pick = Some(item.label);
                    }
                }
            });
            if pick.is_some() {
                ui.ctx.set_popup(more_id, false);
                clicked = pick;
            }
        }
        clicked
    }
}

fn label_style(ctx: &Context) -> TextStyle {
    TextStyle::new(ctx.theme.body_size + 1.0).weight(Weight::Semibold)
}

fn tinted_color(accent: Color) -> Color {
    accent.alpha(0.86)
}
