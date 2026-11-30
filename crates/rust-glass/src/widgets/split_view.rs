//! Split views: a glass sidebar, the content and an optional inspector, with
//! dividers to resize them.

use std::hash::Hash;

use crate::accessibility::Role;
use crate::animation::{Spring, Tuning};
use crate::context::{Context, Cursor, Id, Order, Sense};
use crate::geometry::{Rect, smoothstep, vec2};
use crate::input::Key;
use crate::material::{Corner, Glass};
use crate::theme::SurfaceRole;
use crate::ui::Ui;
use crate::widgets::press::rubber_band;

/// A side column of a [`SplitView`]: whether it is open, and its width with
/// the range the user may drag it in. Keep it in your app state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitColumn {
    /// The column is shown. A closed column slides out on a spring.
    pub open: bool,
    /// Width of the column, in points.
    pub width: f32,
    /// Smallest width the divider can be dragged to.
    pub min: f32,
    /// Largest width the divider can be dragged to.
    pub max: f32,
    /// Dragging the divider well past the smallest width closes the column.
    pub collapsible: bool,
}

impl SplitColumn {
    /// An open column of `width` points that can be dragged between three
    /// quarters and one and a half of that.
    pub fn new(width: f32) -> Self {
        Self { open: true, width, min: width * 0.75, max: width * 1.5, collapsible: true }
    }
    /// Sets the range the divider can be dragged in.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min.min(max);
        self.max = max.max(min);
        self.width = self.width.clamp(self.min, self.max);
        self
    }
    /// Starts closed.
    pub fn closed(mut self) -> Self {
        self.open = false;
        self
    }
    /// Keeps the column open when the divider is dragged past its smallest
    /// width.
    pub fn not_collapsible(mut self) -> Self {
        self.collapsible = false;
        self
    }
    /// Opens the column if it is closed, and closes it if it is open.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }
}

/// A part of a [`SplitView`], passed to its closure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pane {
    /// The glass column at the left.
    Sidebar,
    /// The content in the middle.
    Content,
    /// The glass column at the right.
    Inspector,
}

/// Corner radius of the sidebar and inspector glass, in points.
pub const SPLIT_RADIUS: f32 = 26.0;

/// A sidebar column, the content and an optional inspector column. The side
/// columns float on glass, inset from the edge, and the content fills the
/// space between them. Drag a divider to resize its column; drag it well past
/// the smallest width to close the column. Opening and closing slides the
/// column on a spring and the content follows.
///
/// ```
/// # use rust_glass::prelude::*;
/// # struct App { sidebar: SplitColumn, inspector: SplitColumn, folder: usize }
/// # fn f(ctx: &mut Context, app: &mut App) {
/// let area = ctx.screen;
/// SplitView::new("main")
///     .sidebar(&mut app.sidebar)
///     .inspector(&mut app.inspector)
///     .show(ctx, area, |ui, pane| match pane {
///         Pane::Sidebar => {
///             nav_list(ui, &mut app.folder, &[(Icon::Mail, "Inbox"), (Icon::Trash, "Trash")]);
///         }
///         Pane::Content => {
///             ui.heading("Inbox");
///         }
///         Pane::Inspector => {
///             ui.strong("Info");
///         }
///     });
/// # }
/// ```
pub struct SplitView<'a> {
    id: Id,
    sidebar: Option<&'a mut SplitColumn>,
    inspector: Option<&'a mut SplitColumn>,
    margin: f32,
    padding: f32,
}

