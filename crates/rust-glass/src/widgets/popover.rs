//! Popovers: glass that flows out of the control that opened it, with or
//! without an arrow.

use std::hash::Hash;

use crate::accessibility::Role;
use crate::animation::{POINTS, Spring, SpringRect, Tuning};
use crate::context::{Context, Id, Order, Sense};
use crate::geometry::{Rect, Vec2, lerp, smoothstep, vec2};
use crate::input::Key;
use crate::material::{Corner, Glass, GlassShape};
use crate::ui::Ui;
use crate::widgets::popup::{BLUR_WHILE_FORMING, forming_blur, popup_presence};

/// Where a [`Popover`] opens, seen from its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PopoverPlacement {
    /// Below the anchor if it fits in the window, otherwise above.
    #[default]
    Auto,
    /// Below the anchor.
    Below,
    /// Above the anchor.
    Above,
    /// Left of the anchor.
    Left,
    /// Right of the anchor.
    Right,
}

/// Corner radius of a popover, in points.
pub const POPOVER_RADIUS: f32 = 24.0;

/// A glass bubble anchored to a control. It grows out of the anchor when
/// `open` turns true and flows back into it when it turns false. A press
/// outside the bubble and the anchor, or Escape, closes it.
///
/// The arrowed style grows a rounded tab towards the anchor, fused with the
/// bubble like a drop. Call it every frame, also while closed, so it can
/// animate out.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ui: &mut Ui, open: &mut bool) {
/// let button = ui.button("Details");
/// if button.clicked() {
///     *open = !*open;
/// }
/// Popover::new("details", open).width(260.0).arrow(true).show(ui.ctx, button.rect, |ui| {
///     ui.strong("Details");
///     ui.label("Grows out of the button that opened it.");
/// });
/// # }
/// ```
pub struct Popover<'a> {
    id: Id,
    open: &'a mut bool,
    width: f32,
    arrow: bool,
    placement: PopoverPlacement,
    padding: f32,
    label: &'a str,
}

#[derive(Clone, Copy, Default)]
struct State {
    shape: SpringRect,
    t: Spring,
    height: f32,
    live: bool,
    anchor: Vec2,
    born: u64,
}

impl<'a> Popover<'a> {
    /// Creates a popover that shows while `open` is true.
    pub fn new(id: impl Hash, open: &'a mut bool) -> Self {
        Self {
            id: Id::new(("popover", Id::new(id).0)),
            open,
            width: 280.0,
            arrow: false,
            placement: PopoverPlacement::Auto,
            padding: 16.0,
            label: "",
        }
    }
    /// Sets the width. The default is 280.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Grows a tab towards the anchor. The default has none.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }
    /// Sets where the popover opens. The default is below the anchor, or
    /// above it when there is no room.
    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }
    /// Sets the space between the edge and the content. The default is 16.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }
    /// Sets the name screen readers announce for the popover.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Shows the popover next to `anchor`, with the content drawn by `f`.
    pub fn show(self, ctx: &mut Context, anchor: Rect, f: impl FnOnce(&mut Ui)) {
        let open = *self.open;
        let key = self.id;
        let mut s: State = ctx.get(key);
        if !open && !s.live {
            return;
        }
        if open && !s.live {
            s = State {
                shape: SpringRect::new(anchor),
                t: Spring::new(0.0),
                height: s.height,
                live: true,
                anchor: anchor.min,
                born: ctx.frame,
            };
        }
        // Stay with an anchor that scrolls or moves with its window.
        let carried = anchor.min - s.anchor;
        s.anchor = anchor.min;
        s.shape.center.x.value += carried.x;
        s.shape.center.y.value += carried.y;

        let gap = if self.arrow { 14.0 } else { 8.0 };
        let height = if s.height > 0.0 { s.height } else { 80.0 };
        let size = vec2(self.width, height);
        let (full, side) = place(anchor, size, ctx.screen, self.placement, gap);
        let target = if open { full } else { anchor };
        let dt = ctx.dt;
        let (pt, st) = if open {
            (ctx.tuning(Tuning::new(0.38, 0.80)), ctx.tuning(Tuning::new(0.42, 0.74)))
        } else {
            (ctx.tuning(Tuning::new(0.30, 0.95)), ctx.tuning(Tuning::new(0.30, 0.95)))
        };
        let mut moving = s.shape.step_within(target, pt, st, dt, POINTS);
        moving |= s.t.step(open as u32 as f32, ctx.tuning(Tuning::new(if open { 0.32 } else { 0.24 }, 1.0)), dt);
        if !open && (!moving || s.t.value < 0.01) {
            s.live = false;
            ctx.set(key, s);
            ctx.request_repaint();
            return;
        }
        if moving {
            ctx.request_repaint();
        }
        let t = s.t.value.clamp(0.0, 1.0);
        let shape = s.shape.rect();
        let layer = ctx.layer(key, Order::Popup);
        ctx.interact(key.with("block"), shape, Rect::EVERYTHING, layer, Sense::Hover);
        if let Some(n) = ctx.access_node(key, Role::Dialog, full, layer) {
            n.label(self.label);
        }

        let m = ctx.theme.regular.lerp(&ctx.theme.thick, t);
        let radius = lerp(anchor.height().min(anchor.width()) * 0.5, POPOVER_RADIUS, t).min(shape.height() * 0.5);
        let mut shapes = vec![GlassShape::new(shape, Corner::Radius(radius))];
        if self.arrow {
            // The tab grows out of the bubble once it has mostly formed.
            let k = smoothstep(0.35, 1.0, t);
            if k > 0.01 {
                shapes.push(GlassShape::new(arrow_rect(shape, anchor, side, gap, k), Corner::Capsule));
            }
        }
        let presence = popup_presence(t);
        let mut g = Glass::group(shapes, m).fuse(16.0).presence(presence);
        let a = ctx.prepare_glass(key, &mut g, false);
        ctx.painter(layer, Rect::EVERYTHING).glass(&g);

        // Content is laid out at full size and comes into focus as the
        // bubble opens.
        let show = smoothstep(0.30, 0.85, t);
        let mut used = height;
        if open || show > 0.01 {
            let offset = (shape.center() - full.center()) * 0.6;
            let r = full.translate(offset).shrink(self.padding);
            let mut ui = Ui::new(ctx, layer, key, r);
            ui.max_rect.max.y = 1.0e5;
            ui.clip = shape.shrink(1.0);
            ui.opacity = show;
            ui.surface = a.surface();
            ui.concentric = Some(Corner::concentric(POPOVER_RADIUS, self.padding));
            f(&mut ui);
            used = ui.used().height() + self.padding * 2.0;
        }
        let blur = BLUR_WHILE_FORMING * (1.0 - smoothstep(0.30, 0.95, t));
        let inside = Corner::Radius((radius - 1.0).max(0.0));
        forming_blur(&mut ctx.painter(layer, Rect::EVERYTHING), shape.shrink(1.0), inside, blur, presence);
        if (used - s.height).abs() > 0.5 {
            s.height = used;
            ctx.request_repaint();
        }
        let young = ctx.frame <= s.born + 1;
        ctx.set(key, s);
        if open && !young {
            let outside = ctx.pressed_outside(shape.union(anchor));
            if outside || ctx.input.take_key(Key::Escape) {
                *self.open = false;
                ctx.request_repaint();
            }
        }
    }
}

