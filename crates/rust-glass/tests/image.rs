//! `Context::load_image` decodes a PNG and the image draws with its colors.
//! Needs the `image` feature; skips when no GPU, not even a software one, is
//! found.
#![cfg(feature = "image")]

use rust_glass::headless::Headless;
use rust_glass::prelude::*;

/// A PNG of 2 by 1 pixels: red on the left, blue on the right.
fn png() -> Vec<u8> {
    let img = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

struct Scene {
    image: Option<ImageId>,
}

impl App for Scene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let id = *self.image.get_or_insert_with(|| ctx.load_image(&png()).unwrap());
        let screen = ctx.screen;
        ctx.background().image(screen, 0.0, id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
    }
}

#[test]
fn decoded_png_draws_with_its_colors() {
    let mut ctx = Context::new();
    assert!(ctx.load_image(b"not an image").is_err());
    let err = ctx.load_image_file("no/such/file.png").unwrap_err();
    assert!(err.contains("no/such/file.png"), "{err}");

    let mut host = match Headless::new(64, 16, 1.0) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("skipped, no GPU: {e}");
            return;
        }
    };
    let mut scene = Scene { image: None };
    host.settle(&mut scene, 0.5);
    let px = host.pixels();
    let at = |x: usize, y: usize| &px[(y * 64 + x) * 4..(y * 64 + x) * 4 + 3];
    let (left, right) = (at(8, 8), at(56, 8));
    assert!(left[0] > 200 && left[2] < 60, "left is not red: {left:?}");
    assert!(right[2] > 200 && right[0] < 60, "right is not blue: {right:?}");
}
