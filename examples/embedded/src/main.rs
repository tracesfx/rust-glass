//! A wgpu app that owns its window, event loop and scene, and draws a
//! rust-glass HUD over the scene with `GlassRenderer`.
//!
//! The scene is rendered into a texture of its own. rust-glass draws that
//! texture as its background, so the glass bends the moving scene.

use std::sync::Arc;
use std::time::Instant;

use rust_glass::prelude::*;
use rust_glass::wgpu;
use rust_glass::winit::application::ApplicationHandler;
use rust_glass::winit::event::WindowEvent;
use rust_glass::winit::event_loop::{ActiveEventLoop, EventLoop};
use rust_glass::winit::window::{Window, WindowId};
use rust_glass::{FrameInput, GlassRenderer, HostCommand, Waker, WinitInput, cursor_icon};

const SCENE: &str = r#"
struct Time { t: f32, aspect: f32 }
@group(0) @binding(0) var<uniform> u: Time;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

// Moving color bands, something for the glass to bend.
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = pos.xy / 400.0;
    let a = sin(p.x * 3.0 + u.t) + sin(p.y * 4.0 - u.t * 1.3) + sin((p.x + p.y) * 2.0 + u.t * 0.7);
    let c = 0.5 + 0.5 * cos(vec3f(0.0, 2.1, 4.2) + a * 1.5 + u.t * 0.2);
    return vec4f(c, 1.0);
}
"#;

struct Scene {
    pipe: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    texture: wgpu::Texture,
}

impl Scene {
    fn new(device: &wgpu::Device, w: u32, h: u32) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(SCENE.into()),
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        Self { pipe, uniform, group, texture: Self::texture(device, w, h) }
    }

    fn texture(device: &wgpu::Device, w: u32, h: u32) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene"),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    }

    fn draw(&self, device: &wgpu::Device, queue: &wgpu::Queue, t: f32) {
        queue.write_buffer(&self.uniform, 0, &[t.to_ne_bytes(), 1f32.to_ne_bytes()].concat());
        let view = self.texture.create_view(&Default::default());
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            rp.set_pipeline(&self.pipe);
            rp.set_bind_group(0, &self.group, &[]);
            rp.draw(0..3, 0..1);
        }
        queue.submit([enc.finish()]);
    }
}

/// The part of the app that rust-glass draws.
struct Hud {
    paused: bool,
    speed: f32,
    tab: usize,
}

impl Hud {
    fn ui(&mut self, ctx: &mut Context, scene: ImageId, fps: f32) {
        let screen = ctx.screen;
        ctx.background().image(screen.expand(64.0), 0.0, scene, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);

        Panel::new("hud", rect(24.0, 24.0, 280.0, 190.0)).padding(18.0).show(ctx, |ui| {
            ui.heading("Your scene");
            ui.secondary(&format!("{fps:.0} frames per second"));
            ui.toggle(&mut self.paused, "Paused");
            ui.label("Speed");
            ui.slider(&mut self.speed, 0.1..=3.0);
        });
        let tabs = [(Icon::Home, "Scene"), (Icon::Gear, "Settings"), (Icon::User, "Profile")];
        let center = vec2(screen.center().x, screen.max.y - 56.0);
        TabBar::new(&mut self.tab, &tabs).show_at(ctx, Id::new("tabs"), center);
    }
}

struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    scene: Scene,
    scene_id: ImageId,
    glass: GlassRenderer,
}

struct EmbeddedApp {
    live: Option<Live>,
    ctx: Context,
    input: WinitInput,
    hud: Hud,
    start: Instant,
    scene_time: f32,
    last: Instant,
    fps: f32,
}

impl EmbeddedApp {
    fn create(&mut self, el: &ActiveEventLoop) -> Live {
        let window = Arc::new(
            el.create_window(Window::default_attributes().with_title("Embedded rust-glass")).unwrap(),
        );
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .unwrap();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
            required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .unwrap();
        let size = window.inner_size();
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).unwrap();
        // Images are drawn as stored, so the target is a format without sRGB.
        config.format = config.format.remove_srgb_suffix();
        surface.configure(&device, &config);
        let scene = Scene::new(&device, config.width, config.height);
        let scene_id = self.ctx.add_texture(scene.texture.create_view(&Default::default()));
        let glass = GlassRenderer::new(&device, &queue, config.format);
        let w = window.clone();
        self.ctx.set_waker(Waker::new(move || w.request_redraw()));
        Live { window, surface, config, device, queue, scene, scene_id, glass }
    }

    fn frame(&mut self) {
        let Some(l) = &mut self.live else { return };
        let size = l.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if (size.width, size.height) != (l.config.width, l.config.height) {
            l.config.width = size.width;
            l.config.height = size.height;
            l.surface.configure(&l.device, &l.config);
            l.scene.texture = Scene::texture(&l.device, size.width, size.height);
            self.ctx.replace_texture(l.scene_id, l.scene.texture.create_view(&Default::default()));
        }
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        self.fps = self.fps * 0.95 + (1.0 / dt.max(1e-3)) * 0.05;
        if !self.hud.paused {
            self.scene_time += dt * self.hud.speed;
            l.scene.draw(&l.device, &l.queue, self.scene_time);
            self.ctx.texture_changed(l.scene_id);
        }

        let events = self.input.take_events();
        let ppp = l.window.scale_factor() as f32;
        let input =
            FrameInput::new((size.width, size.height), ppp, self.start.elapsed().as_secs_f64(), &events);
        let (hud, id, fps) = (&mut self.hud, l.scene_id, self.fps);
        l.glass.run_ui(&mut self.ctx, input, |ctx, _| hud.ui(ctx, id, fps));

        let frame = match l.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => {
                l.surface.configure(&l.device, &l.config);
                l.window.request_redraw();
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        l.glass.render(&mut self.ctx, &view, size.width, size.height);
        l.window.pre_present_notify();
        l.queue.present(frame);

        l.window.set_cursor(cursor_icon(self.ctx.cursor));
        for c in std::mem::take(&mut self.ctx.host_commands) {
            if let HostCommand::Copy(text) = c {
                self.input.copy_text(text);
            }
        }
        // The scene moves all the time; the UI alone would go idle.
        if !self.hud.paused || l.glass.wants_frame(&mut self.ctx) {
            l.window.request_redraw();
        }
    }
}

impl ApplicationHandler for EmbeddedApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.live.is_none() {
            self.live = Some(self.create(el));
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(l) = &self.live else { return };
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.frame(),
            ev => {
                if self.input.on_window_event(&ev, l.window.scale_factor()) {
                    l.window.request_redraw();
                }
            }
        }
    }
}

fn main() {
    let el = EventLoop::new().unwrap();
    let mut app = EmbeddedApp {
        live: None,
        ctx: Context::new(),
        input: WinitInput::new(),
        hud: Hud { paused: false, speed: 1.0, tab: 0 },
        start: Instant::now(),
        scene_time: 0.0,
        last: Instant::now(),
        fps: 60.0,
    };
    el.run_app(&mut app).unwrap();
}
