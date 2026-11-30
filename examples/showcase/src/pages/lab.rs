//! Glass Studio: a lens to drag over the wallpaper, a slider for every
//! parameter of the material being edited, the theme settings, a preview on
//! real controls, and export as Rust or TOML.
//!
//! The material being edited is the lens of this page, one of the preset
//! fields of the theme or the material of a role. Presets and roles change
//! `ctx.theme`, so the whole window shows the result at once.

use rust_glass::prelude::*;

/// Height of the parameter panel.
const PANEL_HEIGHT: f32 = 452.0;
/// Width of the preview card.
const PREVIEW_WIDTH: f32 = 300.0;

/// The file names Glass Studio writes and reads, in the current folder.
pub const RUST_FILE: &str = "glass_theme.rs";
pub const TOML_FILE: &str = "glass-theme.toml";

/// Accent colors to pick from.
const ACCENTS: [(&str, Color); 5] = [
    ("Blue", Color::BLUE),
    ("Pink", Color::PINK),
    ("Green", Color::GREEN),
    ("Orange", Color::ORANGE),
    ("Purple", Color::PURPLE),
];

pub struct State {
    pub material: Material,
    /// Center of the lens.
    pub position: Vec2,
    /// Height of the lens. It is 1.7 times as wide.
    pub size: f32,
    /// What the sliders edit: an index into [`targets`].
    pub target: usize,
    /// State of the preview controls.
    preview_on: bool,
    preview_level: f32,
    preview_segment: usize,
    /// The outline of the lens, by index into [`SHAPES`].
    pub shape: usize,
    /// The field of the text lens, made the first time it is shown.
    word: Option<GlassMask>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            material: Material::CLEAR,
            position: vec2(620.0, 215.0),
            size: 140.0,
            target: 0,
            preview_on: true,
            preview_level: 0.6,
            preview_segment: 1,
            shape: 0,
            word: None,
        }
    }
}

/// What the sliders can edit.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    /// The lens of this page.
    Lens,
    /// A preset field of the theme, by the name theme files use.
    Preset(&'static str),
    /// The material of a role.
    Role(SurfaceRole),
}

const PRESETS: [&str; 6] = ["regular", "clear", "thick", "lens", "blob", "blob_labels"];

fn targets() -> Vec<(Target, String)> {
    let mut list = vec![(Target::Lens, "Lens on this page".to_string())];
    for p in PRESETS {
        list.push((Target::Preset(p), format!("Theme: {p}")));
    }
    for role in SurfaceRole::ALL {
        list.push((Target::Role(role), format!("Role: {}", role.name())));
    }
    list
}

fn preset_mut<'a>(theme: &'a mut Theme, name: &str) -> &'a mut Material {
    match name {
        "regular" => &mut theme.regular,
        "clear" => &mut theme.clear,
        "thick" => &mut theme.thick,
        "lens" => &mut theme.lens,
        "blob" => &mut theme.blob,
        _ => &mut theme.blob_labels,
    }
}

fn preset(theme: &Theme, name: &str) -> Material {
    match name {
        "regular" => theme.regular,
        "clear" => theme.clear,
        "thick" => theme.thick,
        "lens" => theme.lens,
        "blob" => theme.blob,
        _ => theme.blob_labels,
    }
}

fn preset_default(name: &str) -> Material {
    match name {
        "regular" => Material::REGULAR,
        "clear" => Material::CLEAR,
        "thick" => Material::THICK,
        "lens" => Material::LENS,
        "blob" => Material::BLOB,
        _ => Material::BLOB_LABELS,
    }
}

/// The material `target` has now.
fn current(state: &State, theme: &Theme, target: Target) -> Material {
    match target {
        Target::Lens => state.material,
        Target::Preset(p) => preset(theme, p),
        Target::Role(role) => theme.material_for(role),
    }
}

/// Puts `m` in place of the material of `target`. A role gets an override
/// only when it differs from the preset it starts from.
fn store(state: &mut State, theme: &mut Theme, target: Target, m: Material) {
    match target {
        Target::Lens => state.material = m,
        Target::Preset(p) => *preset_mut(theme, p) = m,
        Target::Role(role) => {
            if m == theme.preset_for(role) {
                theme.roles.remove(role);
            } else {
                theme.roles.set(role, m);
            }
        }
    }
}

