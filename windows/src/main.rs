//! Windows shell: one window, software drawing, no work while nothing moves.
#![cfg_attr(windows, windows_subsystem = "windows")]

/// The Windows window and event loop. It exists only on Windows builds.
#[cfg(windows)]
mod shell {
    use almighty24::ui::app::App;
    use std::num::NonZeroU32;
    use std::rc::Rc;
    use std::time::{Duration, Instant};
    use winit::application::ApplicationHandler;
    use winit::dpi::LogicalSize;
    use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
    use winit::keyboard::{Key, NamedKey};
    use winit::platform::windows::WindowAttributesExtWindows;
    use winit::window::{CursorIcon, ResizeDirection, Window, WindowId};
    use almighty24::ui::app::Title;

    #[link(name = "advapi32")]
    extern "system" { fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32; }
    #[link(name = "kernel32")]
    extern "system" { fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32; }

    #[link(name = "shell32")]
    extern "system" { fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize; }

    /// Opens a web page in the default browser. Only the project pages are allowed.
    fn open_url(url: &str) {
        if !url.starts_with("https://github.com/pmsnascimento/") { return; }
        unsafe { ShellExecuteW(0, wide("open").as_ptr(), wide(url).as_ptr(), std::ptr::null(), std::ptr::null(), 1); }
    }

    /// The resize edge at a pixel of the window, if any (a 6 px border).
    fn edge(x: f32, y: f32, w: f32, h: f32) -> Option<ResizeDirection> {
        let b = 6.0;
        let (l, r, t, bo) = (x < b, x > w - b, y < b, y > h - b);
        match (l, r, t, bo) {
            (true, _, true, _) => Some(ResizeDirection::NorthWest),
            (_, true, true, _) => Some(ResizeDirection::NorthEast),
            (true, _, _, true) => Some(ResizeDirection::SouthWest),
            (_, true, _, true) => Some(ResizeDirection::SouthEast),
            (true, ..) => Some(ResizeDirection::West),
            (_, true, ..) => Some(ResizeDirection::East),
            (_, _, true, _) => Some(ResizeDirection::North),
            (.., true) => Some(ResizeDirection::South),
            _ => None,
        }
    }

    #[link(name = "winmm")]
    extern "system" { fn PlaySoundW(sound: *const u8, module: isize, flags: u32) -> i32; }

    /// The sound that is playing now. It must stay alive until the next sound replaces it.
    static PLAYING: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

    /// Plays one chirp through the system sound API, replacing any sound that is still playing.
    fn play(kind: almighty24::chirps::Kind, seed: i64, male: bool) {
        let wav = almighty24::chirps::wav(&almighty24::chirps::render_voice(kind, seed, male));
        let Ok(mut g) = PLAYING.lock() else { return };
        let old = std::mem::replace(&mut *g, wav);
        // SND_ASYNC | SND_NODEFAULT | SND_MEMORY: starts at once, replaces the sound before it.
        unsafe { PlaySoundW(g.as_ptr(), 0, 1 | 2 | 4); }
        drop(old);
    }

    /// Stops the sound that is playing now, if any.
    fn stop_sound() { unsafe { PlaySoundW(std::ptr::null(), 0, 0); } }

    /// Converts text to a zero-ended UTF-16 list, as Windows functions expect.
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

