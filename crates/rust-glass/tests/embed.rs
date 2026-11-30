//! Draws rust-glass into textures of an app that owns its device, with the
//! app's own texture behind the glass. Needs a GPU; skipped without one.

use rust_glass::prelude::*;
use rust_glass::wgpu;
use rust_glass::{FrameInput, GlassRenderer};

const W: u32 = 256;
const H: u32 = 192;

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
        ..Default::default()
    }))
    .ok()
}

fn texture(device: &wgpu::Device, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage,
        view_formats: &[],
    })
}

/// Fills `t` with one color, the way an app would draw its scene.
fn clear(device: &wgpu::Device, queue: &wgpu::Queue, t: &wgpu::Texture, c: wgpu::Color) {
    let view = t.create_view(&Default::default());
    let mut enc = device.create_command_encoder(&Default::default());
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(c), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    });
    queue.submit([enc.finish()]);
}

fn read(device: &wgpu::Device, queue: &wgpu::Queue, t: &wgpu::Texture) -> Vec<u8> {
    let row = (W * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        t.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
    );
    queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let view = buf.slice(..).get_mapped_range().unwrap();
    let mut out = Vec::new();
    for y in 0..H {
        let a = (y * row) as usize;
        out.extend_from_slice(&view[a..a + (W * 4) as usize]);
    }
    out
}

fn pixel(px: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

#[test]
fn glass_over_an_app_texture() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU, skipped");
        return;
    };
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    let scene = texture(&device, usage);
    let target = texture(&device, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
    let target_view = target.create_view(&Default::default());
    clear(&device, &queue, &scene, wgpu::Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });

    let mut glass = GlassRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut ctx = Context::new();
    ctx.quality = Quality::Full;
    let id = ctx.add_texture(scene.create_view(&Default::default()));
    let mut ui = |ctx: &mut Context, _: &FrameInfo| {
        let whole = rect(0.0, 0.0, 1.0, 1.0);
        let screen = ctx.screen.expand(64.0);
        ctx.background().image(screen, 0.0, id, whole, Color::WHITE);
        Panel::new("hud", rect(96.0, 64.0, 128.0, 96.0)).show(ctx, |ui| {
            ui.label("HUD");
        });
    };
    let mut frame = |glass: &mut GlassRenderer, ctx: &mut Context, t: f64| {
        glass.run_ui(ctx, FrameInput::new((W, H), 1.0, t, &[]), &mut ui);
        glass.render(ctx, &target_view, W, H);
    };
    for i in 0..30 {
        frame(&mut glass, &mut ctx, i as f64 / 60.0);
    }
    let px = read(&device, &queue, &target);
    // Outside the panel the app's red scene shows as it is.
    let out = pixel(&px, 20, 20);
    assert!(out[0] > 240 && out[1] < 16 && out[2] < 16, "{out:?}");
    // On the panel the glass tints and lightens the red.
    let on = pixel(&px, 180, 150);
    assert!(on != out && on[0] > 100, "{on:?}");

    // The app draws a new scene; after texture_changed the window follows.
    clear(&device, &queue, &scene, wgpu::Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 });
    ctx.texture_changed(id);
    assert!(glass.wants_frame(&mut ctx));
    frame(&mut glass, &mut ctx, 1.0);
    let px = read(&device, &queue, &target);
    let out = pixel(&px, 20, 20);
    assert!(out[2] > 240 && out[0] < 16, "{out:?}");
}