/// What the Reset button goes back to.
fn reset_value(theme: &Theme, target: Target) -> Material {
    match target {
        Target::Lens => Material::CLEAR,
        Target::Preset(p) => preset_default(p),
        Target::Role(role) => theme.preset_for(role),
    }
}

pub fn show(state: &mut State, ctx: &mut Context, info: &FrameInfo, area: Rect) {
    lens(state, ctx, area);
    shape_card(state, ctx, area);
    preview(state, ctx, area);
    let panel = Rect::from_min_size(
        vec2(area.min.x, area.max.y - 14.0 - PANEL_HEIGHT),
        vec2(area.width() - 14.0, PANEL_HEIGHT),
    );
    let list = targets();
    state.target = state.target.min(list.len() - 1);
    let target = list[state.target].0;
    Panel::new("lab panel", panel).padding(18.0).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.subheading("Glass Studio");
            let names: Vec<&str> = list.iter().map(|t| t.1.as_str()).collect();
            ComboBox::new(&mut state.target, &names).width(230.0).show(ui);
            for (name, material) in [
                ("Regular", Material::REGULAR),
                ("Clear", Material::CLEAR),
                ("Thick", Material::THICK),
                ("Lens", Material::LENS),
            ] {
                if ui.add(Button::new(name).small()).clicked() {
                    store(state, &mut ui.ctx.theme, target, material);
                }
            }
            if ui.add(Button::new("Reset").small()).clicked() {
                let m = reset_value(&ui.ctx.theme, target);
                store(state, &mut ui.ctx.theme, target, m);
            }
        });
        theme_settings(ui);
        let before = current(state, &ui.ctx.theme, target);
        let mut m = before;
        parameters(&mut m, &mut state.size, ui);
        if m != before {
            store(state, &mut ui.ctx.theme, target, m);
        }
        ui.horizontal(|ui| file_buttons(state, ui));
        let gpu = info.gpu.gpu_ms.map_or("not measured".to_string(), |ms| format!("{ms:.1} ms"));
        let quality = match info.gpu.quality {
            Quality::Reduced => ", reduced quality",
            Quality::Low => ", low quality",
            _ => "",
        };
        let stats = format!(
            "Last frame: UI {:.2} ms, GPU {gpu}, {} render passes, {} glass elements{quality}",
            info.ui_ms, info.gpu.passes, info.gpu.glasses
        );
        ui.caption(&stats);
    });
}

/// Adaptive glass, accent and the accessibility settings. Appearance and
/// glass tint are in the sidebar.
fn theme_settings(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let theme = &mut ui.ctx.theme;
        let (mut contrast, mut solid, mut still, mut adaptive) =
            (theme.increase_contrast, theme.reduce_transparency, theme.reduce_motion, theme.adaptive);
        let mut accent = ACCENTS.iter().position(|a| a.1 == theme.accent).unwrap_or(0);
        ui.toggle(&mut adaptive, "Adaptive");
        ui.toggle(&mut contrast, "Contrast");
        ui.toggle(&mut solid, "Less transparency");
        ui.toggle(&mut still, "Less motion");
        ui.caption("Accent");
        let names: Vec<&str> = ACCENTS.iter().map(|a| a.0).collect();
        ComboBox::new(&mut accent, &names).width(110.0).show(ui);
        let theme = &mut ui.ctx.theme;
        theme.adaptive = adaptive;
        theme.increase_contrast = contrast;
        theme.reduce_transparency = solid;
        theme.reduce_motion = still;
        theme.accent = ACCENTS[accent].1;
    });
}

/// Export as Rust and TOML, copy, and load a TOML file back.
fn file_buttons(state: &State, ui: &mut Ui) {
    let lens = (state.material != Material::CLEAR).then_some(&state.material);
    if ui.add(Button::new("Export Rust").small()).clicked() {
        let source = ui.ctx.theme.to_rust_source(lens);
        report(ui.ctx, std::fs::write(RUST_FILE, source).map(|()| format!("Wrote {RUST_FILE}")));
    }
    if ui.add(Button::new("Export TOML").small()).clicked() {
        let result = ui.ctx.theme.save(TOML_FILE).map(|()| format!("Wrote {TOML_FILE}"));
        report(ui.ctx, result);
    }
    if ui.add(Button::new("Copy Rust").small()).clicked() {
        let source = ui.ctx.theme.to_rust_source(lens);
        ui.ctx.copy_text(source);
        ui.ctx.toast(Some(Icon::Check), "Copied the theme as Rust");
    }
    if ui.add(Button::new("Load TOML").small()).clicked() {
        load(ui.ctx, std::path::Path::new(TOML_FILE));
    }
    let overrides = ui.ctx.theme.roles.iter().count();
    let changed = ui.ctx.theme.to_toml().lines().filter(|l| !l.is_empty() && !l.starts_with('[')).count();
    let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    ui.caption(&format!(
        "{} from the default theme, {} overridden",
        plural(changed, "value differs", "values differ"),
        plural(overrides, "role", "roles")
    ));
}

