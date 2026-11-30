//! Draws rust-glass into a texture of your own wgpu app: a game, an editor
//! with its own window, or any program that already has a device.
//!
//! [`run`](crate::run) owns a window and an event loop. [`GlassRenderer`]
//! owns neither. You pass it your device and queue, run a frame of UI with
//! the input you collected, and render into a texture view you choose:
//!
//! ```no_run
//! use rust_glass::embed::{FrameInput, GlassRenderer};
//! use rust_glass::wgpu;
//! use rust_glass::prelude::*;
//!
//! fn frame(
//!     glass: &mut GlassRenderer,
//!     ctx: &mut Context,
//!     scene: ImageId,
//!     target: &wgpu::TextureView,
//!     (width, height): (u32, u32),
//!     time: f64,
//! ) {
//!     let input = FrameInput::new((width, height), 1.0, time, &[]);
//!     glass.run_ui(ctx, input, |ctx, _| {
//!         // Your 3D scene, drawn first so the glass bends it.
//!         let screen = ctx.screen;
//!         ctx.background().image(screen, 0.0, scene, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
//!         Panel::new("hud", rect(20.0, 20.0, 240.0, 64.0)).show(ctx, |ui| {
//!             ui.label("Health 100");
//!         });
//!     });
//!     glass.render(ctx, target, width, height);
//! }
//! ```
//!
//! Glass bends what is drawn below it in the same frame. To float glass over
//! a scene of your own, render the scene into a texture, add it once with
//! [`Context::add_texture`], draw it as the background as above, and call
//! [`Context::texture_changed`] whenever you drew into it.

use crate::app::{App, FrameInfo, FrameTimes, Peaks, run_ui};
use crate::context::Context;
use crate::geometry::{Vec2, vec2};
use crate::gpu::Renderer;
use crate::input::Event;

/// What a frame needs to know about the place it is drawn in.
#[derive(Clone, Copy, Debug)]
pub struct FrameInput<'a> {
    /// Size of the target in pixels.
    pub size: (u32, u32),
    /// Pixels per point, the scale factor of the display.
    pub pixels_per_point: f32,
    /// Seconds since a start of your choice. Springs move with it, so it must
    /// not go backwards.
    pub time: f64,
    /// Input since the last frame. [`WinitInput`](crate::WinitInput) makes
    /// these from winit events.
    pub events: &'a [Event],
}

impl<'a> FrameInput<'a> {
    /// Collects the input of one frame.
    pub fn new(size: (u32, u32), pixels_per_point: f32, time: f64, events: &'a [Event]) -> Self {
        Self { size, pixels_per_point, time, events }
    }

    /// The size in points.
    pub fn size_points(&self) -> Vec2 {
        vec2(self.size.0 as f32, self.size.1 as f32) / self.pixels_per_point
    }
}

struct FnApp<F>(F);

impl<F: FnMut(&mut Context, &FrameInfo)> App for FnApp<F> {
    fn update(&mut self, ctx: &mut Context, info: &FrameInfo) {
        (self.0)(ctx, info);
    }
}

/// Renders rust-glass into textures of an app that owns its device.
///
/// One renderer belongs to one [`Context`] and one output format. See the
/// [module documentation](self) for a whole frame.
pub struct GlassRenderer {
    renderer: Renderer,
    device: wgpu::Device,
    info: FrameInfo,
    peaks: Peaks,
    last_time: Option<f64>,
    ui_ms: f32,
}

impl std::fmt::Debug for GlassRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlassRenderer").field("info", &self.info).finish_non_exhaustive()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn now() -> Option<std::time::Instant> {
    Some(std::time::Instant::now())
}
#[cfg(target_arch = "wasm32")]
fn now() -> Option<()> {
    None
}
#[cfg(not(target_arch = "wasm32"))]
fn elapsed_ms(t: Option<std::time::Instant>) -> f32 {
    t.map_or(0.0, |t| t.elapsed().as_secs_f32() * 1000.0)
}
#[cfg(target_arch = "wasm32")]
fn elapsed_ms(_: Option<()>) -> f32 {
    0.0
}

