//! Popups and tooltips. A popup grows out of the control that opened it.

use crate::animation::{Flow, Liquid, POINTS, Spring, Tuning};
use crate::context::{Context, Id, Order, Response, Sense};
use crate::geometry::{Rect, Vec2, lerp, smoothstep, vec2};
use crate::input::Key;
use crate::material::{Corner, Glass, Material};
use crate::paint::{Feather, Painter};
use crate::text::{TextStyle, Weight};
use crate::theme::SurfaceRole;
use crate::ui::Ui;

#[derive(Clone, Copy, Default)]
struct PopupState {
    shape: Liquid,
    t: Spring,
    size: Vec2,
    live: bool,
    anchor: Vec2,
    /// Frame in which it opened, so the opening click does not close it.
    born: u64,
    /// How much of the control the glass of the popup covers, 0 to 1.
    cover: f32,
    /// The glass of the control is pinching into the drop the popup grows
    /// out of.
    pinching: bool,
    /// The drop the popup grows out of, placed as it sets off. It stays put
    /// while the press of the control still moves.
    drop: Rect,
}

/// Popups from a point that were asked for again elsewhere while open, on
/// their way back into their point. Each keeps its own state.
#[derive(Clone, Copy, Default)]
struct Leaving([Option<PopupState>; 3]);

/// What a popup grows out of.
#[derive(Clone, Copy, Debug)]
pub enum PopupFrom {
    /// The glass of the control that opened it. The popup takes that glass
    /// over: it starts with the shape, corners, material, light and press
    /// glow of the control and turns into the menu, then flows back into it
    /// when it closes. The control hides its own glass while
    /// [`popup_shown`] is `true`, so there is only ever one piece of glass.
    Glass {
        /// Shape of the control in this frame.
        rect: Rect,
        /// Corners of the control.
        corner: Corner,
        /// Material of the control's glass.
        material: Material,
        /// Darkness of the control's glass, from its
        /// [`Backdrop`](crate::context::Backdrop).
        darkness: f32,
        /// Press glow of the control, see
        /// [`PressEffect::glow`](crate::widgets::press::PressEffect::glow).
        glow: Option<(Vec2, f32)>,
    },
    /// A control drawn as a fill, such as a button on a glass panel. The popup
    /// lifts the fill into glass as it sets off and flows back into it, and
    /// the control fades its fill by [`popup_cover`] meanwhile.
    Fill {
        /// Shape of the control in this frame.
        rect: Rect,
        /// Corners of the control.
        corner: Corner,
    },
    /// A point, such as where a context menu was asked for. The popup grows
    /// out of nothing there and shrinks back into it.
    Point(Vec2),
}

impl PopupFrom {
    fn rect(&self) -> Rect {
        match *self {
            PopupFrom::Glass { rect, .. } | PopupFrom::Fill { rect, .. } => rect,
            PopupFrom::Point(p) => Rect::from_center_size(p, Vec2::ZERO),
        }
    }
    fn corner(&self) -> Corner {
        match *self {
            PopupFrom::Glass { corner, .. } | PopupFrom::Fill { corner, .. } => corner,
            PopupFrom::Point(_) => Corner::Capsule,
        }
    }
}

/// How far a popup has formed, 0 to 1. The anchor fades out with it.
pub fn popup_progress(ctx: &mut Context, id: Id) -> f32 {
    let s: PopupState = ctx.get(id.with("popup"));
    if s.live { s.t.value.clamp(0.0, 1.0) } else { 0.0 }
}

/// How much of the control that opened the popup `id` its glass covers,
/// from 0 to 1. A control drawn as a fill fades its fill by one minus this,
/// so the fill lifts into the glass of the popup and comes back as it lands.
pub fn popup_cover(ctx: &mut Context, id: Id) -> f32 {
    let s: PopupState = ctx.get(id.with("popup"));
    if s.live { s.cover } else { 0.0 }
}

/// Returns `true` while the popup `id` is open or still on its way back.
/// A control whose glass the popup took over with [`PopupFrom::Glass`] hides
/// its own glass while this is `true`.
pub fn popup_shown(ctx: &mut Context, id: Id) -> bool {
    ctx.popup_open(id) || ctx.get::<PopupState>(id.with("popup")).live
}