/// The rectangle of a popover of `size` next to `anchor`, and the side it
/// ended up on.
fn place(anchor: Rect, size: Vec2, screen: Rect, want: PopoverPlacement, gap: f32) -> (Rect, PopoverPlacement) {
    let room = screen.shrink(8.0);
    let side = match want {
        PopoverPlacement::Auto => {
            if anchor.max.y + gap + size.y <= room.max.y || anchor.min.y - gap - size.y < room.min.y {
                PopoverPlacement::Below
            } else {
                PopoverPlacement::Above
            }
        }
        other => other,
    };
    let c = anchor.center();
    let r = match side {
        PopoverPlacement::Above => Rect::from_min_size(vec2(c.x - size.x * 0.5, anchor.min.y - gap - size.y), size),
        PopoverPlacement::Left => Rect::from_min_size(vec2(anchor.min.x - gap - size.x, c.y - size.y * 0.5), size),
        PopoverPlacement::Right => Rect::from_min_size(vec2(anchor.max.x + gap, c.y - size.y * 0.5), size),
        _ => Rect::from_min_size(vec2(c.x - size.x * 0.5, anchor.max.y + gap), size),
    };
    (r.clamp_inside(room), side)
}

/// The tab of an arrowed popover: a short rounded bar that reaches from the
/// edge of `bubble` towards `anchor`. `k` grows it from nothing.
fn arrow_rect(bubble: Rect, anchor: Rect, side: PopoverPlacement, gap: f32, k: f32) -> Rect {
    let reach = (gap - 2.0) * k;
    let (w, depth) = (24.0 * k.sqrt(), reach * 2.0 + 2.0);
    let margin = POPOVER_RADIUS + w * 0.5;
    let c = anchor.center();
    match side {
        PopoverPlacement::Above => {
            let x = c.x.clamp(bubble.min.x + margin, (bubble.max.x - margin).max(bubble.min.x + margin));
            Rect::from_center_size(vec2(x, bubble.max.y + 1.0), vec2(w, depth))
        }
        PopoverPlacement::Left => {
            let y = c.y.clamp(bubble.min.y + margin, (bubble.max.y - margin).max(bubble.min.y + margin));
            Rect::from_center_size(vec2(bubble.max.x + 1.0, y), vec2(depth, w))
        }
        PopoverPlacement::Right => {
            let y = c.y.clamp(bubble.min.y + margin, (bubble.max.y - margin).max(bubble.min.y + margin));
            Rect::from_center_size(vec2(bubble.min.x - 1.0, y), vec2(depth, w))
        }
        _ => {
            let x = c.x.clamp(bubble.min.x + margin, (bubble.max.x - margin).max(bubble.min.x + margin));
            Rect::from_center_size(vec2(x, bubble.min.y - 1.0), vec2(w, depth))
        }
    }
}
