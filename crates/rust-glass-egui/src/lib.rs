//! Liquid Glass from rust-glass over an egui interface.
//!
//! egui draws everything in one render pass, and glass has to see what lies
//! below it. [`EguiGlass`] therefore renders a frame in two steps: egui's
//! output goes into a texture through [`egui_wgpu`], and rust-glass draws
//! that texture as its backdrop and its own glass over it. Glass bends and
//! blurs the egui widgets under it, and adapts its light or dark look to
//! them.
//!
//! A frame:
//!
//! 1. Run egui as usual and tessellate its output.
//! 2. Call [`EguiGlass::run`] with the events of the frame and a closure
//!    that draws the glass part of the UI with rust-glass.
//! 3. Call [`EguiGlass::render`] with egui's paint jobs and texture changes
//!    and the view to draw into.
//!
//! Input: give rust-glass every event, and egui only the pointer events
//! that rust-glass does not want ([`EguiGlass::wants_pointer`]), so a click
//! on glass does not also reach the egui widget under it.
//!
//! This is the first step of the plan in the roadmap: egui content is always
//! below the glass. Glass widgets inside egui's own layout, with egui
//! drawing over glass, need a renderer that takes egui's paint jobs in
//! order and is not part of this crate yet.

use rust_glass::wgpu;
use rust_glass::{Color, Context, FrameInfo, FrameInput, GlassRenderer, ImageId, rect};

pub use egui_wgpu::ScreenDescriptor;

/// Draws egui and rust-glass glass over it into one target.
pub struct EguiGlass {
    egui: egui_wgpu::Renderer,
    glass: GlassRenderer,
    /// The rust-glass state: theme, widgets, springs.
    pub ctx: Context,
    format: wgpu::TextureFormat,
    layer: Option<Layer>,
}

/// The texture egui draws into, which rust-glass shows as its backdrop.
struct Layer {
    texture: wgpu::Texture,
    image: ImageId,
}

impl std::fmt::Debug for EguiGlass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EguiGlass").field("format", &self.format).finish_non_exhaustive()
    }
}

impl EguiGlass {
    /// Makes the renderers for targets of `format`, which must be a format
    /// without `Srgb`, as rust-glass writes colors as stored
    /// (`format.remove_srgb_suffix()`).
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self::with_context(device, queue, format, Context::new())
    }

    /// Like [`Self::new`], with a rust-glass context of your own, for
    /// example one made with [`Context::with_fonts`].
    pub fn with_context(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        ctx: Context,
    ) -> Self {
        Self {
            egui: egui_wgpu::Renderer::new(device, format, egui_wgpu::RendererOptions::default()),
            glass: GlassRenderer::new(device, queue, format),
            ctx,
            format,
            layer: None,
        }
    }

    /// The egui renderer, for registering textures of your own with egui.
    pub fn egui_renderer(&mut self) -> &mut egui_wgpu::Renderer {
        &mut self.egui
    }

    /// The rust-glass renderer, for its frame timings and quality settings.
    pub fn glass_renderer(&mut self) -> &mut GlassRenderer {
        &mut self.glass
    }

    /// Runs one frame of the glass UI. The egui frame is its backdrop; `ui`
    /// draws on top of it, like [`App::update`](rust_glass::App::update).
    /// Call it before [`Self::render`] in every frame.
    pub fn run(
        &mut self,
        device: &wgpu::Device,
        input: FrameInput<'_>,
        mut ui: impl FnMut(&mut Context, &FrameInfo),
    ) {
        let (w, h) = (input.size.0.max(1), input.size.1.max(1));
        let stale = self.layer.as_ref().is_none_or(|l| l.texture.size() != extent(w, h));
        if stale {
            let texture = layer_texture(device, self.format, w, h);
            let view = texture.create_view(&Default::default());
            let image = match self.layer.take() {
                Some(old) => {
                    self.ctx.replace_texture(old.image, view);
                    old.image
                }
                None => self.ctx.add_texture(view),
            };
            self.layer = Some(Layer { texture, image });
        }
        let image = self.layer.as_ref().map(|l| l.image).expect("the egui layer");
        // egui draws a new picture every frame it is asked to.
        self.ctx.texture_changed(image);
        self.glass.run_ui(&mut self.ctx, input, |ctx, info| {
            let screen = ctx.screen;
            ctx.background().image(screen, 0.0, image, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
            ui(ctx, info);
        });
    }

    /// Renders egui's `paint_jobs` into the backdrop, after applying
    /// `textures`, and then the glass over it into `target`, which is
    /// `width` by `height` pixels. The work is submitted to `queue`.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        paint_jobs: &[egui::ClippedPrimitive],
        textures: &egui::TexturesDelta,
        pixels_per_point: f32,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        let Some(layer) = &self.layer else { return };
        for (id, deltas) in &textures.set {
            for delta in deltas {
                self.egui.update_texture(device, queue, *id, delta);
            }
        }
        let screen = ScreenDescriptor { size_in_pixels: [width.max(1), height.max(1)], pixels_per_point };
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("egui") });
        let extra = self.egui.update_buffers(device, queue, &mut encoder, paint_jobs, &screen);
        {
            let view = layer.texture.create_view(&Default::default());
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.egui.render(&mut pass.forget_lifetime(), paint_jobs, &screen);
        }
        queue.submit(extra.into_iter().chain([encoder.finish()]));
        for id in &textures.free {
            self.egui.free_texture(id);
        }
        self.glass.render(&mut self.ctx, target, width, height);
    }

    /// Returns `true` when the pointer is over glass that takes input, or a
    /// press on glass is still held. Keep pointer events from egui then.
    pub fn wants_pointer(&self) -> bool {
        self.ctx.wants_pointer()
    }

    /// Returns `true` when a glass widget has the keyboard focus. Keep key
    /// events from egui then.
    pub fn wants_keyboard(&self) -> bool {
        self.ctx.wants_keyboard()
    }

    /// Returns `true` when the glass UI animates and wants another frame.
    pub fn wants_frame(&mut self) -> bool {
        self.glass.wants_frame(&mut self.ctx)
    }
}

fn extent(w: u32, h: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }
}

fn layer_texture(device: &wgpu::Device, format: wgpu::TextureFormat, w: u32, h: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("egui layer"),
        size: extent(w, h),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}