/// Glass bubble that grows out of `anchor` while [`Context::popup_open`] is set
/// for `id`, and flows back when it closes. It starts as regular glass with
/// capsule corners over `anchor`, so the control under it should hide its
/// glass while [`popup_shown`] is `true`. [`popup_from`] takes the look of
/// the control, or grows from a point.
pub fn popup(ctx: &mut Context, id: Id, anchor: Rect, width: f32, f: impl FnMut(&mut Ui)) {
    let from = PopupFrom::Glass {
        rect: anchor,
        corner: Corner::Capsule,
        material: ctx.theme.material_for(SurfaceRole::Control),
        darkness: ctx.theme.dark as u32 as f32,
        glow: None,
    };
    popup_from(ctx, id, from, width, f);
}

/// Glass bubble that grows out of `from` while [`Context::popup_open`] is set
/// for `id`, and flows back when it closes. `width` is the width of the open
/// popup, and `f` draws its content.
///
/// The glass of the control first pinches into a small round drop, and the
/// popup grows out of that drop, as menus do on iOS 27. A popup from a point
/// that is asked for at another point while it is open closes where it is,
/// and a new one grows at the new point. `f` draws the content of both while
/// the old one leaves.
pub fn popup_from(ctx: &mut Context, id: Id, from: PopupFrom, width: f32, mut f: impl FnMut(&mut Ui)) {
    let open = ctx.popup_open(id);
    let key = id.with("popup");
    let mut s: PopupState = ctx.get(key);
    let away = key.with("leaving");
    let mut raise = false;
    if let PopupFrom::Point(p) = from
        && open
        && s.live
        && (p - s.anchor).length() > 0.5
    {
        // The old popup closes where it is, under the new one.
        let mut leaving: Leaving = ctx.get(away);
        leaving.0.rotate_right(1);
        leaving.0[0] = Some(s);
        ctx.set(away, leaving);
        s = PopupState { size: s.size, ..PopupState::default() };
        raise = true;
    }
    if let Some(mut leaving) = ctx.try_get::<Leaving>(away)
        && leaving.0.iter().any(Option::is_some)
    {
        for slot in &mut leaving.0 {
            if let Some(state) = slot {
                let (k, at) = (away.with(state.born), state.anchor);
                if !flow(ctx, None, k, state, PopupFrom::Point(at), false, width, &mut f) {
                    *slot = None;
                }
            }
        }
        ctx.set(away, leaving);
    }
    if !open && !s.live {
        return;
    }
    flow(ctx, Some(id), key, &mut s, from, open, width, &mut f);
    if raise {
        let layer = ctx.layer(key, Order::Popup);
        ctx.raise_layer(layer);
    }
    ctx.set(key, s);
}

