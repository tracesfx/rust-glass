//! Winit events to rust-glass events, and rust-glass cursors to winit
//! cursors. Built on every target with the `winit` feature, the web
//! included; the window host of [`run`](crate::run) is native only.

use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WKey, NamedKey};
use winit::window::CursorIcon;

use crate::context::Cursor;
use crate::geometry::vec2;
use crate::input::{Event, Key, Modifiers};

/// The winit cursor for a cursor asked for by the UI, see [`Context::cursor`](crate::Context::cursor).
pub fn cursor_icon(cursor: Cursor) -> CursorIcon {
    match cursor {
        Cursor::Default | Cursor::Grab => CursorIcon::Default,
        Cursor::Pointer => CursorIcon::Pointer,
        Cursor::Text => CursorIcon::Text,
        Cursor::ResizeHorizontal => CursorIcon::EwResize,
        Cursor::NotAllowed => CursorIcon::NotAllowed,
    }
}

/// Turns winit window events into rust-glass [`Event`]s, for an app that
/// runs its own winit event loop and draws rust-glass with
/// [`GlassRenderer`](crate::embed::GlassRenderer). The window of
/// `run` uses it too.
///
/// ```no_run
/// # use rust_glass::{WinitInput, Context};
/// # fn on_event(input: &mut WinitInput, window: &rust_glass::winit::window::Window,
/// #     event: &rust_glass::winit::event::WindowEvent) {
/// if input.on_window_event(event, window.scale_factor()) {
///     window.request_redraw();
/// }
/// # }
/// ```
///
/// Before each frame, pass [`Self::take_events`] to the frame. Paste reads
/// the clipboard here; [`Self::copy_text`] writes it. On the web there is no
/// clipboard here: the browser's paste event and `navigator.clipboard` are
/// the app's to use.
#[derive(Default)]
pub struct WinitInput {
    events: Vec<Event>,
    modifiers: Modifiers,
    #[cfg(not(target_arch = "wasm32"))]
    clipboard: Option<arboard::Clipboard>,
}

impl std::fmt::Debug for WinitInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WinitInput").field("events", &self.events).finish_non_exhaustive()
    }
}

impl WinitInput {
    /// Makes a translator with no events queued.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the events queued since the last call, for the next frame.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Queues an event of your own for the next frame.
    pub fn push(&mut self, event: Event) {
        self.events.push(event);
    }

    /// Puts `text` on the clipboard, for
    /// [`HostCommand::Copy`](crate::HostCommand::Copy). Does nothing on the
    /// web.
    pub fn copy_text(&mut self, text: String) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(cb) = self.clipboard() {
            let _ = cb.set_text(text);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = text;
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn paste(&mut self) -> Option<String> {
        self.clipboard().and_then(|c| c.get_text().ok())
    }

    #[cfg(target_arch = "wasm32")]
    fn paste(&mut self) -> Option<String> {
        None
    }

    /// Translates one window event. Returns `true` when the UI needs a new
    /// frame because of it. `scale_factor` is the window's
    /// [`scale_factor`](winit::window::Window::scale_factor).
    ///
    /// Closing, redrawing and dropped files are left to you.
    pub fn on_window_event(&mut self, event: &WindowEvent, scale_factor: f64) -> bool {
        let ppp = scale_factor;
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(ppp);
                self.events.push(Event::PointerMoved(vec2(p.x, p.y)));
            }
            WindowEvent::CursorLeft { .. } => self.events.push(Event::PointerLeft),
            WindowEvent::MouseInput { state, button, .. } => match (state, button) {
                (ElementState::Pressed, MouseButton::Left) => self.events.push(Event::PointerDown),
                (ElementState::Released, MouseButton::Left) => self.events.push(Event::PointerUp),
                (ElementState::Pressed, MouseButton::Right) => self.events.push(Event::SecondaryDown),
                _ => return false,
            },
            WindowEvent::Touch(t) => {
                let p = t.location.to_logical::<f32>(ppp);
                self.events.push(Event::PointerMoved(vec2(p.x, p.y)));
                match t.phase {
                    winit::event::TouchPhase::Started => self.events.push(Event::TouchDown),
                    winit::event::TouchPhase::Moved => {}
                    _ => {
                        self.events.push(Event::PointerUp);
                        self.events.push(Event::PointerLeft);
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match *delta {
                    MouseScrollDelta::LineDelta(x, y) => vec2(x, y) * 56.0,
                    MouseScrollDelta::PixelDelta(p) => {
                        let p = p.to_logical::<f32>(ppp);
                        vec2(p.x, p.y)
                    }
                };
                self.events.push(Event::Scroll(d));
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.modifiers = Modifiers {
                    shift: s.shift_key(),
                    ctrl: s.control_key(),
                    alt: s.alt_key(),
                    command: if cfg!(target_os = "macos") { s.super_key() } else { s.control_key() },
                };
                self.events.push(Event::Modifiers(self.modifiers));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return false;
                }
                let m = self.modifiers;
                if let Some(k) = key(&event.logical_key) {
                    if k == Key::Char('v') && m.command {
                        if let Some(t) = self.paste() {
                            self.events.push(Event::Paste(t));
                        }
                    } else {
                        self.events.push(Event::Key(k));
                    }
                }
                if !m.command
                    && let Some(t) = &event.text
                    && !t.chars().all(char::is_control)
                {
                    self.events.push(Event::Text(t.to_string()));
                }
            }
            WindowEvent::Ime(Ime::Commit(t)) => {
                self.events.push(Event::Preedit(String::new(), None));
                self.events.push(Event::Text(t.clone()));
            }
            WindowEvent::Ime(Ime::Preedit(t, c)) => self.events.push(Event::Preedit(t.clone(), *c)),
            WindowEvent::Ime(Ime::Disabled) => self.events.push(Event::Preedit(String::new(), None)),
            WindowEvent::Focused(f) => self.events.push(Event::Focus(*f)),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
            WindowEvent::Occluded(false) | WindowEvent::ThemeChanged(_) => {}
            _ => return false,
        }
        true
    }
}

fn key(k: &WKey) -> Option<Key> {
    Some(match k {
        WKey::Named(n) => match n {
            NamedKey::Enter => Key::Enter,
            NamedKey::Escape => Key::Escape,
            NamedKey::Tab => Key::Tab,
            NamedKey::Space => Key::Space,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::ArrowLeft => Key::Left,
            NamedKey::ArrowRight => Key::Right,
            NamedKey::ArrowUp => Key::Up,
            NamedKey::ArrowDown => Key::Down,
            NamedKey::Home => Key::Home,
            NamedKey::End => Key::End,
            NamedKey::PageUp => Key::PageUp,
            NamedKey::PageDown => Key::PageDown,
            _ => return None,
        },
        WKey::Character(s) => Key::Char(s.chars().next()?.to_ascii_lowercase()),
        _ => return None,
    })
}
