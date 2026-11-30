//! Containers and layout: glass containers, split views, concentric
//! corners, badges and the page control.

use rust_glass::prelude::*;

use super::{Marks, hint, section};

pub struct State {
    drops: usize,
    apart: bool,
    sidebar: SplitColumn,
    inspector: SplitColumn,
    folder: usize,
    radius: f32,
    padding: f32,
    tab: usize,
    page: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            drops: 3,
            apart: true,
            sidebar: SplitColumn::new(190.0).range(150.0, 260.0),
            inspector: SplitColumn::new(170.0).range(140.0, 240.0),
            folder: 0,
            radius: 44.0,
            padding: 10.0,
            tab: 0,
            page: 1,
        }
    }
}

const FOLDERS: [(Icon, &str); 4] =
    [(Icon::Mail, "Inbox"), (Icon::Star, "Flagged"), (Icon::Share, "Sent"), (Icon::Trash, "Trash")];

/// A colorful backdrop inside a card, so the glass on it has something to
/// bend. Returns its rectangle.
fn stage(ui: &mut Ui, height: f32, hue: f32) -> Rect {
    let w = ui.available_width();
    let r = ui.allocate(vec2(w, height));
    let a = Color::from_hsv(hue, 0.55, 0.95);
    let b = Color::from_hsv(hue + 0.18, 0.65, 0.85);
    let mut p = ui.painter();
    p.gradient(r, 16.0, a, b, vec2(1.0, 0.6));
    // A few bright drops for the glass to bend.
    for i in 0..5 {
        let x = r.min.x + r.width() * (0.1 + 0.2 * i as f32);
        let y = r.min.y + r.height() * if i % 2 == 0 { 0.3 } else { 0.72 };
        let c = Color::from_hsv(hue + 0.4 + 0.07 * i as f32, 0.6, 1.0).alpha(0.8);
        p.fill(Rect::from_center_size(vec2(x, y), vec2(46.0, 46.0)), Corner::Capsule, c);
    }
    r
}