/// Runs one frame of the popup kept in `s` under `key`, and returns `true`
/// while it is still shown. `id` is the popup that can be closed by a press
/// outside it, `None` for one that is already leaving.
#[allow(clippy::too_many_arguments)]
fn flow(
    ctx: &mut Context,
    id: Option<Id>,
    key: Id,
    s: &mut PopupState,
    from: PopupFrom,
    open: bool,
    width: f32,
    f: &mut dyn FnMut(&mut Ui),
) -> bool {
    let size = if s.size == Vec2::ZERO { vec2(width, 60.0) } else { s.size };
    let full = place(from.rect(), size, ctx.screen);
    if open && !s.live {
        *s = PopupState {
            shape: Liquid::new(from.rect()),
            t: Spring::new(0.0),
            size: s.size,
            live: true,
            anchor: from.rect().min,
            born: ctx.frame,
            cover: 0.0,
            pinching: false,
            drop: seed(from, full),
        };
        if let PopupFrom::Point(_) = from {
            s.shape.set(s.drop);
        }
    }
    // Stay glued to an anchor that scrolls or moves with its window.
    let carried = from.rect().min - s.anchor;
    s.anchor = from.rect().min;
    if carried != Vec2::ZERO {
        s.shape.translate(carried);
        s.drop = s.drop.translate(carried);
    }
    let dt = ctx.dt;
    // In the frame it opens the popup measures its content and the glass
    // stays as the control, pressed. It sets off in the next frame towards
    // its real size, so it never turns towards a new shape halfway.
    let measuring = open && ctx.frame == s.born;
    if open && ctx.frame == s.born + 1 {
        // The size of the popup is known now, and so where its drop sits.
        s.drop = seed(from, full);
        match from {
            // A point has no glass to pour from: the drop appears there and
            // fades in. It now knows the size of the popup, so where to sit.
            PopupFrom::Point(_) => s.shape.set(s.drop),
            // The glass of the control pinches into the drop first.
            _ => s.pinching = true,
        }
    }
    s.pinching &= open;
    // A popup from a point closes back into its drop, and one from a
    // control flows back into the control.
    let anchor = match from {
        PopupFrom::Point(_) => s.drop,
        _ => from.rect(),
    };
    let mut moving = measuring;
    if measuring {
    } else if s.pinching {
        // Once the drop is formed, it swells round and stretches into the
        // popup, like the menus of iOS 27.
        s.pinching = s.shape.step_within(s.drop, Flow::GROW, ctx.flow(Flow::PINCH), dt, 0.5);
        moving = true;
    } else {
        let target = if open { full } else { anchor };
        // On the way home it rounds up, drains and lands with a small give.
        let (grow, shrink) = (ctx.flow(Flow::GROW), ctx.flow(Flow::SHRINK));
        moving |= s.shape.step_within(target, grow, shrink, dt, POINTS);
    }
    // The popup only starts to form once its drop is there: while the glass
    // pinches, the label of the control fades but no content shows yet.
    let goal = if s.pinching { PINCHED } else { open as u32 as f32 };
    moving |= s.t.step(goal, ctx.tuning(Tuning::new(if open { 0.30 } else { 0.24 }, 1.0)), dt);
    let shape = s.shape.rect();
    // A closing popup is gone once it is back. Glass that took over a
    // control is handed back once it has the shape of the control again, so
    // the control's own glass or fill takes its place without a jump. Glass
    // from a point is gone once it has faded out, even if its shape is still
    // a fraction of a point from the anchor.
    let home = (shape.min - anchor.min).abs().max((shape.max - anchor.max).abs());
    let home = home.x.max(home.y);
    let takes_over = !matches!(from, PopupFrom::Point(_));
    let back =
        if takes_over { home < 1.0 && s.shape.speed() < 20.0 && s.t.value < 0.05 } else { s.t.value < 0.01 };
    if !open && (!moving || back) {
        s.live = false;
        ctx.request_repaint();
        // The control decided earlier in this frame to leave its glass to the
        // popup, so glass taken over from it is drawn once more. It takes the
        // glass back from the next frame on.
        if !takes_over {
            return false;
        }
    }
    if moving {
        ctx.request_repaint();
    }
    let t = s.t.value.clamp(0.0, 1.0);
    let layer = ctx.layer(key, Order::Popup);
    if id.is_some() {
        ctx.interact(key.with("block"), shape, Rect::EVERYTHING, layer, Sense::Hover);
    }

    // The corners turn from those of the control, at its size, into the
    // rounded corners of a menu. While the glass flows it is a capsule: round
    // ends and straight sides, never an oval, as iOS menus are on their way.
    // It takes on its corners as it settles.
    let k = smoothstep(0.0, 1.0, t);
    let settled = from.corner().blend(Corner::Radius(22.0), k, shape.size());
    let corner = settled.blend(Corner::Capsule, s.shape.unsettled(), shape.size());
    // Glass from a control covers it at once and leaves it only as it lands,
    // so control and popup never show as two pieces. A fill is lifted into
    // glass in the first frames, and comes back over the last points.
    s.cover = match from {
        PopupFrom::Glass { .. } => 1.0,
        PopupFrom::Fill { .. } if open => s.cover.max(smoothstep(0.0, 0.12, t)),
        PopupFrom::Fill { .. } => s.cover.min(smoothstep(1.0, 8.0, home)),
        PopupFrom::Point(_) => popup_presence(t),
    };
    let presence = s.cover;
    let (m, darkness, glow) = match from {
        PopupFrom::Glass { material, darkness, glow, .. } => {
            (material.lerp(&ctx.theme.material_for(SurfaceRole::Menu), k), Some(darkness), glow)
        }
        _ => (
            ctx.theme.material_for(SurfaceRole::Control).lerp(&ctx.theme.material_for(SurfaceRole::Menu), k),
            None,
            None,
        ),
    };
    let mut g = Glass::new(shape, corner, m).presence(presence);
    let mut a = ctx.prepare_glass(key, &mut g, false);
    if let Some(darkness) = darkness {
        a.darkness = lerp(darkness, a.darkness, k);
        g.darkness = a.darkness;
        g.glow = glow;
    }
    ctx.painter(layer, Rect::EVERYTHING).glass(&g);

    // Content is laid out at full size and revealed as the bubble opens,
    // inside the rounded shape of the bubble.
    let show = smoothstep(0.30, 0.85, t);
    let (ri, pi) = corner.resolve(shape.size());
    let inside = Corner::Exact { radius: (ri - Vec2::splat(1.0)).max(Vec2::ZERO), power: pi };
    let mut used = size;
    if open || show > 0.01 {
        let clip = shape.shrink(1.0);
        let mask = ctx.painter(layer, Rect::EVERYTHING).add_mask(clip, inside, false, Feather::default());
        // The content waits at its place and shows through the glass as the
        // glass reaches it, drifting only a little with the drop.
        let offset = (shape.center() - full.center()) * 0.2;
        let r = full.translate(offset);
        let mut ui =
            Ui::new(ctx, layer, key, Rect { min: r.min + vec2(8.0, 8.0), max: r.max - vec2(8.0, 8.0) });
        ui.max_rect.max.y = 1.0e5;
        ui.clip = clip;
        ui.mask = mask;
        ui.opacity = show;
        ui.surface = a.surface();
        ui.spacing = 2.0;
        // A popup that is leaving shows its content but takes no input.
        ui.enabled = id.is_some();
        f(&mut ui);
        used = vec2(width, ui.used().height() + 16.0);
    }
    // What is under the bubble melts into it as it starts to form, and the
    // content comes into focus as it opens. There is no blur at either end,
    // so the label of the control is sharp in the first frame and again in
    // the frame the control takes its glass back.
    let blur = BLUR_WHILE_FORMING * smoothstep(0.0, 0.25, t) * (1.0 - smoothstep(0.30, 0.95, t));
    forming_blur(&mut ctx.painter(layer, Rect::EVERYTHING), shape.shrink(1.0), inside, blur, presence);
    if id.is_some() && (used - s.size).length() > 0.5 {
        s.size = used;
        ctx.request_repaint();
    }
    let young = ctx.frame <= s.born + 1;
    if let Some(id) = id
        && open
        && !young
    {
        let outside = ctx.pressed_outside(shape.union(anchor));
        if outside || ctx.input.take_key(Key::Escape) {
            ctx.set_popup(id, false);
        }
    }
    true
}

