//! Glass containers, split views, page controls, badges
//! and concentric corners, driven with scripted input. No GPU needed.

use std::cell::{Cell, RefCell};

use rust_glass::accessibility::Role;
use rust_glass::input::{Event, Key};
use rust_glass::prelude::*;

type Draw<'a> = &'a mut dyn FnMut(&mut Context);

struct Rig {
    ctx: Context,
    t: f64,
}

impl Rig {
    fn new() -> Self {
        Self { ctx: Context::new(), t: 0.0 }
    }

    fn frame(&mut self, ev: &[Event], f: Draw) {
        self.t += 1.0 / 60.0;
        self.ctx.begin_frame(vec2(800.0, 600.0), 1.0, self.t, ev);
        f(&mut self.ctx);
        self.ctx.end_frame();
        for _ in 0..3 {
            if !self.ctx.wants_relayout() {
                break;
            }
            self.ctx.begin_frame(vec2(800.0, 600.0), 1.0, self.t, &[]);
            f(&mut self.ctx);
            self.ctx.end_frame();
        }
    }

    fn idle(&mut self, n: usize, f: Draw) {
        for _ in 0..n {
            self.frame(&[], f);
        }
    }

    fn click(&mut self, p: Vec2, f: Draw) {
        self.frame(&[Event::PointerMoved(p)], f);
        self.frame(&[Event::PointerDown], f);
        self.frame(&[Event::PointerUp], f);
        self.frame(&[], f);
    }

    fn drag(&mut self, a: Vec2, b: Vec2, f: Draw) {
        self.frame(&[Event::PointerMoved(a)], f);
        self.frame(&[Event::PointerDown], f);
        for i in 1..=20 {
            self.frame(&[Event::PointerMoved(a.lerp(b, i as f32 / 20.0))], f);
        }
        self.frame(&[Event::PointerUp], f);
        self.frame(&[], f);
    }
}

fn page(ctx: &mut Context, width: f32, f: impl FnOnce(&mut Ui)) {
    region(ctx, "page", rect(50.0, 50.0, width, 500.0), f);
}

#[test]
fn container_shapes_split_off_and_flow_back() {
    let mut rig = Rig::new();
    let mut two = false;
    let seen: RefCell<Vec<Placed>> = RefCell::new(Vec::new());
    let a = rect(100.0, 100.0, 50.0, 50.0);
    let b = rect(170.0, 100.0, 50.0, 50.0);
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            let placed = GlassContainer::new("row").show(ui, |s| {
                s.add("a", a, Corner::Capsule);
                if two {
                    s.add("b", b, Corner::Capsule);
                }
            });
            seen.borrow_mut().push(placed);
        })
    };
    rig.idle(2, &mut ui);
    two = true;
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            let placed = GlassContainer::new("row").show(ui, |s| {
                s.add("a", a, Corner::Capsule);
                if two {
                    s.add("b", b, Corner::Capsule);
                }
            });
            seen.borrow_mut().push(placed);
        })
    };
    rig.frame(&[], &mut ui);
    {
        let placed = seen.borrow().last().cloned().unwrap();
        let new = placed.get("b").unwrap();
        // It starts inside the shape it splits from.
        assert!(a.expand(1.0).contains(new.rect.center()), "{:?}", new.rect);
        assert!(new.presence < 0.3);
        assert_eq!(placed.rect("a"), Some(a));
    }
    rig.idle(90, &mut ui);
    {
        let placed = seen.borrow().last().cloned().unwrap();
        assert_eq!(placed.rect("b"), Some(b));
        assert_eq!(placed.get("b").unwrap().presence, 1.0);
    }
    assert!(!rig.ctx.wants_repaint());
    two = false;
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            let placed = GlassContainer::new("row").show(ui, |s| {
                s.add("a", a, Corner::Capsule);
                if two {
                    s.add("b", b, Corner::Capsule);
                }
            });
            seen.borrow_mut().push(placed);
        })
    };
    rig.frame(&[], &mut ui);
    {
        // Gone from the result, but its glass is still on the way back.
        let placed = seen.borrow().last().cloned().unwrap();
        assert!(placed.get("b").is_none());
        assert!(placed.bounds.max.x > a.max.x + 30.0);
    }
    rig.idle(90, &mut ui);
    let placed = seen.borrow().last().cloned().unwrap();
    assert_eq!(placed.bounds, a);
    assert!(!rig.ctx.wants_repaint());
}