impl<'a> SplitView<'a> {
    /// Creates a split view with only a content pane.
    pub fn new(id: impl Hash) -> Self {
        Self {
            id: Id::new(("split view", Id::new(id).0)),
            sidebar: None,
            inspector: None,
            margin: 10.0,
            padding: 12.0,
        }
    }
    /// Adds a sidebar at the left.
    pub fn sidebar(mut self, column: &'a mut SplitColumn) -> Self {
        self.sidebar = Some(column);
        self
    }
    /// Adds an inspector at the right.
    pub fn inspector(mut self, column: &'a mut SplitColumn) -> Self {
        self.inspector = Some(column);
        self
    }
    /// Sets the gap between the edge of the view and the glass columns. The
    /// default is 10.
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = margin;
        self
    }
    /// Sets the space between the edge of a glass column and its content.
    /// The default is 12.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Lays out the panes in `rect` and draws each with `f`. The content is
    /// drawn first, on a content layer, and the glass columns over it, on
    /// layers of their own above the content.
    pub fn show(self, ctx: &mut Context, rect: Rect, f: impl FnMut(&mut Ui, Pane)) {
        self.run(ctx, rect, None, f);
    }

    /// Like [`Self::show`], but draws everything on the layer of `ui` and
    /// inside its clip, for a split view that is part of a page or a window.
    pub fn show_in(self, ui: &mut Ui, rect: Rect, f: impl FnMut(&mut Ui, Pane)) {
        let place = (ui.layer, ui.clip);
        self.run(ui.ctx, rect, Some(place), f);
    }

    fn run(
        self,
        ctx: &mut Context,
        rect: Rect,
        place: Option<(usize, Rect)>,
        mut f: impl FnMut(&mut Ui, Pane),
    ) {
        let id = self.id;
        let m = self.margin;
        let mut side = self.sidebar.map(|c| Column::step(ctx, id.with("sidebar"), c));
        let mut insp = self.inspector.map(|c| Column::step(ctx, id.with("inspector"), c));
        // A shown column takes its width and a margin on either side.
        let left = side.as_ref().map_or(0.0, |c| (c.width + m * 2.0) * c.shown);
        let right = insp.as_ref().map_or(0.0, |c| (c.width + m * 2.0) * c.shown);
        let content =
            Rect { min: vec2(rect.min.x + left, rect.min.y), max: vec2(rect.max.x - right, rect.max.y) };

        let cid = id.with("content");
        let (layer, clip) = match place {
            Some(p) => p,
            None => (ctx.layer(cid, Order::Content), Rect::EVERYTHING),
        };
        let mut ui = Ui::new(ctx, layer, cid, content);
        ui.clip = content.intersect(clip);
        f(&mut ui, Pane::Content);

        let inner = rect.shrink(m);
        if let Some(c) = side.as_mut() {
            let x = inner.min.x - (c.width + m * 2.0) * (1.0 - c.shown);
            let glass = Rect::from_min_size(vec2(x, inner.min.y), vec2(c.width, inner.height()));
            c.draw(ctx, place, glass, self.padding, Pane::Sidebar, &mut f);
        }
        if let Some(c) = insp.as_mut() {
            let x = inner.max.x - c.width + (c.width + m * 2.0) * (1.0 - c.shown);
            let glass = Rect::from_min_size(vec2(x, inner.min.y), vec2(c.width, inner.height()));
            c.draw(ctx, place, glass, self.padding, Pane::Inspector, &mut f);
        }
    }
}

/// A side column while it is drawn.
struct Column<'c> {
    id: Id,
    col: &'c mut SplitColumn,
    /// Width shown now, which follows the drag and springs back into range.
    width: f32,
    /// How far the column is shown, from 0 to 1.
    shown: f32,
}

#[derive(Clone, Copy, Default)]
struct Drag {
    width: Spring,
    start: f32,
}

impl<'c> Column<'c> {
    fn step(ctx: &mut Context, id: Id, col: &'c mut SplitColumn) -> Self {
        col.width = col.width.clamp(col.min, col.max.max(col.min));
        let shown = ctx.animate_bool(id.with("shown"), col.open, Tuning::new(0.42, 0.88)).clamp(0.0, 1.2);
        let mut d: Drag = ctx.get(id.with("drag"));
        // While the divider is dragged it sets the width itself.
        if !ctx.is_active(id.with("divider"))
            && d.width.step(col.width, ctx.tuning(Tuning::new(0.34, 0.80)), ctx.dt)
        {
            ctx.request_repaint();
        }
        ctx.set(id.with("drag"), d);
        Self { id, col, width: d.width.value.max(1.0), shown }
    }