/// The round drop a popup grows out of. The glass of a control pinches into
/// a drop a little smaller than its short side, moved a little towards the
/// popup, so a long control never stretches into an oval on the way. At a
/// point, a small drop appears just inside the corner of the popup there.
fn seed(from: PopupFrom, popup: Rect) -> Rect {
    let (center, d) = match from {
        PopupFrom::Point(p) => {
            let toward = (popup.center() - p).normalized();
            (p + toward * POINT_DROP * 0.5, POINT_DROP)
        }
        _ => {
            let r = from.rect();
            let short = r.width().min(r.height());
            let toward = (popup.center() - r.center()).normalized();
            (r.center() + toward * short * SEED_SHIFT, short * SEED_SIZE)
        }
    };
    Rect::from_center_size(center, Vec2::splat(d))
}

/// How far a popup has formed, see [`popup_progress`], while the glass of
/// its control pinches into the drop it grows out of.
const PINCHED: f32 = 0.2;

/// Size of the drop a control pinches into, as a part of its short side.
/// The drop of the "More" button in the iOS 27 footage is about 0.85 of it.
const SEED_SIZE: f32 = 0.85;

/// How far the drop moves towards the popup, as a part of the short side.
const SEED_SHIFT: f32 = 0.2;

/// Size of the drop a popup from a point grows out of, in points.
const POINT_DROP: f32 = 22.0;

