//! Glass in any shape, rendered without a window. Checks that every kind of
//! shape bends the backdrop inside its own outline and leaves it alone
//! outside. Set `RUST_GLASS_SHAPES_PNG` to a file name to keep the picture.
//! Skips when no GPU, not even a software one, is found.

use rust_glass::headless::Headless;
use rust_glass::prelude::*;

const W: u32 = 1000;
const H: u32 = 520;

struct Scene {
    glass: bool,
    word: Option<GlassMask>,
    ring: Option<GlassMask>,
}

/// Cells of the scene: rectangles in points, one shape each.
fn cell(i: usize) -> Rect {
    let (col, row) = (i % 5, i / 5);
    rect(20.0 + 196.0 * col as f32, 20.0 + 250.0 * row as f32, 176.0, 176.0)
}

impl App for Scene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        // Stripes, so any bend shows.
        let screen = ctx.screen;
        let back = ctx.layer(Id::new("stripes"), Order::Background);
        let mut p = ctx.painter(back, Rect::EVERYTHING);
        p.fill(screen, 0.0, Color::rgb(0.95, 0.95, 0.92));
        for i in 0..(W / 12) {
            let x = i as f32 * 12.0;
            let c = if i % 2 == 0 { Color::rgb(0.1, 0.2, 0.7) } else { Color::rgb(0.9, 0.4, 0.1) };
            p.fill(rect(x, 0.0, 6.0, screen.height()), 0.0, c);
        }
        if !self.glass {
            return;
        }
        let word = *self
            .word
            .get_or_insert_with(|| ctx.add_glass_text("Glass", &TextStyle::new(90.0).weight(Weight::Bold)));
        let ring = *self.ring.get_or_insert_with(|| {
            let alpha: Vec<u8> = (0..64 * 64)
                .map(|i| {
                    let (x, y) = ((i % 64) as f32 - 31.5, (i / 64) as f32 - 31.5);
                    if (16.0..30.0).contains(&(x * x + y * y).sqrt()) { 255 } else { 0 }
                })
                .collect();
            ctx.add_glass_mask(64, 64, &alpha)
        });
        let shapes = [
            GlassShape::new(cell(0), 40.0),
            GlassShape::ellipse(cell(1).shrink2(vec2(0.0, 30.0))),
            GlassShape::star(cell(2), 5, 0.45, 8.0),
            GlassShape::regular_polygon(cell(3), 6, 14.0),
            GlassShape::icon(cell(4), Icon::Heart),
            GlassShape::mask(word.fit(rect(20.0, 290.0, 372.0, 140.0)), word),
            GlassShape::mask(cell(7), ring),
            GlassShape::path(
                &[vec2(620.0, 300.0), vec2(700.0, 430.0), vec2(780.0, 300.0), vec2(860.0, 430.0)],
                30.0,
            ),
        ];
        let material = Material { shadow: 0.0, ..Material::CLEAR };
        let layer = ctx.layer(Id::new("shapes"), Order::Content);
        let mut p = ctx.painter(layer, Rect::EVERYTHING);
        for s in shapes {
            p.glass(&Glass::group(vec![s], material));
        }
    }
}

fn render(glass: bool) -> Option<Vec<u8>> {
    let mut host = match Headless::new(W, H, 1.0) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("skipped, no GPU: {e}");
            return None;
        }
    };
    let mut scene = Scene { glass, word: None, ring: None };
    for _ in 0..3 {
        host.step(&mut scene, 1.0 / 60.0, &[]);
    }
    Some(host.pixels())
}

/// Mean difference of the two pictures over `r`, from 0 to 255.
fn diff(a: &[u8], b: &[u8], r: Rect) -> f32 {
    let (mut sum, mut n) = (0u64, 0u64);
    for y in r.min.y as u32..r.max.y as u32 {
        for x in r.min.x as u32..r.max.x as u32 {
            let i = ((y * W + x) * 4) as usize;
            for c in 0..3 {
                sum += (a[i + c] as i32 - b[i + c] as i32).unsigned_abs() as u64;
            }
            n += 3;
        }
    }
    sum as f32 / n.max(1) as f32
}

#[test]
fn every_shape_bends_inside_its_outline_only() {
    let (Some(with), Some(without)) = (render(true), render(false)) else { return };
    if let Ok(path) = std::env::var("RUST_GLASS_SHAPES_PNG") {
        image::save_buffer(&path, &with, W, H, image::ColorType::Rgba8).unwrap();
    }
    let small = |c: Vec2, r: f32| Rect::from_center_size(c, Vec2::splat(r));
    // The edge of every shape bends the stripes.
    let edges = [
        ("rounded rectangle", vec2(30.0, 108.0)),
        ("ellipse", vec2(220.0, 108.0)),
        ("hexagon", vec2(608.0 + 10.0, 108.0)),
        ("path", vec2(620.0 + 2.0, 300.0 + 8.0)),
    ];
    for (name, at) in edges {
        let d = diff(&with, &without, small(at, 12.0));
        assert!(d > 8.0, "{name} does not bend its edge: {d}");
    }
    // Outside the outline but inside the rectangle around it, nothing
    // changes: between the arms of the star, in the hole of the ring, and
    // below the point of the heart.
    let outside = [
        ("star", vec2(cell(2).min.x + 14.0, cell(2).max.y - 14.0)),
        ("ring", cell(7).center()),
        ("heart", vec2(cell(4).min.x + 14.0, cell(4).max.y - 14.0)),
        ("text", vec2(250.0, 290.0 + 8.0)),
        ("far away", vec2(980.0, 500.0)),
    ];
    for (name, at) in outside {
        let d = diff(&with, &without, small(at, 8.0));
        assert!(d < 2.0, "{name} changes what lies outside it: {d}");
    }
    // Inside the arms of the star, the ring and the heart, it does.
    let inside = [
        ("star", vec2(cell(2).center().x, cell(2).min.y + 30.0)),
        ("ring", vec2(cell(7).center().x, cell(7).min.y + 18.0)),
        ("heart", vec2(cell(4).min.x + 36.0, cell(4).min.y + 50.0)),
    ];
    for (name, at) in inside {
        let d = diff(&with, &without, small(at, 12.0));
        assert!(d > 4.0, "{name} does not show inside its outline: {d}");
    }
}
