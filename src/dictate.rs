#[cfg(target_os = "linux")]
mod platform {
    use x11rb::{
        connection::Connection,
        protocol::{Event, xproto::*, xtest},
        rust_connection::RustConnection,
    };
    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    const WIDTH: u16 = 424;
    const ROW_BYTES: usize = WIDTH as usize * 4;
    const MAX_LINES: usize = 10;
    const BG: [u8; 4] = [37, 30, 26, 0];

    impl Default for Preview {
        fn default() -> Self {
            Self {
                fonts: cosmic_text::FontSystem::new(),
                cache: cosmic_text::SwashCache::new(),
                last: String::new(),
                frame: Vec::new(),
                limit: MAX_LINES,
                prefs: [0;3],
                started: std::time::Instant::now(),
                seconds: 0,
                words: 0,
                stable: 0,
                shown: 0,
                anchor: 0,
                upward: false,
            }
        }
    }

    #[test]
    fn preview_tracks_corrections() {
        let mut view = Preview::default();
        let first = view.render("سلام");
        assert_ne!(first, view.render(""));
        assert_ne!(first, view.render("سلام دنیا"));
        let two = view.render("سلام\nدنیا");
        let three = view.render("متن قدیمی\nسلام\nدنیا");
        assert_eq!(three.len(), two.len() + 30 * ROW_BYTES);
        let long = "صحبت طولانی فارسی ".repeat(90);
        assert_eq!(view.render(&long).len(), (44 + MAX_LINES * 30) * ROW_BYTES);
        view.limit = 3;
        assert!(three == view.render("اول\nمتن قدیمی\nسلام\nدنیا"));
    }

    #[test]
    #[ignore = "requires a live X11 desktop"]
    fn preview_window() -> Result<()> {
        let (c,screen) = x11rb::connect(None)?;
        let root = c.setup().roots[screen].root;
        let mut keys = Keys { c, root, ctrl:0, v:0, trigger:0, held:false, hud:None,
            levels:[0.;13], clip:arboard::Clipboard::new()?, preview:None };
        for style in 0..3 {
            let prefs = [style;3];
            keys.meter(0.,0,false,"","",prefs)?;
            for phase in 1..10 {
                keys.meter(0.3,phase,false,"سلام دنیا\nنویسا\nGitHub فارسی","سلام دنیا",prefs)?;
            }
            let win = keys.hud.unwrap().0;
            assert_eq!(keys.c.get_geometry(win)?.reply()?.height,134);
            keys.meter(0.,10,true,"سلام","سلام",prefs)?;
            keys.hide();
        }
        Ok(())
    }

    struct Preview {
        fonts: cosmic_text::FontSystem,
        cache: cosmic_text::SwashCache,
        last: String,
        frame: Vec<u8>,
        limit: usize,
        prefs: [u8;3],
        started: std::time::Instant,
        seconds: u64,
        words: usize,
        stable: usize,
        shown: u16,
        anchor: i32,
        upward: bool,
    }