impl GlassRenderer {
    /// Makes a renderer that draws into textures of `output_format`.
    ///
    /// The device needs the default limits of wgpu. GPU timings in
    /// [`FrameInfo`] need `Features::TIMESTAMP_QUERY`; without it they are
    /// `None`.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, output_format: wgpu::TextureFormat) -> Self {
        Self {
            renderer: Renderer::with_device(device, queue, output_format),
            device: device.clone(),
            info: FrameInfo::default(),
            peaks: Peaks::default(),
            last_time: None,
            ui_ms: 0.0,
        }
    }

    /// Runs one frame of `app`, as the window of [`run`](crate::run) does.
    pub fn run_app(&mut self, ctx: &mut Context, input: FrameInput<'_>, app: &mut dyn App) {
        let stats = self.renderer.poll_stats();
        ctx.apply_stats(stats);
        let t = now();
        run_ui(ctx, app, &self.info, input.size_points(), input.pixels_per_point, input.time, input.events);
        self.ui_ms = elapsed_ms(t);
        let interval = self.last_time.map_or(0.0, |l| ((input.time - l) * 1000.0) as f32);
        self.last_time = Some(input.time);
        self.info.interval_ms = interval;
    }

    /// Runs one frame of UI code. `ui` describes the whole interface, like
    /// [`App::update`].
    pub fn run_ui(
        &mut self,
        ctx: &mut Context,
        input: FrameInput<'_>,
        ui: impl FnMut(&mut Context, &FrameInfo),
    ) {
        self.run_app(ctx, input, &mut FnApp(ui));
    }

    /// Renders the frame described last into `target`, which is `width` by
    /// `height` pixels and in the format given to [`Self::new`]. It covers
    /// the whole target. The work is submitted to the queue.
    pub fn render(&mut self, ctx: &mut Context, target: &wgpu::TextureView, width: u32, height: u32) {
        self.renderer.sync(ctx);
        let t = now();
        self.renderer.render(&ctx.paint.data, target, width.max(1), height.max(1));
        let encode_ms = elapsed_ms(t);
        let smooth = |old: f32, new: f32| if old == 0.0 { new } else { old * 0.9 + new * 0.1 };
        self.info.ui_ms = smooth(self.info.ui_ms, self.ui_ms);
        self.info.encode_ms = smooth(self.info.encode_ms, encode_ms);
        self.info.gpu = self.renderer.frame_stats;
        let last = FrameTimes {
            ui_ms: self.ui_ms,
            encode_ms,
            gpu_ms: self.info.gpu.gpu_ms_last,
            interval_ms: self.info.interval_ms,
        };
        self.info.last = last;
        self.info.peak = self.peaks.add(self.last_time.unwrap_or(0.0), last);
    }

    /// Returns `true` when `ctx` wants another frame: an animation runs or
    /// input is still being handled. When it is `false`, check
    /// [`Context::repaint_deadline`] for a frame asked for later.
    pub fn wants_frame(&mut self, ctx: &mut Context) -> bool {
        let stats = self.renderer.poll_stats();
        let changed = ctx.apply_stats(stats);
        changed || ctx.wants_repaint()
    }

    /// Returns `true` while measurements of glass backdrops are on their way
    /// from the GPU. Poll [`Self::wants_frame`] again shortly when it is.
    pub fn stats_pending(&self) -> bool {
        self.renderer.stats_pending()
    }

    /// Timings and counts of recent frames.
    pub fn frame_info(&self) -> &FrameInfo {
        &self.info
    }

    /// Draws every frame in full when `on`, instead of only the part that
    /// changed. The target is always covered in full either way, since the
    /// renderer keeps the picture in a texture of its own; use this to time
    /// whole frames.
    pub fn set_full_redraw(&mut self, on: bool) {
        self.renderer.set_full_redraw(on);
    }

    /// Draws the inside of large blurred glass at half resolution when `on`,
    /// the default.
    pub fn set_half_resolution(&mut self, on: bool) {
        self.renderer.set_half_resolution(on);
    }

    /// Draws everything again on the next frame.
    pub fn invalidate(&mut self) {
        self.renderer.invalidate();
    }

    /// The device the renderer was made with.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
}