    /// The Windows app theme: true when apps should be dark.
    fn system_dark() -> bool {
        let (sub, val) = (wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), wide("AppsUseLightTheme"));
        let (mut data, mut size) = (1u32, 4u32);
        // HKEY_CURRENT_USER, RRF_RT_REG_DWORD
        let ok = unsafe { RegGetValueW(0x8000_0001u32 as i32 as isize, sub.as_ptr(), val.as_ptr(), 0x10, std::ptr::null_mut(), &mut data as *mut u32 as *mut u8, &mut size) };
        ok == 0 && data == 0
    }

    /// The two-letter language code of the user, for example "pt" or "en".
    fn system_lang() -> String {
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        let s = if n > 0 { String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]) } else { String::new() };
        s.split('-').next().unwrap_or("en").to_lowercase()
    }

    /// Everything the window needs: the game, the drawing surface and the input state.
    struct Shell {
        app: App,
        window: Option<Rc<Window>>,
        surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
        start: Instant,
        mouse: (f32, f32),
        active: bool,
        /// The window has the keyboard focus. She is silent when it does not, or when the window is hidden.
        focused: bool,
        occluded: bool,
        last_click: Option<Instant>,
        in_content: bool,
    }

    /// Drawing helpers for the window.
    impl Shell {
        /// Renders one frame of the game and copies its pixels to the window.
        fn draw(&mut self) {
            let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else { return };
            let size = window.inner_size();
            let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
            if surface.resize(w, h).is_err() { return; }
            let pm = self.app.render(size.width, size.height, self.start.elapsed().as_secs_f32());
            let Ok(mut buf) = surface.buffer_mut() else { return };
            for (dst, px) in buf.iter_mut().zip(pm.data().chunks_exact(4)) { *dst = (px[0] as u32) << 16 | (px[1] as u32) << 8 | px[2] as u32; }
            let _ = buf.present();
            if let Some((k, seed)) = self.app.take_sound() { if self.focused && !self.occluded { play(k, seed, self.app.progress.male); } }
        }
    }

    /// Reacts to window events from the operating system.
    impl ApplicationHandler for Shell {
        /// Creates the window and the drawing surface the first time the loop starts.
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.window.is_some() { return; }
            let attrs = Window::default_attributes().with_title("Almighty 24").with_decorations(false).with_undecorated_shadow(true).with_inner_size(LogicalSize::new(520.0, 900.0)).with_min_inner_size(LogicalSize::new(320.0, 520.0));
            let Ok(window) = el.create_window(attrs) else { el.exit(); return };
            let window = Rc::new(window);
            let Ok(ctx) = softbuffer::Context::new(window.clone()) else { el.exit(); return };
            let Ok(surface) = softbuffer::Surface::new(&ctx, window.clone()) else { el.exit(); return };
            self.window = Some(window);
            self.surface = Some(surface);
            self.app.startup();
        }

        /// Turns window events (mouse, keys, resize, focus) into calls on the game.
        fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
            match ev {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::RedrawRequested => self.draw(),
                WindowEvent::Resized(_) => { if let Some(w) = &self.window { self.app.maximized = w.is_maximized(); w.request_redraw(); } }
                WindowEvent::Occluded(o) => { self.active = !o; self.occluded = o; if o { stop_sound(); } }
                WindowEvent::Focused(f) => { self.focused = f; if f { self.active = true; } else { stop_sound(); } if let Some(w) = &self.window { w.request_redraw(); } }
                // Show a resize cursor near the window edges, and tell the game where the mouse is.
                WindowEvent::CursorMoved { position, .. } => {
                    self.mouse = (position.x as f32, position.y as f32);
                    if let Some(w) = &self.window {
                        let sz = w.inner_size();
                        let e = if w.is_maximized() { None } else { edge(self.mouse.0, self.mouse.1, sz.width as f32, sz.height as f32) };
                        w.set_cursor(match e {
                            Some(ResizeDirection::North) | Some(ResizeDirection::South) => CursorIcon::NsResize,
                            Some(ResizeDirection::East) | Some(ResizeDirection::West) => CursorIcon::EwResize,
                            Some(ResizeDirection::NorthWest) | Some(ResizeDirection::SouthEast) => CursorIcon::NwseResize,
                            Some(_) => CursorIcon::NeswResize,
                            None => CursorIcon::Default,
                        });
                        if self.app.hover(self.mouse.0, self.mouse.1) { w.request_redraw(); }
                    }
                }
                // Left button: edges start a resize, the title bar drags or buttons act, and the rest is a game tap.
                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                    let Some(w) = self.window.clone() else { return };
                    match state {
                        ElementState::Pressed => {
                            let sz = w.inner_size();
                            if !w.is_maximized() {
                                if let Some(d) = edge(self.mouse.0, self.mouse.1, sz.width as f32, sz.height as f32) { let _ = w.drag_resize_window(d); return; }
                            }
                            match self.app.title_hit(self.mouse.0, self.mouse.1) {
                                Title::Drag => {
                                    let double = self.last_click.map_or(false, |t| t.elapsed() < Duration::from_millis(400));
                                    self.last_click = Some(Instant::now());
                                    if double { w.set_maximized(!w.is_maximized()); } else { let _ = w.drag_window(); }
                                }
                                Title::Min => w.set_minimized(true),
                                Title::Max => w.set_maximized(!w.is_maximized()),
                                Title::Close => el.exit(),
                                Title::None => { self.in_content = true; self.app.press(self.mouse.0, self.mouse.1); }
                            }
                        }
                        ElementState::Released => {
                            if self.in_content { self.in_content = false; self.app.release(self.mouse.0, self.mouse.1); }
                        }
                    }
                    w.request_redraw();
                }
                // Scroll lists with the wheel.
                WindowEvent::MouseWheel { delta, .. } => {
                    let dy = match delta { MouseScrollDelta::LineDelta(_, y) => y * 48.0, MouseScrollDelta::PixelDelta(p) => p.y as f32 };
                    self.app.wheel(dy / self.window.as_ref().map_or(1.0, |w| w.scale_factor() as f32).max(0.5));
                    if let Some(w) = &self.window { w.request_redraw(); }
                }
                // Escape or the Back key goes one screen back.
                WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                    if matches!(event.logical_key, Key::Named(NamedKey::Escape) | Key::Named(NamedKey::BrowserBack)) { self.app.key_back(); if let Some(w) = &self.window { w.request_redraw(); } }
                }
                _ => {}
            }
            if let Some(u) = self.app.open_url.take() { open_url(&u); }
            if self.app.progress.muted { stop_sound(); } else if let Some((k, seed)) = self.app.take_sound() { if self.focused && !self.occluded { play(k, seed, self.app.progress.male); } }
            if self.app.quit { el.exit(); }
        }

        /// Chooses how the loop sleeps: short waits while something moves, a full wait when idle.
        fn about_to_wait(&mut self, el: &ActiveEventLoop) {
            if self.active && self.app.animating() {
                el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(self.app.frame_ms())));
                if let Some(w) = &self.window { w.request_redraw(); }
            } else {
                el.set_control_flow(ControlFlow::Wait);
            }
        }
    }

    /// Starts the game: loads the saved progress and runs the event loop until the window closes.
    pub fn run() {
        let dir = std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("Almighty24")).unwrap_or_else(|| std::path::PathBuf::from("Almighty24"));
        let Some(app) = App::new(&dir, system_dark(), &system_lang(), env!("CARGO_PKG_VERSION")) else { return };
        let Ok(el) = EventLoop::new() else { return };
        let mut shell = Shell { app, window: None, surface: None, start: Instant::now(), mouse: (0.0, 0.0), active: true, focused: true, occluded: false, last_click: None, in_content: false };
        let _ = el.run_app(&mut shell);
    }
}

/// Program start on Windows.
#[cfg(windows)]
fn main() { shell::run(); }

/// Program start on other systems: this app only runs on Windows.
#[cfg(not(windows))]
fn main() { eprintln!("Almighty 24 for Windows can only run on Windows."); }