    impl Preview {
        fn render(&mut self, text: &str) -> Vec<u8> {
            use cosmic_text::{Attrs, Buffer, Color, Metrics, Shaping};
            let size = [18.,16.,21.][self.prefs[0] as usize];
            let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, 30.));
            buffer.set_size(&mut self.fonts, Some(342.), None);
            let (stable, pending) = text.split_at(self.stable.min(text.len()));
            let accent = [Color::rgb(123,230,210),Color::rgb(145,207,255),Color::rgb(212,179,255)][self.prefs[1] as usize];
            buffer.set_rich_text(&mut self.fonts, [(stable,Attrs::new()),(pending,Attrs::new().color(accent))], Attrs::new(), Shaping::Advanced);
            let lines = buffer.layout_runs().count();
            let visible = lines.min(self.limit) as i32;
            let shift = (lines as i32 - visible) * 30;
            let top = if lines <= 1 { 25 } else { 10 };
            let height = if text.is_empty() { 40 } else { 44 + visible.max(2) * 30 };
            let mut pixels = BG.repeat(WIDTH as usize * height as usize);
            if !text.is_empty() {
                for (y,row) in pixels.chunks_exact_mut(ROW_BYTES).enumerate() {
                    let depth = (height as usize - y).min(y);
                    let glow = if depth < 2 { 28 } else { (12 * (height as usize-y)/height as usize) as u8 };
                    for px in row.chunks_exact_mut(4).skip(54) {
                        for channel in &mut px[..3] { *channel += glow; }
                    }
                }
            }
            buffer.draw(&mut self.fonts, &mut self.cache, Color::rgb(244, 249, 255),
                |x, y, _, _, color| {
                    let y = y - shift;
                    if (0..342).contains(&x) && (0..visible * 30).contains(&y) && y + top < height {
                        let i = ((y + top) * WIDTH as i32 + x + 64) as usize * 4;
                        let a = color.a() as u32;
                        for (dst, src) in pixels[i..i+3].iter_mut().zip([color.b(), color.g(), color.r()]) {
                            *dst = ((*dst as u32 * (255-a) + src as u32 * a) / 255) as u8;
                        }
                    }
                });
            if !text.is_empty() {
                let mut meta = Buffer::new(&mut self.fonts, Metrics::new(12.,18.));
                let label = format!("{:02}:{:02}    •    {} {}", self.seconds/60, self.seconds%60, self.words, if self.words == 1 {"word"} else {"words"});
                meta.set_text(&mut self.fonts, &label, Attrs::new(), Shaping::Advanced);
                meta.draw(&mut self.fonts,&mut self.cache,Color::rgb(170,184,205), |x,y,_,_,c| {
                    if (0..330).contains(&x) && (0..18).contains(&y) {
                        let i = ((height-26+y)*WIDTH as i32+x+64) as usize *4;
                        let a = c.a() as u32;
                        for (dst,src) in pixels[i..i+3].iter_mut().zip([c.b(),c.g(),c.r()]) {
                            *dst = ((*dst as u32*(255-a)+src as u32*a)/255) as u8;
                        }
                    }
                });
            }
            pixels
        }
    }

    pub struct Keys {
        preview: Option<Preview>,
        c: RustConnection,
        root: u32,
        ctrl: u8,
        v: u8,
        trigger: u8,
        held: bool,
        hud: Option<(u32, u32)>,
        levels: [f32; 13],
        clip: arboard::Clipboard,
    }
    impl Keys {
        pub fn open(name: &str) -> Result<Self> {
            if std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s == "wayland") {
                return Err("X11 required".into());
            }
            let (c, i) = x11rb::connect(None)?;
            let setup = c.setup();
            let root = setup.roots[i].root;
            let map = c
                .get_keyboard_mapping(setup.min_keycode, setup.max_keycode - setup.min_keycode + 1)?
                .reply()?;
            let code = |sym: u32| {
                map.keysyms
                    .chunks(map.keysyms_per_keycode as usize)
                    .position(|r| r.contains(&sym))
                    .map(|n| n as u8 + setup.min_keycode)
                    .ok_or("Key not found")
            };
            let ctrl = code(0xffe3)?;
            let v = code(118)?;
            let (mods, sym) = crate::shortcut::x11(name).ok_or("Unsupported shortcut")?;
            let trigger = code(sym)?;
            xtest::get_version(&c, 2, 2)?.reply()?;
            for mask in [0u16, 2, 16, 18] {
                c.grab_key(
                    false,
                    root,
                    ModMask::from(mask | mods),
                    trigger,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                )?
                .check()?;
            }
            Ok(Self {
                c,
                root,
                ctrl,
                v,
                trigger,
                held: false,
                hud: None,
                preview: None,
                levels: [0.; 13],
                clip: arboard::Clipboard::new()?,
            })
        }
        pub fn stage(&mut self, s: String) -> bool {
            self.clip.set_text(s).is_ok()
        }
        pub fn edge(&mut self) -> Option<bool> {
            let mut press = false;
            while let Ok(Some(e)) = self.c.poll_for_event() {
                if let Event::KeyPress(k) = e {
                    if k.detail == self.trigger {
                        press = true;
                        // Keep the passive grab until key-up to suppress auto-repeat in the target.
                    }
                }
            }
            if !self.held && !press {
                return None;
            }
            let down = self
                .c
                .query_keymap()
                .ok()
                .and_then(|q| q.reply().ok())
                .is_some_and(|m| {
                    m.keys[(self.trigger / 8) as usize] & (1 << (self.trigger % 8)) != 0
                });
            let down = down || (press && !self.held);
            if down == self.held {
                return None;
            }
            self.held = down;
            Some(down)
        }
        pub fn hide(&mut self) {
            if let Some((w, g)) = self.hud.take() {
                self.levels.fill(0.);
                if let Some(view) = &mut self.preview { view.last.clear(); }
                let _ = self.c.free_gc(g);
                let _ = self.c.destroy_window(w);
                let _ = self.c.flush();
            }
        }
        pub fn meter(&mut self, level: f32, phase: usize, finishing: bool, draft: &str, committed: &str, prefs: [u8;3]) -> Result<()> {
            use x11rb::protocol::shape::{self, SK, SO};
            let c = &self.c;
            if self.hud.is_none() {
                let p = c.query_pointer(self.root)?.reply()?;
                let bounds = c.get_geometry(self.root)?.reply()?;
                let x = (p.root_x as i32 - 32).clamp(0, (bounds.width as i32 - WIDTH as i32).max(0));
                let view = self.preview.get_or_insert_with(Preview::default);
                let below = bounds.height as i32 - p.root_y as i32 - 22;
                let above = p.root_y as i32 - 14;
                view.prefs = prefs;
                view.started = std::time::Instant::now();
                view.seconds = 0;
                view.shown = 0;
                let screen = bounds.height as i32;
                view.upward = prefs[2] == 2 || (prefs[2] == 0 && below < (MAX_LINES * 30 + 44) as i32 && above > below);
                let room = if prefs[2] != 0 { screen - 80 } else if view.upward { above } else { below };
                view.limit = ((room - 44) / 30).clamp(2, MAX_LINES as i32) as usize;
                view.anchor = match prefs[2] { 1 => 40, 2 => screen - 40, _ if view.upward => above, _ => p.root_y as i32 + 22 };
                let x = if prefs[2] == 0 { x } else { (bounds.width as i32 - WIDTH as i32).max(0)/2 };
                let y = (view.anchor - if view.upward { 40 } else { 0 }) as i16;
                let w = c.generate_id()?;
                let g = c.generate_id()?;
                c.create_window(
                    0,
                    w,
                    self.root,
                    x as i16,
                    y,
                    WIDTH,
                    40,
                    0,
                    WindowClass::INPUT_OUTPUT,
                    0,
                    &CreateWindowAux::new()
                        .override_redirect(1)
                        .background_pixel(0x1a1e25),
                )?;
                c.create_gc(g, w, &CreateGCAux::new())?;
                use x11rb::wrapper::ConnectionExt as _;
                let opacity = c.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?.reply()?.atom;
                c.change_property32(PropMode::REPLACE, w, opacity, AtomEnum::CARDINAL, &[0xf2ffffff])?;
                let blur = c.intern_atom(false, b"_KDE_NET_WM_BLUR_BEHIND_REGION")?.reply()?.atom;
                c.change_property32(PropMode::REPLACE, w, blur, AtomEnum::CARDINAL, &[])?;
                let kind = c.intern_atom(false, b"_NET_WM_WINDOW_TYPE")?.reply()?.atom;
                let tooltip = c.intern_atom(false, b"_NET_WM_WINDOW_TYPE_TOOLTIP")?.reply()?.atom;
                c.change_property32(PropMode::REPLACE, w, kind, AtomEnum::ATOM, &[tooltip])?;
                shape::rectangles(c, SO::SET, SK::INPUT, ClipOrdering::UNSORTED, w, 0, 0, &[])?;
                view.frame.clear();
                self.hud = Some((w, g));
            }
            let (w, g) = self.hud.unwrap();
            // Compose one frame offscreen. The envelope follows the microphone, not a timer.
            let prev = self.levels[12];
            let input = level.clamp(0., 1.).sqrt();
            let filtered = prev + (input - prev) * if input > prev { 0.77 } else { 0.35 };
            self.levels.rotate_left(1);
            self.levels[12] = filtered;
            // Bound shaping work for long sessions without truncating the final paste.
            let tail = draft.char_indices().rev().nth(1023).map_or(draft, |(i, _)| &draft[i..]);
            let view = self.preview.as_mut().unwrap();
            let seconds = if finishing { view.seconds } else { view.started.elapsed().as_secs() };
            let stable = if draft.starts_with(committed) {
                committed.len().saturating_sub(draft.len()-tail.len())
            } else { 0 };
            let fresh = view.frame.is_empty();
            let mut changed = fresh || view.last != tail || seconds != view.seconds || stable != view.stable;
            if changed {
                view.seconds = seconds;
                view.words = draft.split_whitespace().count();
                view.stable = stable;
                view.frame = view.render(tail);
                tail.clone_into(&mut view.last);
            }
            let target = (view.frame.len()/ROW_BYTES) as u16;
            if view.shown != target {
                changed = true;
                let gap = view.shown.abs_diff(target);
                let step = gap.div_ceil(2).max(6).min(gap);
                let height = if fresh { target } else if view.shown < target { view.shown+step } else { view.shown-step };
                view.shown = height;
                let (width, radius) = if tail.is_empty() { (64, 20) } else { (WIDTH, 18) };
                    let y = view.anchor - if view.upward { height as i32 } else { 0 };
                    c.configure_window(w, &ConfigureWindowAux::new().y(y).height(height as u32))?;
                    let rows: Vec<_> = (0..height).map(|y| {
                        let edge = y.min(height - 1 - y) as f32 + 0.5;
                        let r = radius as f32;
                        let inset = (r - (r*r - (r-edge).max(0.).powi(2)).sqrt()).round() as u16;
                        Rectangle {
                            x: inset as i16,
                            y: y as i16,
                            width: width - 2*inset,
                            height: 1,
                        }
                    }).collect();
                    shape::rectangles(c, SO::SET, SK::BOUNDING, ClipOrdering::UNSORTED, w, 0, 0, &rows)?;
                if fresh { c.map_window(w)?; }
            }

            // Only the waveform changes between speech updates.
            let t = phase as f32 * 0.24;
            for i in 0..5 {
                let half = if finishing {
                    2. + 4. * (t - i as f32 * 0.8).sin().max(0.)
                } else {
                    2. + self.levels[4 + i * 2] * [6., 10., 13., 10., 6.][i]
                };
                let center = view.frame.len() / ROW_BYTES / 2;
                for y in center-16..center+16 {
                    for x in 16+i*7..21+i*7 {
                        let dx = x as f32 - (18+i*7) as f32;
                        let dy = ((y as f32 + 0.5 - center as f32).abs() - half + 2.).max(0.);
                        let alpha = (2.35 - dx.hypot(dy)).clamp(0., 1.);
                        let offset = (y * WIDTH as usize + x) * 4;
                        let tint = if finishing { [255, 190, 143] } else { [[199,222,105],[255,207,145],[255,179,212]][view.prefs[1] as usize] };
                        for k in 0..3 {
                            view.frame[offset+k] = (BG[k] as f32 * (1.-alpha) + tint[k] as f32 * alpha) as u8;
                        }
                    }
                }
            }
            let depth = c.setup().roots.iter().find(|r| r.root == self.root).unwrap().root_depth;
            // Keep each X11 request below 256 KiB. Only refresh the meter rows on idle ticks.
            let height = (target.min(view.shown)) as usize;
            let (start, end) = if changed { (0, height) } else { (height/2-16, height/2+16) };
            for row in (start..end).step_by(120) {
                let bottom = (row+120).min(end);
                c.put_image(ImageFormat::Z_PIXMAP, w, g, WIDTH, (bottom-row) as u16,
                    0, row as i16, 0, depth, &view.frame[row*ROW_BYTES..bottom*ROW_BYTES])?;
            }
            c.flush()?;
            Ok(())
        }
        pub fn focus(&self) -> Option<u32> {
            self.c
                .get_input_focus()
                .ok()?
                .reply()
                .ok()
                .map(|r| r.focus)
                .filter(|x| *x > 1)
        }
        pub fn modifiers_down(&self) -> bool {
            self.c.query_pointer(self.root).ok().and_then(|q| q.reply().ok())
                .is_some_and(|p| u16::from(p.mask) & (1|4|8|64) != 0)
        }
        pub fn paste(&mut self, window: u32, expected: &str) -> Result<()> {
            if self.clip.get_text()? != expected {
                return Err("Clipboard changed".into());
            }
            if self.focus() != Some(window) {
                return Err("Focus changed".into());
            }
            let mask = self.c.query_pointer(self.root)?.reply()?.mask;
            if u16::from(mask) & (1 | 4 | 8 | 64) != 0 {
                return Err("Release modifiers".into());
            }
            for (kind, key) in [(2, self.ctrl), (2, self.v), (3, self.v), (3, self.ctrl)] {
                xtest::fake_input(&self.c, kind, key, 0, self.root, 0, 0, 0)?;
            }
            self.c.flush()?;
            Ok(())
        }
    }
}
#[cfg(target_os = "linux")]
pub use platform::Keys;
#[cfg(any(target_os="macos", target_os="windows"))]
#[path = "native.rs"]
mod native;
#[cfg(any(target_os="macos", target_os="windows"))]
pub use native::{Keys, events};