    fn draw(
        &mut self,
        ctx: &mut Context,
        place: Option<(usize, Rect)>,
        glass: Rect,
        padding: f32,
        pane: Pane,
        f: &mut impl FnMut(&mut Ui, Pane),
    ) {
        if self.shown <= 0.002 && !self.col.open {
            return;
        }
        let (layer, clip) = match place {
            Some(p) => p,
            None => (ctx.layer(self.id, Order::Bar), Rect::EVERYTHING),
        };
        let glass = glass.snap(ctx.pixels_per_point);
        ctx.interact(self.id.with("block"), glass, clip, layer, Sense::Hover);
        let presence = smoothstep(0.0, 0.6, self.shown);
        let mut g =
            Glass::new(glass, Corner::Radius(SPLIT_RADIUS), ctx.theme.material_for(SurfaceRole::Sidebar))
                .presence(presence);
        let a = ctx.prepare_glass(self.id, &mut g, false);
        ctx.painter(layer, clip).glass(&g);
        let mut ui = Ui::new(ctx, layer, self.id, glass.shrink(padding));
        ui.clip = glass.intersect(clip);
        ui.surface = a.surface();
        ui.opacity = smoothstep(0.3, 1.0, self.shown);
        ui.concentric = Some(Corner::concentric(SPLIT_RADIUS, padding));
        f(&mut ui, pane);
        self.divider(ctx, layer, clip, glass, pane == Pane::Inspector);
    }

    /// The divider on the inner edge of the glass.
    fn divider(&mut self, ctx: &mut Context, layer: usize, clip: Rect, glass: Rect, flipped: bool) {
        let hid = self.id.with("divider");
        let edge = if flipped { glass.min.x } else { glass.max.x };
        let hit = Rect::from_min_size(
            vec2(edge - 5.0, glass.min.y + SPLIT_RADIUS),
            vec2(10.0, glass.height() - SPLIT_RADIUS * 2.0),
        );
        let open = self.col.open;
        let r = ctx.interact(hid, if open { hit } else { Rect::NOTHING }, clip, layer, Sense::Drag);
        if open {
            ctx.focusable(hid);
        }
        if r.hovered || r.held {
            ctx.cursor = Cursor::ResizeHorizontal;
        }
        let mut d: Drag = ctx.get(self.id.with("drag"));
        let (min, max) = (self.col.min, self.col.max.max(self.col.min));
        let sign = if flipped { -1.0 } else { 1.0 };
        if r.pressed {
            d.start = self.col.width;
        }
        if r.held {
            let raw = d.start + (ctx.pointer_or(ctx.input.press_origin).x - ctx.input.press_origin.x) * sign;
            if self.col.collapsible && raw < min - 70.0 {
                // Dragged far past the smallest width: the column closes.
                self.col.open = false;
            }
            self.col.width = raw.clamp(min, max);
            // Past either end the edge gives a little, like rubber.
            let over = if raw > max {
                raw - max
            } else if raw < min {
                raw - min
            } else {
                0.0
            };
            let shown = self.col.width + rubber_band(over, 14.0);
            if (shown - d.width.value).abs() > 0.01 {
                // The panes were laid out with the old width: lay them out
                // again before the frame is shown.
                ctx.request_relayout();
            }
            d.width.set(shown);
        } else if r.focused {
            if ctx.input.take_key(Key::Right) {
                self.col.width = (self.col.width + 16.0 * sign).clamp(min, max);
            }
            if ctx.input.take_key(Key::Left) {
                self.col.width = (self.col.width - 16.0 * sign).clamp(min, max);
            }
        }
        ctx.set(self.id.with("drag"), d);
        if let Some(n) = ctx.access_node(hid, Role::Splitter, hit, layer) {
            n.label("Resize").numeric(self.col.width as f64, min as f64, max as f64, Some(16.0));
        }
        let lit = ctx.animate_bool(hid.with("lit"), (r.hovered || r.held) && open, Tuning::SNAP);
        if lit > 0.01 || ctx.shows_focus(hid) {
            let accent = ctx.theme.accent;
            let c = if ctx.shows_focus(hid) { accent } else { accent.fade(0.85 * lit) };
            let mut p = ctx.painter(layer, clip);
            let grip = Rect::from_center_size(
                vec2(edge, glass.center().y),
                vec2(4.0, (glass.height() * 0.12).clamp(28.0, 64.0)),
            );
            p.fill(grip, Corner::Capsule, c);
        }
    }
}
