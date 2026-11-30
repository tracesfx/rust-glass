//! Glass over an egui frame, rendered without a window: glass changes the
//! egui picture inside its outline and leaves the rest as egui drew it. Set
//! `RUST_GLASS_EGUI_RGBA` to a file name to keep the picture as raw RGBA
//! (480 by 320). Skips when no GPU, not even a software one, is found.

use rust_glass::prelude::*;
use rust_glass::wgpu;
use rust_glass::{FrameInput, Material};
use rust_glass_egui::EguiGlass;

const W: u32 = 480;
const H: u32 = 320;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    pollster::block_on(adapter.request_device(&Default::default())).ok()
}

/// An egui frame with stripes of color and some text.
fn egui_frame(egui_ctx: &egui::Context) -> (Vec<egui::ClippedPrimitive>, egui::TexturesDelta) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(W as f32, H as f32))),
        ..Default::default()
    };
    let out = egui_ctx.run_ui(input, |ui| {
        let painter = ui.painter().clone();
        for i in 0..(W / 16) {
            let color = if i % 2 == 0 {
                egui::Color32::from_rgb(30, 60, 200)
            } else {
                egui::Color32::from_rgb(240, 120, 30)
            };
            let r = egui::Rect::from_min_size(egui::pos2(i as f32 * 16.0, 0.0), egui::vec2(8.0, H as f32));
            painter.rect_filled(r, 0.0, color);
        }
        ui.heading("egui under glass");
        let _ = ui.button("An egui button");
    });
    let prims = egui_ctx.tessellate(out.shapes, out.pixels_per_point);
    (prims, out.textures_delta)
}

fn render(glass: bool) -> Option<Vec<u8>> {
    let (device, queue) = device()?;
    let egui_ctx = egui::Context::default();
    let mut eg = EguiGlass::new(&device, &queue, FORMAT);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    for frame in 0..3 {
        let (prims, textures) = egui_frame(&egui_ctx);
        let input = FrameInput::new((W, H), 1.0, frame as f64 / 60.0, &[]);
        eg.run(&device, input, |ctx, _| {
            if glass {
                let layer = ctx.layer(Id::new("glass"), Order::Content);
                let mut g = Glass::new(rect(240.0, 120.0, 200.0, 140.0), 36.0, Material::CLEAR);
                ctx.prepare_glass(Id::new("glass"), &mut g, false);
                ctx.painter(layer, Rect::EVERYTHING).glass(&g);
            }
        });
        eg.render(&device, &queue, &prims, &textures, 1.0, &view, W, H);
    }
    let row = (W * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
    );
    queue.submit([enc.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = buffer.slice(..).get_mapped_range().ok()?;
    let mut out = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        let s = (y * row) as usize;
        out.extend_from_slice(&data[s..s + (W * 4) as usize]);
    }
    Some(out)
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
fn glass_bends_the_egui_frame_inside_its_outline_only() {
    let (Some(with), Some(without)) = (render(true), render(false)) else {
        eprintln!("skipped, no GPU");
        return;
    };
    if let Ok(path) = std::env::var("RUST_GLASS_EGUI_RGBA") {
        std::fs::write(path, &with).unwrap();
    }
    // egui drew its stripes: the frame without glass is not empty.
    let stripes = diff(&without, &vec![0; without.len()], rect(0.0, 280.0, 480.0, 40.0));
    assert!(stripes > 40.0, "egui drew nothing: {stripes}");
    // The edge of the glass bends the stripes.
    let edge = diff(&with, &without, rect(244.0, 170.0, 14.0, 40.0));
    assert!(edge > 8.0, "glass does not bend the egui frame: {edge}");
    // Away from the glass the egui frame is untouched.
    let away = diff(&with, &without, rect(20.0, 200.0, 160.0, 100.0));
    assert!(away < 1.0, "glass changed the egui frame outside it: {away}");
}