#[test]
fn container_shapes_move_to_a_new_place() {
    let mut rig = Rig::new();
    let x = Cell::new(100.0);
    let shown = Cell::new(Rect::NOTHING);
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            let r = rect(x.get(), 100.0, 50.0, 50.0);
            let placed = GlassContainer::new("move").show(ui, |s| s.add("a", r, Corner::Capsule));
            shown.set(placed.rect("a").unwrap());
        })
    };
    rig.idle(2, &mut ui);
    x.set(300.0);
    rig.frame(&[], &mut ui);
    assert!(shown.get().min.x < 200.0);
    rig.idle(90, &mut ui);
    assert_eq!(shown.get().min.x, 300.0);
}

fn split(rig: &mut Rig, side: &mut SplitColumn, content: &Cell<Rect>, events: &[Event]) {
    rig.frame(events, &mut |ctx: &mut Context| {
        let screen = ctx.screen;
        SplitView::new("split").sidebar(side).show(ctx, screen, |ui, pane| {
            if pane == Pane::Content {
                content.set(ui.max_rect);
            }
        });
    });
}

#[test]
fn split_view_divider_resizes_within_range_and_collapses() {
    let mut rig = Rig::new();
    let mut side = SplitColumn::new(200.0).range(150.0, 300.0);
    let content = Cell::new(Rect::NOTHING);
    for _ in 0..3 {
        split(&mut rig, &mut side, &content, &[]);
    }
    // Margin of 10, so the content starts at 10 + 200 + 10.
    assert_eq!(content.get().min.x, 220.0);
    let edge = vec2(210.0, 300.0);
    let drag = |rig: &mut Rig, side: &mut SplitColumn, to: Vec2| {
        split(rig, side, &content, &[Event::PointerMoved(edge)]);
        split(rig, side, &content, &[Event::PointerDown]);
        for i in 1..=10 {
            split(rig, side, &content, &[Event::PointerMoved(edge.lerp(to, i as f32 / 10.0))]);
        }
        split(rig, side, &content, &[Event::PointerUp]);
        for _ in 0..60 {
            split(rig, side, &content, &[]);
        }
    };
    drag(&mut rig, &mut side, edge + vec2(50.0, 0.0));
    assert_eq!(side.width, 250.0);
    assert_eq!(content.get().min.x, 270.0);
    let edge = vec2(260.0, 300.0);
    let drag = |rig: &mut Rig, side: &mut SplitColumn, to: Vec2| {
        split(rig, side, &content, &[Event::PointerMoved(edge)]);
        split(rig, side, &content, &[Event::PointerDown]);
        for i in 1..=10 {
            split(rig, side, &content, &[Event::PointerMoved(edge.lerp(to, i as f32 / 10.0))]);
        }
        split(rig, side, &content, &[Event::PointerUp]);
        for _ in 0..60 {
            split(rig, side, &content, &[]);
        }
    };
    // Past the largest width it stops there.
    drag(&mut rig, &mut side, edge + vec2(300.0, 0.0));
    assert_eq!(side.width, 300.0);
    assert!(side.open);
    // Far past the smallest width the column closes and the content takes
    // the whole width.
    let edge = vec2(310.0, 300.0);
    split(&mut rig, &mut side, &content, &[Event::PointerMoved(edge)]);
    split(&mut rig, &mut side, &content, &[Event::PointerDown]);
    for i in 1..=10 {
        split(&mut rig, &mut side, &content, &[Event::PointerMoved(edge - vec2(26.0 * i as f32, 0.0))]);
    }
    split(&mut rig, &mut side, &content, &[Event::PointerUp]);
    for _ in 0..90 {
        split(&mut rig, &mut side, &content, &[]);
    }
    assert!(!side.open);
    assert_eq!(content.get().min.x, 0.0);
    assert!(!rig.ctx.wants_repaint());
}

#[test]
fn split_view_opens_without_overshoot_when_motion_is_reduced() {
    let mut rig = Rig::new();
    rig.ctx.theme.reduce_motion = true;
    let mut side = SplitColumn::new(200.0).closed();
    let content = Cell::new(Rect::NOTHING);
    for _ in 0..3 {
        split(&mut rig, &mut side, &content, &[]);
    }
    assert_eq!(content.get().min.x, 0.0);
    side.open = true;
    let mut xs = Vec::new();
    for _ in 0..60 {
        split(&mut rig, &mut side, &content, &[]);
        xs.push(content.get().min.x);
    }
    assert!(xs.windows(2).all(|w| w[1] >= w[0]), "moves one way: {xs:?}");
    assert!(xs.iter().all(|x| *x <= 220.0));
    assert_eq!(*xs.last().unwrap(), 220.0);
}