#[cfg(not(any(target_os="macos", target_os="windows",target_os="linux")))]
pub struct Keys;
#[cfg(not(any(target_os="macos", target_os="windows",target_os="linux")))]
impl Keys {
    pub fn open(_: &str) -> Result<Self, ()> {
        Err(())
    }
    pub fn edge(&mut self) -> Option<bool> {
        None
    }
    pub fn hide(&mut self) {}
    pub fn modifiers_down(&self) -> bool { false }
    pub fn meter(&mut self, _: f32, _: usize, _: bool, _: &str, _: &str, _: [u8;3]) -> Result<(), ()> {
        Ok(())
    }
    pub fn focus(&self) -> Option<u32> {
        None
    }
    pub fn stage(&mut self, _: String) -> bool {
        false
    }
    pub fn paste(&mut self, _: u32, _: &str) -> Result<(), ()> {
        Err(())
    }
}

pub fn final_text(ready: bool, draft: &str) -> Option<String> {
    (ready && !draft.trim().is_empty()).then(|| draft.to_owned())
}

#[test]
fn paste_only_final_transcript() {
    for draft in ["من می", "من می", "من میروم…"] {
        assert_eq!(final_text(false, draft), None);
    }
    let text = "من می‌روم،  امروز.\nخط دوم";
    assert_eq!(final_text(true, text).as_deref(), Some(text));
    assert_eq!(final_text(true, "  "), None);
}