/// Loads a theme file into `ctx.theme`.
pub fn load(ctx: &mut Context, path: &std::path::Path) {
    let result = Theme::load(path).map(|theme| {
        ctx.theme = theme;
        format!("Loaded {}", path.display())
    });
    report(ctx, result);
}

fn report(ctx: &mut Context, result: Result<String, impl std::fmt::Display>) {
    match result {
        Ok(text) => ctx.toast(Some(Icon::Check), text),
        Err(e) => ctx.toast(Some(Icon::Warning), e.to_string()),
    }
}

/// A card of real controls in the top right corner, drawn with the theme
/// being edited.
fn preview(state: &mut State, ctx: &mut Context, area: Rect) {
    let rect = Rect::from_min_size(
        vec2(area.max.x - 14.0 - PREVIEW_WIDTH, area.min.y + 14.0),
        vec2(PREVIEW_WIDTH, 0.0),
    );
    let rect = Rect {
        max: vec2(rect.max.x, area.max.y - 14.0 - PANEL_HEIGHT - 14.0)
            .min(rect.min + vec2(PREVIEW_WIDTH, 248.0)),
        ..rect
    };
    Panel::new("studio preview", rect).role(SurfaceRole::Card).padding(16.0).show(ctx, |ui| {
        ui.strong("Preview");
        ui.horizontal(|ui| {
            ui.add(Button::new("Button"));
            let accent = ui.ctx.theme.accent;
            ui.add(Button::new("Tinted").tinted(accent));
        });
        ui.toggle(&mut state.preview_on, "Switch");
        ui.add(Slider::new(&mut state.preview_level, 0.0..=1.0).width(PREVIEW_WIDTH - 40.0));
        ui.segmented(&mut state.preview_segment, &["Day", "Week", "Month"]);
        ui.add(ProgressBar::new(state.preview_level));
    });
}

/// The lens follows the pointer on springs and stretches with its speed.
fn lens(state: &mut State, ctx: &mut Context, area: Rect) {
    let layer = ctx.layer(Id::new("lab"), Order::Content);
    let size = vec2(state.size * 1.7, state.size);
    let rect = Rect::from_center_size(state.position, size);
    let response = ctx.interact(Id::new("lens"), rect, Rect::EVERYTHING, layer, Sense::Drag);
    if response.held {
        state.position = (state.position + response.delta).max(area.min).min(area.max);
        ctx.request_repaint();
    }
    // Liquid glass trails the pointer on a looser spring and stretches more
    // with its speed. At 0 it follows like a rigid piece.
    let liquidity = state.material.liquidity.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * liquidity;
    let damping = mix(1.0, 0.38);
    let response = mix(0.14, 0.30);
    let motion = ctx.animate_vec2(Id::new("lens position"), state.position, Tuning::new(response, damping));
    let velocity = motion.velocity();
    let give = 2.0 * liquidity;
    let limit = 0.1 + 0.2 * liquidity;
    let stretch =
        vec2((velocity.x.abs() / 5000.0 * give).min(limit), (velocity.y.abs() / 5000.0 * give).min(limit));
    let body = Rect::from_center_size(
        motion.value(),
        vec2(size.x * (1.0 + stretch.x - stretch.y * 0.6), size.y * (1.0 + stretch.y - stretch.x * 0.6)),
    );
    let shape = lens_shape(state, ctx, body);
    let plain = state.shape == 0;
    let mut glass = Glass::group(vec![shape], state.material);
    glass.light_bend = (velocity.x / 2500.0).clamp(-0.5, 0.5);
    let backdrop = ctx.prepare_glass(Id::new("lens"), &mut glass, true);
    let label = ctx.text.layout("Drag me", &TextStyle::new(17.0).weight(Weight::Semibold));
    let mut painter = ctx.painter(layer, Rect::EVERYTHING);
    painter.glass(&glass);
    if plain {
        painter.text_centered(body, &label, backdrop.surface().text_color(), 1.0);
    }
}