#[test]
fn split_view_divider_takes_arrow_keys() {
    let mut rig = Rig::new();
    rig.ctx.set_accessibility(true);
    let mut side = SplitColumn::new(200.0).range(150.0, 300.0);
    let content = Cell::new(Rect::NOTHING);
    for _ in 0..3 {
        split(&mut rig, &mut side, &content, &[]);
    }
    let divider = rig.ctx.access_nodes().iter().find(|n| n.role == Role::Splitter).unwrap().clone();
    assert_eq!(divider.numeric.unwrap().value, 200.0);
    split(&mut rig, &mut side, &content, &[Event::Key(Key::Tab)]);
    split(&mut rig, &mut side, &content, &[Event::Key(Key::Right)]);
    split(&mut rig, &mut side, &content, &[Event::Key(Key::Right)]);
    assert_eq!(side.width, 232.0);
}

#[test]
fn page_control_clicks_drags_and_keys() {
    let mut rig = Rig::new();
    let mut page_index = 0;
    let at = Cell::new(Rect::NOTHING);
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            let r = ui.add(PageControl::new(&mut page_index, 5));
            at.set(r.rect);
        })
    };
    rig.idle(2, &mut ui);
    let r = at.get();
    // Dots are 16 points apart, starting 13.5 points in.
    let dot = |i: usize| vec2(r.min.x + 13.5 + 16.0 * i as f32, r.center().y);
    rig.click(dot(3), &mut ui);
    rig.drag(dot(3), dot(0) - vec2(40.0, 0.0), &mut ui);
    // Clicks do not take the keyboard focus; Tab gives it.
    rig.frame(&[Event::Key(Key::Tab)], &mut ui);
    rig.frame(&[Event::Key(Key::Right)], &mut ui);
    rig.idle(60, &mut ui);
    let _ = &ui;
    assert_eq!(page_index, 1);
    assert!(!rig.ctx.wants_repaint());
}

#[test]
fn badges_are_read_as_values() {
    let mut rig = Rig::new();
    rig.ctx.set_accessibility(true);
    let mut tab = 0;
    let mut ui = |ctx: &mut Context| {
        page(ctx, 600.0, |ui| {
            ui.add(Button::new("Inbox").badge("12"));
        });
        let tabs = [(Icon::Home, "Home"), (Icon::Mail, "Mail")];
        TabBar::new(&mut tab, &tabs).badges(&[(1, "3")]).show_at(ctx, Id::new("tabs"), vec2(400.0, 540.0));
    };
    rig.idle(2, &mut ui);
    let nodes = rig.ctx.access_nodes();
    assert_eq!(nodes.iter().find(|n| n.label == "Inbox").unwrap().value.as_deref(), Some("12"));
    assert_eq!(nodes.iter().find(|n| n.label == "Mail").unwrap().value.as_deref(), Some("3"));
    assert_eq!(nodes.iter().find(|n| n.label == "Home").unwrap().value, None);
}

#[test]
fn nested_containers_hand_down_concentric_corners() {
    let mut rig = Rig::new();
    let seen = RefCell::new(Vec::new());
    let mut ui = |ctx: &mut Context| {
        let mut s = seen.borrow_mut();
        s.clear();
        Panel::new("p", rect(20.0, 20.0, 400.0, 300.0)).corner(28.0).padding(12.0).show(ctx, |ui| {
            s.push(ui.concentric_corner(Corner::Capsule));
            ui.padded(vec2(6.0, 6.0), |ui| s.push(ui.concentric_corner(Corner::Capsule)));
            ui.horizontal(|ui| s.push(ui.concentric_corner(Corner::Capsule)));
        });
        page(ctx, 600.0, |ui| {
            s.push(ui.concentric_corner(Corner::Capsule));
            ui.card(|ui| s.push(ui.concentric_corner(Corner::Capsule)));
        });
    };
    rig.idle(2, &mut ui);
    let _ = &ui;
    assert_eq!(
        *seen.borrow(),
        [
            Corner::Radius(16.0),
            Corner::Radius(10.0),
            Corner::Radius(16.0),
            Corner::Capsule,
            Corner::Radius(4.0)
        ]
    );
    assert_eq!(Corner::Capsule.inset(8.0), Corner::Capsule);
}

#[test]
fn new_components_come_to_rest() {
    let mut rig = Rig::new();
    let mut page_index = 2;
    let mut side = SplitColumn::new(180.0);
    let mut ui = |ctx: &mut Context| {
        let screen = ctx.screen;
        SplitView::new("rest").sidebar(&mut side).show(ctx, screen, |ui, pane| {
            if pane == Pane::Content {
                ui.add(PageControl::new(&mut page_index, 4));
            }
        });
    };
    rig.idle(2, &mut ui);
    rig.click(vec2(500.0, 400.0), &mut ui);
    rig.frame(&[Event::PointerMoved(vec2(790.0, 10.0))], &mut ui);
    rig.idle(240, &mut ui);
    assert!(!rig.ctx.wants_repaint(), "an idle window must not keep drawing");
}