/// Blur radius of the content of an overlay that has just started to form.
pub(crate) const BLUR_WHILE_FORMING: f32 = 10.0;

/// How present the glass of a popup is at progress `t`. A menu button fades
/// its own glass with `1 - popup_presence(t)`.
pub(crate) fn popup_presence(t: f32) -> f32 {
    smoothstep(0.0, 0.4, t)
}

/// Blurs what is under `rect` by `radius`, mixed in at `presence`, so the
/// blur of an overlay fades out together with the overlay.
pub(crate) fn forming_blur(p: &mut Painter, rect: Rect, corner: Corner, radius: f32, presence: f32) {
    if radius < 0.5 || presence <= 0.001 {
        return;
    }
    let opacity = std::mem::replace(&mut p.opacity, 1.0);
    p.glass(&Glass::new(rect, corner, Material::blur(radius)).presence(presence));
    p.opacity = opacity;
}

/// Below the anchor if it fits, otherwise above, always inside the screen.
fn place(anchor: Rect, size: Vec2, screen: Rect) -> Rect {
    let below = anchor.max.y + 6.0 + size.y <= screen.max.y - 8.0;
    let y = if below || anchor.min.y - size.y < 8.0 { anchor.min.y } else { anchor.max.y - size.y };
    let x = if anchor.center().x > screen.center().x { anchor.max.x - size.x } else { anchor.min.x };
    Rect::from_min_size(vec2(x, y), size).clamp_inside(screen.shrink(8.0))
}

/// Shows `text` in a small bubble above `anchor` after the pointer rests on
/// it. Call it every frame the anchor is hovered.
pub fn tooltip(ctx: &mut Context, id: Id, anchor: Rect, text: &str) {
    if text.is_empty() {
        return;
    }
    let key = id.with("tooltip");
    #[derive(Clone, Copy, Default)]
    struct Since {
        t: f64,
        frame: u64,
    }
    let mut s: Since = ctx.get(key);
    if s.frame + 1 < ctx.frame {
        s.t = ctx.time;
    }
    s.frame = ctx.frame;
    ctx.set(key, s);
    let wait = 0.45;
    if ctx.input.down {
        return;
    }
    let t = ((ctx.time - s.t - wait) / 0.16).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    if t <= 0.0 {
        return;
    }
    let l = ctx.text.layout(text, &TextStyle::new(12.0).weight(Weight::Medium));
    let size = l.size + vec2(22.0, 13.0);
    let mut c = vec2(anchor.center().x, anchor.min.y - 8.0 - size.y * 0.5);
    if c.y - size.y * 0.5 < 6.0 {
        c.y = anchor.max.y + 8.0 + size.y * 0.5;
    }
    let r = Rect::from_center_size(c, size).clamp_inside(ctx.screen.shrink(6.0));
    let e = smoothstep(0.0, 1.0, t);
    let r = r.scale_from_center(0.9 + 0.1 * e, 0.9 + 0.1 * e);
    let layer = ctx.layer(Id::new("tooltip"), Order::Tooltip);
    let mut g = Glass::new(r, Corner::Capsule, ctx.theme.material_for(SurfaceRole::Tooltip)).presence(e);
    g.material.shadow_radius = 14.0;
    g.material.shadow_y = 5.0;
    let a = ctx.prepare_glass(key, &mut g, false);
    let mut p = ctx.painter(layer, Rect::EVERYTHING);
    p.glass(&g);
    p.text_centered(r, &l, a.surface().text_color().fade(e), 1.0);
}

impl Response {
    /// Show a tooltip while hovered.
    pub fn on_hover_text(self, ui: &mut Ui, text: &str) -> Response {
        if self.hovered {
            tooltip(ui.ctx, self.id, self.rect, text);
        }
        self
    }
}
