//! Page control: a row of dots for the pages of a paged view.

use crate::accessibility::Role;
use crate::animation::{POINTS, Spring, Tuning};
use crate::context::{Cursor, Response, Sense};
use crate::geometry::{Rect, vec2};
use crate::input::Key;
use crate::material::{Corner, Glass};
use crate::theme::SurfaceRole;
use crate::ui::{Ui, Widget};
use crate::widgets::press::PressEffect;

/// A row of dots, one per page, on a small piece of glass. Click a dot to go
/// to its page, or drag along the row to scrub through the pages. The dot of
/// the current page slides to its place and stretches on the way.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ui: &mut Ui, page: &mut usize) {
/// if ui.add(PageControl::new(page, 5)).changed() {
///     // Show the new page.
/// }
/// # }
/// ```
pub struct PageControl<'a> {
    page: &'a mut usize,
    count: usize,
    platter: bool,
}

impl<'a> PageControl<'a> {
    /// Creates a page control for `count` pages that sets `page` to the
    /// index of the page picked.
    pub fn new(page: &'a mut usize, count: usize) -> Self {
        Self { page, count, platter: true }
    }
    /// Draws only the dots, without the glass behind them.
    pub fn plain(mut self) -> Self {
        self.platter = false;
        self
    }
}

const DOT: f32 = 7.0;
const PITCH: f32 = 16.0;

impl Widget for PageControl<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let n = self.count.max(1);
        let h = 26.0;
        let pad = 10.0;
        let size = vec2(PITCH * n as f32 + pad * 2.0 - (PITCH - DOT), h);
        let mut r = ui.allocate_response(size, Sense::Drag);
        ui.ctx.focusable(r.id);
        if r.hovered {
            ui.ctx.cursor = Cursor::Pointer;
        }
        let x0 = r.rect.min.x + pad + DOT * 0.5;
        let at = |i: usize| x0 + PITCH * i as f32;
        let nearest = |x: f32| (((x - x0) / PITCH).round().max(0.0) as usize).min(n - 1);
        let before = (*self.page).min(n - 1);
        *self.page = before;
        if r.held
            && let Some(p) = r.pointer
        {
            *self.page = nearest(p.x);
        }
        if r.focused {
            if ui.ctx.input.take_key(Key::Right) {
                *self.page = (*self.page + 1).min(n - 1);
            }
            if ui.ctx.input.take_key(Key::Left) {
                *self.page = self.page.saturating_sub(1);
            }
        }
        r.changed = *self.page != before;
        if let Some(node) = ui.access(r.id, Role::Slider, r.rect) {
            node.label("Page").value(format!("Page {} of {}", *self.page + 1, n)).numeric(
                *self.page as f64 + 1.0,
                1.0,
                n as f64,
                Some(1.0),
            );
        }

        // The current dot slides along the row and stretches with its speed.
        let key = r.id.with("dot");
        let mut s: Spring = ui.ctx.get(key);
        if s.step_within(at(*self.page), ui.ctx.tuning(Tuning::new(0.36, 0.78)), ui.ctx.dt, POINTS) {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(key, s);
        let stretch = if ui.ctx.theme.reduce_motion { 0.0 } else { (s.velocity.abs() * 0.012).min(PITCH) };

        let gel = PressEffect::update(ui.ctx, &r, 0.6);
        let mut surface = ui.surface;
        if self.platter {
            if ui.surface.is_glass() {
                let c = ui.surface.fill_color();
                ui.painter().fill(gel.rect, Corner::Capsule, c);
            } else {
                let mut g =
                    Glass::new(gel.rect, Corner::Capsule, ui.ctx.theme.material_for(SurfaceRole::Control));
                surface = ui.ctx.prepare_glass(r.id, &mut g, true).surface();
                gel.apply(&mut g);
                ui.painter().glass(&g);
            }
        }
        let on = surface.text_color();
        let off = on.fade(0.28);
        let cy = r.rect.center().y;
        let mut p = ui.painter();
        for i in 0..n {
            p.fill(Rect::from_center_size(vec2(at(i), cy), vec2(DOT, DOT)), Corner::Capsule, off);
        }
        let dot = Rect::from_center_size(vec2(s.value, cy), vec2(DOT + stretch, DOT - stretch * 0.08));
        p.fill(dot, Corner::Capsule, on);
        ui.focus_ring(r.id, r.rect, Corner::Capsule);
        r
    }
}