pub fn show(state: &mut State, marks: &mut Marks, ui: &mut Ui) {
    section(ui, "Glass container", |ui| {
        hint(
            ui,
            "Shapes of one container merge when they come close, and split off or flow back in when they come and go.",
        );
        ui.horizontal(|ui| {
            let add = ui.add(Button::new("Add").icon(Icon::Plus));
            marks.set("add drop", add.rect);
            if add.clicked() {
                state.drops = (state.drops + 1).min(6);
            }
            if ui.add(Button::new("Remove").icon(Icon::Minus)).clicked() {
                state.drops = state.drops.saturating_sub(1);
            }
            ui.toggle(&mut state.apart, "Apart");
        });
        let r = stage(ui, 100.0, 0.75);
        let d = 52.0;
        let gap = if state.apart { 14.0 } else { 0.0 };
        let icons = [Icon::Star, Icon::Heart, Icon::Share, Icon::Camera, Icon::Photo, Icon::Music];
        let n = state.drops + 1;
        let width = d * n as f32 + gap * (n - 1) as f32;
        let x0 = r.center().x - width * 0.5;
        let placed = GlassContainer::new("drops").spacing(10.0).show(ui, |shapes| {
            // The first shape is wider and always there; the others split off it.
            for i in 0..n {
                let x = x0 + (d + gap) * i as f32;
                shapes.add(
                    ("drop", i),
                    Rect::from_min_size(vec2(x, r.center().y - d * 0.5), vec2(d, d)),
                    Corner::Capsule,
                );
            }
        });
        let color = placed.surface.text_color();
        for (i, s) in placed.shapes.iter().enumerate() {
            ui.painter().icon(s.rect.center(), 22.0, icons[i % icons.len()], color.fade(s.presence));
        }
        marks.set("glass container", r);
    });

    section(ui, "Sidebar and split view", |ui| {
        hint(ui, "Drag the edge of a column to resize it. Drag it far past its smallest width to close it.");
        ui.horizontal(|ui| {
            if ui.add(Button::new("Sidebar").icon(Icon::Layers).selected(state.sidebar.open)).clicked() {
                state.sidebar.toggle();
            }
            if ui.add(Button::new("Inspector").icon(Icon::Info).selected(state.inspector.open)).clicked() {
                state.inspector.toggle();
            }
        });
        let r = stage(ui, 330.0, 0.95);
        let folder = &mut state.folder;
        SplitView::new("mail").sidebar(&mut state.sidebar).inspector(&mut state.inspector).show_in(
            ui,
            r,
            |ui, pane| match pane {
                Pane::Sidebar => {
                    ui.padded(vec2(8.0, 4.0), |ui| ui.strong("Mailboxes"));
                    nav_list(ui, folder, &FOLDERS);
                }
                Pane::Content => {
                    ui.padded(vec2(18.0, 18.0), |ui| {
                        ui.heading(FOLDERS[*folder].1);
                        for (who, what) in
                            [("Ana", "Lunch on Friday?"), ("Ben", "The new icons"), ("Cleo", "Trip photos")]
                        {
                            ui.card(|ui| {
                                ui.strong(who);
                                ui.secondary(what);
                            });
                        }
                    });
                }
                Pane::Inspector => {
                    ui.padded(vec2(6.0, 4.0), |ui| {
                        ui.strong("Info");
                        ui.caption("Concentric button:");
                        ui.add(Button::new("Reply").concentric().width(ui.available_width()));
                    });
                }
            },
        );
        marks.set("split view", r);
    });

    section(ui, "Concentric corners", |ui| {
        hint(
            ui,
            "Each shape takes the radius of the one around it minus the padding, so the curves run parallel.",
        );
        ui.horizontal(|ui| {
            ui.caption("Radius");
            ui.add(Slider::new(&mut state.radius, 8.0..=60.0).width(160.0));
            ui.caption("Padding");
            ui.add(Slider::new(&mut state.padding, 4.0..=24.0).width(160.0));
        });
        let r = ui.allocate(vec2(ui.available_width().min(460.0), 170.0));
        let mut corner = Corner::Radius(state.radius);
        let mut shape = r;
        let colors = [Color::INDIGO, Color::PURPLE, Color::PINK, Color::ORANGE];
        let mut p = ui.painter();
        for c in colors {
            p.fill(shape, corner, c);
            shape = shape.shrink(state.padding);
            corner = corner.inset(state.padding);
            if !shape.is_positive() {
                break;
            }
        }
    });

    section(ui, "Badges and page control", |ui| {
        hint(ui, "Badges count what is new. The page control picks a page; drag along it to scrub.");
        ui.horizontal(|ui| {
            ui.add(Button::new("Inbox").icon(Icon::Mail).badge("12"));
            ui.add(Button::icon_only(Icon::Bell).badge("3"));
            ui.add(Button::icon_only(Icon::Calendar).badge(""));
        });
        let r = stage(ui, 150.0, 0.35);
        let tabs =
            [(Icon::Home, "Home"), (Icon::Mail, "Mail"), (Icon::Calendar, "Calendar"), (Icon::User, "Me")];
        let center = vec2(r.min.x + 180.0, r.min.y + 48.0);
        if ui.clip.contains(center - vec2(0.0, 40.0)) && ui.clip.contains(center + vec2(0.0, 40.0)) {
            TabBar::new(&mut state.tab, &tabs).badges(&[(1, "5"), (2, "")]).show_at(
                ui.ctx,
                Id::new("badge tab bar"),
                center,
            );
        }
        let pc = Rect::from_min_size(vec2(r.min.x + 100.0, r.max.y - 44.0), vec2(160.0, 30.0));
        ui.in_rect("page control", pc, |ui| {
            ui.align = Align::Center;
            ui.add(PageControl::new(&mut state.page, 5));
        });
        marks.set("page control", pc);
    });
}
