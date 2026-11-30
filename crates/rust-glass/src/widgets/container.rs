//! Glass containers: several glass shapes that merge and split as one
//! surface, and morph between states by id.

use std::hash::Hash;

use crate::animation::{POINTS, Spring, SpringRect, Tuning};
use crate::color::Color;
use crate::context::{Context, Id};
use crate::geometry::{Rect, Vec2};
use crate::material::{Corner, Glass, GlassShape, Material};
use crate::theme::Surface;
use crate::theme::SurfaceRole;
use crate::ui::Ui;

/// Several glass shapes drawn as one surface. Shapes that come within
/// [`GlassContainer::spacing`] of each other merge like drops of liquid.
///
/// Every shape has a key. When a key appears, its shape splits off the
/// nearest shape and flows to its place. When a key is gone, its shape
/// flows back into the nearest one and is absorbed. When the rectangle of a
/// key changes, the shape moves there on a spring. So a row of buttons where
/// one item moves away, or a toolbar that gains an item, animates by itself.
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ui: &mut Ui, editing: bool) {
/// let row = ui.allocate(vec2(200.0, 44.0));
/// let edit = rect(row.min.x, row.min.y, 44.0, 44.0);
/// let done = rect(row.min.x + 56.0, row.min.y, 44.0, 44.0);
/// let placed = GlassContainer::new(ui.make_id("actions")).show(ui, |shapes| {
///     shapes.add("edit", edit, Corner::Capsule);
///     if editing {
///         // Splits off the edit button, and flows back into it when gone.
///         shapes.add("done", done, Corner::Capsule);
///     }
/// });
/// let color = placed.surface.text_color();
/// if let Some(shape) = placed.get("done") {
///     ui.painter().icon(shape.rect.center(), 18.0, Icon::Check, color.fade(shape.presence));
/// }
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct GlassContainer {
    id: Id,
    spacing: f32,
    material: Option<Material>,
    adaptive: bool,
    tuning: Tuning,
}

/// The shapes of a [`GlassContainer`] in this frame, collected by
/// [`GlassContainer::show`].
#[derive(Default)]
pub struct GlassShapes {
    shapes: Vec<(Id, GlassShape)>,
}

impl GlassShapes {
    /// Adds a shape with corners `corner` at `rect`, under `key`. Keys must
    /// be unique within the container.
    pub fn add(&mut self, key: impl Hash, rect: Rect, corner: impl Into<Corner>) {
        self.shapes.push((Id::new(key), GlassShape::new(rect, corner)));
    }
    /// Adds a shape colored with `color`. Its alpha is the strength.
    pub fn add_tinted(&mut self, key: impl Hash, rect: Rect, corner: impl Into<Corner>, color: Color) {
        self.shapes.push((Id::new(key), GlassShape::new(rect, corner).tint(Some(color))));
    }
    /// Returns the number of shapes added so far.
    pub fn len(&self) -> usize {
        self.shapes.len()
    }
    /// Returns `true` while no shape was added.
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }
}

/// Where a shape of a [`GlassContainer`] is drawn in this frame.
#[derive(Clone, Copy, Debug)]
pub struct PlacedShape {
    /// The key it was added under, as an [`Id`].
    pub key: Id,
    /// Where the shape is now. It equals the rectangle it was added with
    /// once it has arrived.
    pub rect: Rect,
    /// How far the shape has split off, from 0 (just appeared) to 1. Fade
    /// its content with it.
    pub presence: f32,
}

/// What a [`GlassContainer`] drew: where each shape is, and the surface for
/// content on the glass.
#[derive(Clone, Debug)]
pub struct Placed {
    /// The colors for content on the glass.
    pub surface: Surface,
    /// The rectangle around every shape, including those on their way out.
    pub bounds: Rect,
    /// The shapes that were added this frame, in the order they were added.
    pub shapes: Vec<PlacedShape>,
}

impl Placed {
    /// Returns the shape added under `key`, if it was added this frame.
    pub fn get(&self, key: impl Hash) -> Option<PlacedShape> {
        let key = Id::new(key);
        self.shapes.iter().find(|s| s.key == key).copied()
    }
    /// Returns where the shape added under `key` is now.
    pub fn rect(&self, key: impl Hash) -> Option<Rect> {
        self.get(key).map(|s| s.rect)
    }
}

#[derive(Clone, Copy, Debug)]
struct Item {
    key: Id,
    shape: SpringRect,
    corner: Corner,
    tint: Option<Color>,
    /// From 0 when it appears to 1 once it has split off.
    t: Spring,
    gone: bool,
    /// On its way out and inside the shape that absorbs it.
    absorbed: bool,
    /// Added in the current frame.
    seen: bool,
}

#[derive(Clone, Default)]
struct State {
    items: Vec<Item>,
    started: bool,
}

impl GlassContainer {
    /// Creates a container. The id keeps the state of its shapes from frame
    /// to frame.
    pub fn new(id: impl Hash) -> Self {
        Self {
            id: Id::new(("glass container", Id::new(id).0)),
            spacing: 10.0,
            material: None,
            adaptive: true,
            tuning: Tuning::new(0.42, 0.78),
        }
    }
    /// Sets the distance within which shapes merge. Shapes further apart
    /// still lean towards each other a little. The default is 10.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }
    /// Sets the material. The default is the theme's regular glass.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }
    /// Keeps the theme appearance instead of switching between light and
    /// dark with the backdrop. Use it for large containers.
    pub fn fixed_appearance(mut self) -> Self {
        self.adaptive = false;
        self
    }
    /// Sets the spring the shapes move on. The default has a little bounce.
    pub fn tuning(mut self, tuning: Tuning) -> Self {
        self.tuning = tuning;
        self
    }

