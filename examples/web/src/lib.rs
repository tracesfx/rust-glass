//! rust-glass in the browser. A winit window draws into a canvas, wgpu runs
//! on WebGPU, and `GlassRenderer` draws the interface. The browser has no
//! system fonts, so the page brings its own.
//!
//! Build with `examples/web/build.sh`; on targets other than `wasm32` this
//! crate is empty.

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    use rust_glass::prelude::*;
    use rust_glass::wgpu;
    use rust_glass::{FrameInput, GlassRenderer, HostCommand, Waker, WinitInput, cursor_icon};
    use wasm_bindgen::prelude::*;
    use web_time::Instant;
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};
    use winit::window::{Window, WindowId};

    const SANS: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
    const SANS_BOLD: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");

    /// What the demo remembers between frames.
    struct Demo {
        level: f32,
        on: bool,
        period: usize,
        tab: usize,
        presses: u32,
        shape: usize,
    }

    impl Demo {
        fn ui(&mut self, ctx: &mut Context, time: f64) {
            backdrop(ctx, time as f32);
            let screen = ctx.screen;

            // Glass in any shape, floating over the backdrop.
            let t = time as f32;
            let c = vec2(screen.max.x - 190.0, screen.min.y + 170.0 + 12.0 * (t * 0.8).sin());
            let square = Rect::from_center_size(c, Vec2::splat(190.0));
            let shape = match self.shape {
                0 => GlassShape::star(square, 5, 0.5, 10.0),
                1 => GlassShape::ellipse(square.shrink2(vec2(0.0, 30.0))),
                2 => GlassShape::icon(square, Icon::Heart),
                _ => GlassShape::regular_polygon(square, 6, 18.0),
            };
            let layer = ctx.layer(Id::new("shape"), Order::Content);
            let mut glass = Glass::group(vec![shape], Material::CLEAR);
            ctx.prepare_glass(Id::new("shape"), &mut glass, false);
            ctx.painter(layer, Rect::EVERYTHING).glass(&glass);

            let panel = Rect::from_min_size(screen.min + vec2(24.0, 24.0), vec2(340.0, 360.0));
            Panel::new("web panel", panel).padding(20.0).show(ctx, |ui| {
                ui.heading("rust-glass on the web");
                ui.secondary("WebGPU, a canvas and GlassRenderer.");
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Press me").icon(Icon::Star)).clicked() {
                        self.presses += 1;
                    }
                    ui.label(&format!("{} presses", self.presses));
                });
                ui.toggle(&mut self.on, "Glass switch");
                ui.add(Slider::new(&mut self.level, 0.0..=1.0).width(296.0));
                ui.segmented(&mut self.period, &["Day", "Week", "Month"]);
                ui.caption("Shape on the right");
                ui.add(
                    Segmented::new(&mut self.shape, &["Star", "Ellipse", "Heart", "Hexagon"]).width(296.0),
                );
            });

            let tabs = [(Icon::Home, "Home"), (Icon::Search, "Search"), (Icon::Gear, "Settings")];
            let center = vec2(screen.center().x, screen.max.y - 56.0);
            TabBar::new(&mut self.tab, &tabs).show_at(ctx, Id::new("tabs"), center);
        }
    }

    /// A slow gradient with bright drops drifting across it, for the glass to
    /// bend.
    fn backdrop(ctx: &mut Context, t: f32) {
        let screen = ctx.screen;
        let mut p = ctx.background();
        let hue = 0.58 + 0.04 * (t * 0.1).sin();
        p.gradient(
            screen.expand(64.0),
            0.0,
            Color::from_hsv(hue, 0.55, 0.55),
            Color::from_hsv(hue + 0.25, 0.65, 0.35),
            vec2(1.0, 0.7),
        );
        for i in 0..9 {
            let k = i as f32;
            let x = screen.min.x + screen.width() * (0.08 + 0.11 * k) + 40.0 * (t * 0.4 + k).sin();
            let y = screen.min.y
                + screen.height() * (0.25 + 0.5 * ((k * 1.7).sin() * 0.5 + 0.5))
                + 30.0 * (t * 0.3 + k * 2.0).cos();
            let d = 70.0 + 30.0 * (k * 0.9).cos();
            let color = Color::from_hsv(0.1 * k + 0.05 * t.sin(), 0.7, 1.0).alpha(0.9);
            p.fill(Rect::from_center_size(vec2(x, y), Vec2::splat(d)), Corner::Capsule, color);
        }
        // Stripes near the bottom, so the bend of the tab bar shows.
        let band = Rect { min: vec2(screen.min.x, screen.max.y - 120.0), max: screen.max };
        let mut x = band.min.x;
        let mut i = 0;
        while x < band.max.x {
            let c = if i % 2 == 0 { Color::white(0.22) } else { Color::black(0.18) };
            p.fill(Rect::from_min_size(vec2(x, band.min.y), vec2(10.0, band.height())), 0.0, c);
            x += 10.0;
            i += 1;
        }
    }

    struct Live {
        /// Kept for as long as the GPU is used: when the instance is gone,
        /// Chrome refuses to map buffers, which rust-glass needs to measure
        /// what lies behind glass.
        _instance: wgpu::Instance,
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        device: wgpu::Device,
        queue: wgpu::Queue,
        glass: GlassRenderer,
        /// With `?capture`, frames go into this texture instead of the
        /// canvas, so they can be read back.
        offscreen: Option<wgpu::Texture>,
    }

    struct WebApp {
        window: Option<Arc<Window>>,
        /// Filled in by the async GPU setup.
        live: Rc<RefCell<Option<Live>>>,
        ctx: Context,
        input: WinitInput,
        demo: Demo,
        start: Instant,
        frames: u64,
        /// With `?capture` in the address, the frame to read back.
        capture: Option<u64>,
    }

    impl WebApp {
        fn frame(&mut self) {
            let mut live = self.live.borrow_mut();
            let Some(l) = live.as_mut() else { return };
            let size = l.window.inner_size();
            if size.width == 0 || size.height == 0 {
                return;
            }
            if (size.width, size.height) != (l.config.width, l.config.height) {
                l.config.width = size.width;
                l.config.height = size.height;
                l.surface.configure(&l.device, &l.config);
            }
            let events = self.input.take_events();
            let time = self.start.elapsed().as_secs_f64();
            let input =
                FrameInput::new((size.width, size.height), l.window.scale_factor() as f32, time, &events);
            let demo = &mut self.demo;
            l.glass.run_ui(&mut self.ctx, input, |ctx, _| demo.ui(ctx, time));
            self.frames += 1;
            if let Some(t) = &l.offscreen {
                if t.size().width != size.width || t.size().height != size.height {
                    l.offscreen = Some(offscreen(&l.device, l.config.format, size.width, size.height));
                }
                let t = l.offscreen.as_ref().expect("an offscreen target");
                l.glass.render(&mut self.ctx, &t.create_view(&Default::default()), size.width, size.height);
                if self.capture == Some(self.frames) {
                    capture(l, size.width, size.height);
                }
            } else {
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
                l.queue.present(frame);
            }
            l.window.set_cursor(cursor_icon(self.ctx.cursor));
            for c in std::mem::take(&mut self.ctx.host_commands) {
                if let HostCommand::Copy(text) = c {
                    self.input.copy_text(text);
                }
            }
            // The backdrop moves all the time.
            l.window.request_redraw();
        }
    }

    impl ApplicationHandler for WebApp {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.window.is_some() {
                return;
            }
            let attrs = Window::default_attributes().with_title("rust-glass").with_append(true);
            let window = Arc::new(el.create_window(attrs).expect("a canvas"));
            self.window = Some(window.clone());
            let w = window.clone();
            self.ctx.set_waker(Waker::new(move || w.request_redraw()));
            let live = self.live.clone();
            let capture = self.capture.is_some();
            wasm_bindgen_futures::spawn_local(async move {
                match setup(window.clone(), capture).await {
                    Ok(l) => {
                        *live.borrow_mut() = Some(l);
                        window.request_redraw();
                    }
                    Err(e) => log(&format!("rust-glass: {e}")),
                }
            });
        }

        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let Some(window) = self.window.clone() else { return };
            match event {
                WindowEvent::RedrawRequested => self.frame(),
                ev => {
                    if self.input.on_window_event(&ev, window.scale_factor()) {
                        window.request_redraw();
                    }
                }
            }
        }
    }

    /// Asks the browser for a WebGPU adapter and device, which is async on
    /// the web, and sets up the canvas surface and the renderer.
    async fn setup(window: Arc<Window>, capture: bool) -> Result<Live, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::BROWSER_WEBGPU;
        let instance = wgpu::Instance::new(desc);
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no WebGPU adapter: {e}"))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no WebGPU device: {e}"))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the canvas does not support WebGPU")?;
        // Images are drawn as stored, so the target is a format without sRGB.
        config.format = config.format.remove_srgb_suffix();
        // Some headless browsers lose their GPU connection once a canvas is
        // presented, so a capture run leaves the canvas alone.
        let offscreen = if capture {
            Some(offscreen(&device, config.format, config.width, config.height))
        } else {
            surface.configure(&device, &config);
            None
        };
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| log(&format!("rust-glass: WebGPU error: {e}"))));
        let glass = GlassRenderer::new(&device, &queue, config.format);
        let info = adapter.get_info();
        log(&format!("rust-glass: rendering on {} ({:?})", info.name, info.backend));
        Ok(Live { _instance: instance, window, surface, config, device, queue, glass, offscreen })
    }

    /// The frame to read back: 120, or the number after `?capture=`, when
    /// the address asks for it.
    fn capture_frame() -> Option<u64> {
        let search = web_sys::window()?.location().search().ok()?;
        let rest = search.strip_prefix("?capture")?;
        Some(rest.strip_prefix('=').and_then(|n| n.parse().ok()).unwrap_or(120))
    }

    /// A render target that can be read back.
    fn offscreen(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Reads back the frame just drawn into the offscreen target, for
    /// automated checks. The pixels land in `window.__capture` as
    /// `{ width, height, format, rgba }`, with BGRA turned into RGBA.
    fn capture(l: &Live, width: u32, height: u32) {
        let format = l.config.format;
        let texture = l.offscreen.as_ref().expect("an offscreen target");
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = l.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture"),
            size: (row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = l.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        l.queue.submit([enc.finish()]);
        let bgra = matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let mapped = buffer.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            if let Err(e) = r {
                log(&format!("rust-glass: capture failed: {e}"));
                return;
            }
            let Ok(data) = mapped.slice(..).get_mapped_range() else { return };
            let mut rgba = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height {
                let start = (y * row) as usize;
                rgba.extend_from_slice(&data[start..start + (width * 4) as usize]);
            }
            if bgra {
                for px in rgba.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
            }
            let out = js_sys::Object::new();
            let set = |k: &str, v: &JsValue| {
                let _ = js_sys::Reflect::set(&out, &k.into(), v);
            };
            set("width", &width.into());
            set("height", &height.into());
            set("format", &format!("{format:?}").into());
            set("rgba", &js_sys::Uint8Array::from(rgba.as_slice()).into());
            if let Some(w) = web_sys::window() {
                let _ = js_sys::Reflect::set(&w, &"__capture".into(), &out);
            }
            log(&format!("rust-glass: captured {width}x{height} {format:?}"));
        });
    }

    fn log(text: &str) {
        web_sys::console::log_1(&text.into());
    }

    #[wasm_bindgen(start)]
    pub fn start() {
        // Panics go to the console of the browser.
        std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
        let el = EventLoop::new().expect("an event loop");
        // No system fonts in the browser: the page brings its own.
        let ctx = Context::with_fonts(vec![SANS.to_vec(), SANS_BOLD.to_vec()]);
        let app = WebApp {
            window: None,
            live: Rc::new(RefCell::new(None)),
            ctx,
            input: WinitInput::new(),
            demo: Demo { level: 0.6, on: true, period: 1, tab: 0, presses: 0, shape: 0 },
            start: Instant::now(),
            frames: 0,
            capture: capture_frame(),
        };
        el.spawn_app(app);
    }
}
