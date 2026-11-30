//! Badges: a small red capsule with a count, on tab bar items, toolbar items
//! and buttons.

use crate::color::Color;
use crate::geometry::{Rect, Vec2, vec2};
use crate::material::Corner;
use crate::paint::Painter;
use crate::text::{TextStyle, Weight};

/// Height of a badge with text, in points.
pub const BADGE_HEIGHT: f32 = 17.0;

/// Paints a badge centered on `center`: a red capsule with `text` in white,
/// or a dot when `text` is empty. `opacity` fades it. Returns where it was
/// painted.
///
/// ```
/// # use rust_glass::prelude::*;
/// # use rust_glass::widgets::badge::paint_badge;
/// # fn f(ui: &mut Ui) {
/// let r = ui.icon_button(Icon::Bell);
/// paint_badge(&mut ui.painter(), vec2(r.rect.max.x - 6.0, r.rect.min.y + 6.0), "3", 1.0);
/// # }
/// ```
pub fn paint_badge(p: &mut Painter, center: Vec2, text: &str, opacity: f32) -> Rect {
    if opacity <= 0.002 {
        return Rect::NOTHING;
    }
    let red = Color::RED;
    if text.is_empty() {
        let r = Rect::from_center_size(center, Vec2::splat(10.0));
        p.fill(r.expand(1.5), Corner::Capsule, Color::WHITE.fade(0.9 * opacity));
        p.fill(r, Corner::Capsule, red.fade(opacity));
        return r;
    }
    let layout = p.text.layout(text, &TextStyle::new(11.5).weight(Weight::Semibold));
    let w = (layout.size.x + 10.0).max(BADGE_HEIGHT);
    let r = Rect::from_center_size(center, vec2(w, BADGE_HEIGHT));
    // A thin light ring keeps it apart from what it sits on.
    p.fill(r.expand(1.5), Corner::Capsule, Color::WHITE.fade(0.9 * opacity));
    p.fill(r, Corner::Capsule, red.fade(opacity));
    p.text_centered(r, &layout, Color::WHITE.fade(opacity), 1.0);
    r
}