    /// Collects the shapes with `f`, moves every shape towards its place and
    /// paints the glass on the layer of `ui`. Draw the content of each shape
    /// after this, at the rectangle in the result.
    pub fn show(self, ui: &mut Ui, f: impl FnOnce(&mut GlassShapes)) -> Placed {
        let mut shapes = GlassShapes::default();
        f(&mut shapes);
        let (glass, _, mut placed) = self.layout(ui.ctx, shapes);
        placed.surface = ui.surface;
        if let Some(mut g) = glass {
            let a = ui.ctx.prepare_glass(self.id, &mut g, self.adaptive);
            placed.surface = a.surface();
            ui.painter().glass(&g);
        }
        placed
    }

    /// Steps the shapes and returns the glass to paint, without painting it.
    /// For widgets that paint the glass themselves, such as a toolbar. Also
    /// returns the key of each shape of the glass. The surface of the result
    /// is a placeholder.
    pub(crate) fn layout(self, ctx: &mut Context, shapes: GlassShapes) -> (Option<Glass>, Vec<Id>, Placed) {
        let mut s: State = ctx.take(self.id);
        let dt = ctx.dt;
        let center = ctx.tuning(self.tuning);
        let size = ctx.tuning(Tuning::new(self.tuning.response, (self.tuning.damping + 0.12).min(1.0)));
        for it in &mut s.items {
            it.seen = false;
        }
        let mut moving = false;
        for (key, shape) in &shapes.shapes {
            if let Some(it) = s.items.iter_mut().find(|i| i.key == *key) {
                it.seen = true;
                it.corner = shape.corner;
                it.tint = shape.tint;
                // Back before it was absorbed: it splits off again from
                // where it is.
                it.gone = false;
                it.absorbed = false;
                continue;
            }
            // A new shape splits off the nearest one that is already there.
            let from = if s.started {
                s.items
                    .iter()
                    .filter(|i| !i.gone)
                    .min_by(|a, b| {
                        let da = (a.shape.rect().center() - shape.rect.center()).length();
                        let db = (b.shape.rect().center() - shape.rect.center()).length();
                        da.total_cmp(&db)
                    })
                    .map(|i| i.shape.rect())
            } else {
                Some(shape.rect)
            };
            let (start, t) = match from {
                Some(r) if !s.started => (r, 1.0),
                Some(r) => (r, 0.0),
                // Nothing to split from: grow out of its center.
                None => (Rect::from_center_size(shape.rect.center(), shape.rect.size() * 0.2), 0.0),
            };
            s.items.push(Item {
                key: *key,
                shape: SpringRect::new(start),
                corner: shape.corner,
                tint: shape.tint,
                t: Spring::new(t),
                gone: false,
                absorbed: false,
                seen: true,
            });
            moving = true;
        }
        // Shapes that were not added this frame flow into their nearest
        // neighbour and are absorbed.
        let live: Vec<(Id, Rect)> =
            s.items.iter().filter(|i| i.seen).map(|i| (i.key, i.shape.rect())).collect();
        for it in &mut s.items {
            if !it.seen {
                it.gone = true;
            }
        }
        let mut glass_shapes = Vec::with_capacity(s.items.len());
        let mut keys = Vec::with_capacity(s.items.len());
        let mut placed = Vec::with_capacity(shapes.shapes.len());
        let mut bounds = Rect::NOTHING;
        for it in &mut s.items {
            let target = if it.gone {
                let here = it.shape.rect().center();
                live.iter()
                    .filter(|(k, _)| *k != it.key)
                    .min_by(|a, b| (a.1.center() - here).length().total_cmp(&(b.1.center() - here).length()))
                    .map(|(_, r)| *r)
                    .unwrap_or(Rect::from_center_size(here, Vec2::splat(1.0)))
            } else {
                shapes.shapes.iter().find(|(k, _)| *k == it.key).map_or(it.shape.rect(), |(_, g)| g.rect)
            };
            moving |= it.shape.step_within(target, center, size, dt, POINTS);
            moving |= it.t.step(if it.gone { 0.0 } else { 1.0 }, ctx.tuning(Tuning::new(0.30, 1.0)), dt);
            let rect = it.shape.rect();
            if it.gone {
                let off = (rect.center() - target.center()).length() + (rect.size() - target.size()).length();
                it.absorbed = off < 1.0;
            }
            bounds = bounds.union(rect);
            glass_shapes.push(GlassShape::new(rect, it.corner).tint(it.tint));
            keys.push(it.key);
        }
        // Order the result like the shapes were added.
        for (key, _) in &shapes.shapes {
            if let Some(it) = s.items.iter().find(|i| i.key == *key) {
                placed.push(PlacedShape {
                    key: *key,
                    rect: it.shape.rect(),
                    presence: it.t.value.clamp(0.0, 1.0),
                });
            }
        }
        // Shapes on their way out are dropped once they are inside the
        // shape that absorbs them.
        s.items.retain(|i| !i.gone || !i.absorbed);
        s.started = true;
        if moving {
            ctx.request_repaint();
        }
        ctx.set(self.id, s);
        let m = self.material.unwrap_or(ctx.theme.material_for(SurfaceRole::Control));
        let glass =
            (!glass_shapes.is_empty()).then(|| Glass::group(glass_shapes, m).fuse(self.spacing * 2.0));
        let surface = Surface::Glass { dark: ctx.theme.dark as u32 as f32 };
        (glass, keys, Placed { surface, bounds, shapes: placed })
    }
}