/// The outlines the lens can take.
pub const SHAPES: [&str; 6] = ["Rounded", "Ellipse", "Star", "Hexagon", "Icon", "Text"];

/// The lens in the outline picked on the shape card, over `body`.
fn lens_shape(state: &mut State, ctx: &mut Context, body: Rect) -> GlassShape {
    let square = Rect::from_center_size(body.center(), Vec2::splat(body.height() * 1.25));
    match state.shape {
        1 => GlassShape::ellipse(body),
        2 => GlassShape::star(square, 5, 0.5, state.size * 0.05),
        3 => GlassShape::regular_polygon(square, 6, state.size * 0.12),
        4 => GlassShape::icon(square, Icon::Heart),
        5 => {
            let word = *state.word.get_or_insert_with(|| {
                ctx.add_glass_text("Glass", &TextStyle::new(120.0).weight(Weight::Bold))
            });
            GlassShape::mask(word.fit(body.expand(body.height() * 0.3)), word)
        }
        _ => GlassShape::new(body, Corner::Radius(state.size * 0.36)),
    }
}

/// A card in the top left corner to pick the outline of the lens.
fn shape_card(state: &mut State, ctx: &mut Context, area: Rect) {
    let card = Rect::from_min_size(area.min + vec2(0.0, 14.0), vec2(470.0, 92.0));
    Panel::new("lab shape", card).padding(14.0).show(ctx, |ui| {
        ui.subheading("Shape");
        ui.add(Segmented::new(&mut state.shape, &SHAPES).width(440.0));
    });
}

/// Four columns of sliders, one per parameter.
fn parameters(m: &mut Material, lens_size: &mut f32, ui: &mut Ui) {
    let mut sliders: Vec<(&str, &mut f32, f32, f32)> = vec![
        ("Refraction", &mut m.refraction, 0.0, 80.0),
        ("Depth", &mut m.depth, 1.0, 60.0),
        ("Outer ring", &mut m.outer_refraction, 0.0, 20.0),
        ("Ring width", &mut m.outer_depth, 0.0, 12.0),
        ("Pinch", &mut m.pinch, 0.0, 20.0),
        ("Sideways", &mut m.sideways, 0.0, 1.0),
        ("Dispersion", &mut m.dispersion, 0.0, 0.5),
        ("Corner split", &mut m.corner_dispersion, 0.0, 1.0),
        ("Blur", &mut m.blur, 0.0, 24.0),
        ("Magnify", &mut m.magnify, 0.6, 2.0),
        ("Saturation", &mut m.saturation, 0.0, 2.5),
        ("Light floor", &mut m.light_range.0, 0.0, 0.95),
        ("Dark ceiling", &mut m.dark_range.1, 0.05, 1.0),
        ("Rim", &mut m.rim, 0.0, 1.0),
        ("Rim width", &mut m.rim_width, 0.3, 4.0),
        ("Rim base", &mut m.rim_base, 0.0, 1.0),
        ("Dark edge", &mut m.dark_edge, 0.0, 1.0),
        ("Edge sides", &mut m.edge_sides, 0.0, 1.0),
        ("Light spill", &mut m.light_spill, 0.0, 1.0),
        ("Inner glow", &mut m.inner_glow, 0.0, 1.0),
        ("Inner shade", &mut m.inner_shadow, 0.0, 0.5),
        ("Shadow", &mut m.shadow, 0.0, 0.6),
        ("Shadow color", &mut m.shadow_tint, 0.0, 1.0),
        ("Shadow size", &mut m.shadow_radius, 2.0, 60.0),
        ("Shadow drop", &mut m.shadow_y, 0.0, 30.0),
        ("Tint follow", &mut m.tint_follow, 0.0, 1.0),
        ("Liquidity", &mut m.liquidity, 0.0, 1.0),
        ("Lens size", lens_size, 60.0, 260.0),
    ];
    let rows = sliders.len().div_ceil(4);
    ui.grid(4, 22.0, |ui, column| {
        ui.spacing = 4.0;
        for (name, value, min, max) in sliders.iter_mut().skip(column * rows).take(rows) {
            ui.horizontal(|ui| {
                let width = ui.max_rect.width();
                ui.vertical(86.0, |ui| ui.caption(name));
                ui.add(Slider::new(value, *min..=*max).width((width - 96.0).max(60.0)));
            });
        }
    });
}
