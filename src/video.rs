//! The X11 window: one window with a hidden pointer, fullscreen through
//! `_NET_WM_STATE_FULLSCREEN` (or by covering the screen when no window
//! manager runs), the keyboard, and presenting the picture.
//!
//! Presenting: the 320x200 picture is scaled here by whole numbers, on the
//! CPU, straight into MIT-SHM shared memory (or sent with `PutImage` in
//! slices without it), and only the rows that changed are sent. Server side
//! scaling with RENDER exists but is opt-in (`NIRUX_RENDER=1`): it made an
//! amdgpu X session crash, so it is never the default.
//!
//! The pointer is hidden over the window. While a wall is played the
//! pointer is grabbed and only its relative motion counts: XInput2 raw
//! motion when the server has it (no pointer acceleration), else the
//! motion of the core pointer, warped back to the middle of the window
//! whenever it strays. The menus read the buttons and the wheel.
use crate::fb::Fb;
use crate::palette::Lut;
use crate::scale::{self, Layout};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::render::{self, ConnectionExt as _, PictOp, PictType};
use x11rb::protocol::shm::ConnectionExt as _;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Key {
        sym: u32,
        down: bool,
    },
    Close,
    Focus(bool),
    Visible(bool),
    /// The pointer moved, in window pixels.
    Motion {
        x: i32,
        y: i32,
    },
    /// Relative pointer motion in screen pixels while the pointer is
    /// grabbed.
    Rel {
        dx: f32,
        dy: f32,
    },
    /// A pointer button (1 left, 2 middle, 3 right, 4 and 5 the wheel).
    Button {
        b: u8,
        down: bool,
        x: i32,
        y: i32,
    },
}

struct Shm {
    seg: u32,
    addr: *mut u8,
    size: usize,
}

/// Server side scaling with RENDER.
struct Render {
    pixmap: Pixmap,
    gc: Gcontext,
    src: render::Picture,
    dst: render::Picture,
    argb: Option<render::Pictformat>,
    scale: i32,
    scan: Option<(i32, Pixmap, render::Picture)>,
}

pub struct Video {
    c: RustConnection,
    root: Window,
    win: Window,
    gc: Gcontext,
    depth: u8,
    screen_w: u16,
    screen_h: u16,
    wm_delete: Atom,
    net_wm_state: Atom,
    net_fullscreen: Atom,
    has_wm: bool,
    theme_atom: Atom,
    shm: Option<Shm>,
    shm_ok: bool,
    min_keycode: u8,
    per: u8,
    keysyms: Vec<u32>,
    pub w: i32,
    pub h: i32,
    pub fullscreen: bool,
    border: Option<u32>,
    border_layout: Option<Layout>,
    scratch: Vec<u32>,
    /// The last picture sent, to send only the rows that changed.
    last: Vec<u8>,
    last_key: Option<(Layout, bool, usize)>,
    render: Option<Render>,
    /// XInput2 raw motion is selected on the root window.
    xi2: bool,
    /// The pointer is grabbed for relative motion.
    pub grabbed: bool,
    /// Where the core pointer was last seen (for motion without XInput2).
    last_ptr: Option<(i32, i32)>,
}

const WIN_W: u16 = 960;
const WIN_H: u16 = 600;

impl Video {
    pub fn open(fullscreen: bool) -> Res<Video> {
        let (c, screen) = x11rb::connect(None)?;
        let s = c.setup().roots[screen].clone();
        let names = [
            "WM_PROTOCOLS",
            "WM_DELETE_WINDOW",
            "_NET_WM_NAME",
            "UTF8_STRING",
            "_NET_WM_STATE",
            "_NET_WM_STATE_FULLSCREEN",
            "_NET_WM_PID",
            "_NET_SUPPORTING_WM_CHECK",
            "_NET_WM_ICON",
            "_NIRUWM_THEME",
        ];
        let cookies: Vec<_> = names
            .iter()
            .map(|n| c.intern_atom(false, n.as_bytes()))
            .collect::<Result<_, _>>()?;
        let mut a = Vec::new();
        for ck in cookies {
            a.push(ck.reply()?.atom);
        }
        let has_wm = c
            .get_property(false, s.root, a[7], AtomEnum::WINDOW, 0, 1)?
            .reply()
            .map(|r| r.value_len > 0)
            .unwrap_or(false);
        let win = c.generate_id()?;
        let (w, h) = if fullscreen && !has_wm {
            (s.width_in_pixels, s.height_in_pixels)
        } else {
            (WIN_W, WIN_H)
        };
        c.create_window(
            s.root_depth,
            win,
            s.root,
            0,
            0,
            w,
            h,
            0,
            WindowClass::INPUT_OUTPUT,
            s.root_visual,
            &CreateWindowAux::new()
                .background_pixel(0)
                .bit_gravity(Gravity::NORTH_WEST)
                .event_mask(
                    EventMask::EXPOSURE
                        | EventMask::KEY_PRESS
                        | EventMask::KEY_RELEASE
                        | EventMask::STRUCTURE_NOTIFY
                        | EventMask::VISIBILITY_CHANGE
                        | EventMask::FOCUS_CHANGE
                        | EventMask::BUTTON_PRESS
                        | EventMask::BUTTON_RELEASE
                        | EventMask::POINTER_MOTION,
                ),
        )?;
        let class = b"nirux-iv\0nirux-iv\0";
        c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            class,
        )?;
        c.change_property32(PropMode::REPLACE, win, a[0], AtomEnum::ATOM, &[a[1]])?;
        c.change_property32(
            PropMode::REPLACE,
            win,
            a[6],
            AtomEnum::CARDINAL,
            &[std::process::id()],
        )?;
        let title = b"NIRUX";
        c.change_property8(PropMode::REPLACE, win, a[2], a[3], title)?;
        c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            title,
        )?;
        c.change_property32(PropMode::REPLACE, win, a[8], AtomEnum::CARDINAL, &icon())?;
        if fullscreen && has_wm {
            c.change_property32(PropMode::REPLACE, win, a[4], AtomEnum::ATOM, &[a[5]])?;
        }
        // An invisible pointer over the game.
        let pm = c.generate_id()?;
        c.create_pixmap(1, pm, win, 1, 1)?;
        let cur = c.generate_id()?;
        c.create_cursor(cur, pm, pm, 0, 0, 0, 0, 0, 0, 0, 0)?;
        c.change_window_attributes(win, &ChangeWindowAttributesAux::new().cursor(cur))?;
        c.free_pixmap(pm)?;
        let gc = c.generate_id()?;
        c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0))?;
        let shm_ok = c
            .extension_information(x11rb::protocol::shm::X11_EXTENSION_NAME)?
            .is_some()
            && c.shm_query_version()
                .ok()
                .and_then(|r| r.reply().ok())
                .is_some()
            && std::env::var_os("NIRU_NO_SHM").is_none();
        let (min_keycode, max_keycode) = (c.setup().min_keycode, c.setup().max_keycode);
        let map = c
            .get_keyboard_mapping(min_keycode, max_keycode - min_keycode + 1)?
            .reply()?;
        // Server-side scaling (RENDER with a transform) is opt-in: on an AMD
        // laptop (Xorg with glamor, amdgpu) it made the GPU fault and took the
        // whole X session down after about a minute. Scaling here and sending
        // the finished picture with MIT-SHM is what the rest of the suite does.
        let render = if std::env::var_os("NIRUX_RENDER").is_some_and(|v| v == "1") {
            init_render(&c, win, s.root_visual, s.root_depth)
        } else {
            None
        };
        c.map_window(win)?;
        let xi2 = std::env::var_os("NIRUX_NO_XI2").is_none() && select_raw_motion(&c, s.root);
        c.flush()?;
        Ok(Video {
            xi2,
            grabbed: false,
            last_ptr: None,
            root: s.root,
            win,
            gc,
            depth: s.root_depth,
            screen_w: s.width_in_pixels,
            screen_h: s.height_in_pixels,
            wm_delete: a[1],
            net_wm_state: a[4],
            net_fullscreen: a[5],
            has_wm,
            theme_atom: a[9],
            shm: None,
            shm_ok,
            min_keycode,
            per: map.keysyms_per_keycode,
            keysyms: map.keysyms,
            w: w as i32,
            h: h as i32,
            fullscreen,
            border: None,
            border_layout: None,
            scratch: Vec::new(),
            last: Vec::new(),
            last_key: None,
            render,
            c,
        })
    }

    pub fn set_fullscreen(&mut self, on: bool) -> Res<()> {
        self.fullscreen = on;
        if self.has_wm {
            let ev = ClientMessageEvent::new(
                32,
                self.win,
                self.net_wm_state,
                [u32::from(on), self.net_fullscreen, 0, 1, 0],
            );
            self.c.send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                ev,
            )?;
        } else {
            let (w, h) = if on {
                (self.screen_w as u32, self.screen_h as u32)
            } else {
                (WIN_W as u32, WIN_H as u32)
            };
            self.c.configure_window(
                self.win,
                &ConfigureWindowAux::new().x(0).y(0).width(w).height(h),
            )?;
        }
        self.c.flush()?;
        Ok(())
    }

    /// The theme NIRUWM publishes on the root window, if any.
    pub fn root_theme(&self) -> Option<String> {
        let r = self
            .c
            .get_property(false, self.root, self.theme_atom, AtomEnum::ANY, 0, 64)
            .ok()?
            .reply()
            .ok()?;
        let s = String::from_utf8(r.value).ok()?;
        (!s.is_empty()).then_some(s)
    }

    fn keysym(&self, keycode: u8) -> u32 {
        let idx = (keycode.saturating_sub(self.min_keycode)) as usize * self.per as usize;
        self.keysyms.get(idx).copied().unwrap_or(0)
    }

    /// Everything that happened since the last call. Key repeats (a release
    /// followed by a press with the same time) are dropped.
    pub fn poll(&mut self) -> Res<Vec<Ev>> {
        let mut raw = Vec::new();
        while let Some(e) = self.c.poll_for_event()? {
            raw.push(e);
        }
        let mut out = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            match &raw[i] {
                Event::KeyPress(k) => out.push(Ev::Key {
                    sym: self.keysym(k.detail),
                    down: true,
                }),
                Event::KeyRelease(k) => {
                    if let Some(Event::KeyPress(n)) = raw.get(i + 1) {
                        if n.detail == k.detail && n.time == k.time {
                            i += 2;
                            continue;
                        }
                    }
                    out.push(Ev::Key {
                        sym: self.keysym(k.detail),
                        down: false,
                    });
                }
                Event::ConfigureNotify(c) if c.window == self.win => {
                    if c.width as i32 != self.w || c.height as i32 != self.h {
                        self.w = c.width as i32;
                        self.h = c.height as i32;
                        self.border_layout = None;
                    }
                }
                Event::Expose(_) => {
                    self.border_layout = None;
                    self.last_key = None;
                }
                Event::ClientMessage(m) if m.data.as_data32()[0] == self.wm_delete => {
                    out.push(Ev::Close)
                }
                Event::MotionNotify(m) if self.grabbed => {
                    let (x, y) = (m.event_x as i32, m.event_y as i32);
                    if !self.xi2 {
                        if let Some((lx, ly)) = self.last_ptr {
                            let (dx, dy) = (x - lx, y - ly);
                            if dx != 0 || dy != 0 {
                                out.push(Ev::Rel {
                                    dx: dx as f32,
                                    dy: dy as f32,
                                });
                            }
                        }
                    }
                    self.last_ptr = Some((x, y));
                    // Back to the middle before the pointer reaches an edge.
                    let (cx, cy) = (self.w / 2, self.h / 2);
                    if (x - cx).abs() > self.w / 4 || (y - cy).abs() > self.h / 4 {
                        self.warp_centre()?;
                    }
                }
                Event::MotionNotify(m) => {
                    // Only the last motion of a burst matters.
                    if !matches!(raw.get(i + 1), Some(Event::MotionNotify(_))) {
                        out.push(Ev::Motion {
                            x: m.event_x as i32,
                            y: m.event_y as i32,
                        })
                    }
                }
                Event::XinputRawMotion(r) if self.grabbed => {
                    let (dx, dy) = raw_delta(r);
                    if dx != 0.0 || dy != 0.0 {
                        out.push(Ev::Rel { dx, dy });
                    }
                }
                Event::ButtonPress(b) => out.push(Ev::Button {
                    b: b.detail,
                    down: true,
                    x: b.event_x as i32,
                    y: b.event_y as i32,
                }),
                Event::ButtonRelease(b) => out.push(Ev::Button {
                    b: b.detail,
                    down: false,
                    x: b.event_x as i32,
                    y: b.event_y as i32,
                }),
                Event::FocusIn(_) => out.push(Ev::Focus(true)),
                Event::FocusOut(_) => out.push(Ev::Focus(false)),
                Event::VisibilityNotify(v) => {
                    out.push(Ev::Visible(v.state != Visibility::FULLY_OBSCURED))
                }
                Event::UnmapNotify(_) => out.push(Ev::Visible(false)),
                Event::MapNotify(_) => out.push(Ev::Visible(true)),
                _ => {}
            }
            i += 1;
        }
        Ok(out)
    }

    fn warp_centre(&mut self) -> Res<()> {
        let (cx, cy) = (self.w / 2, self.h / 2);
        self.c
            .warp_pointer(x11rb::NONE, self.win, 0, 0, 0, 0, cx as i16, cy as i16)?;
        self.last_ptr = Some((cx, cy));
        Ok(())
    }

    /// Grab the pointer for relative motion (while a wall is played), or
    /// let it go (menus, pause, losing the focus).
    pub fn set_grab(&mut self, on: bool) -> Res<()> {
        if on == self.grabbed {
            return Ok(());
        }
        if on {
            let r = self
                .c
                .grab_pointer(
                    true,
                    self.win,
                    EventMask::POINTER_MOTION | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                    self.win,
                    x11rb::NONE,
                    x11rb::CURRENT_TIME,
                )?
                .reply();
            // Without the grab (another program holds one) the warping
            // still keeps the pointer in the window.
            if std::env::var_os("NIRUX_DEBUG").is_some() {
                eprintln!(
                    "nirux-iv: pointer grab {:?}, raw motion {}",
                    r.as_ref().map(|r| r.status),
                    self.xi2
                );
            }
            self.grabbed = true;
            self.warp_centre()?;
        } else {
            self.c.ungrab_pointer(x11rb::CURRENT_TIME)?;
            self.grabbed = false;
            self.last_ptr = None;
        }
        self.c.flush()?;
        Ok(())
    }

    /// Whether relative motion comes as XInput2 raw motion.
    pub fn raw_motion(&self) -> bool {
        self.xi2
    }

    fn ensure_shm(&mut self, bytes: usize) -> bool {
        if !self.shm_ok {
            return false;
        }
        if self.shm.as_ref().is_some_and(|s| s.size >= bytes) {
            return true;
        }
        self.drop_shm();
        let size = bytes.next_multiple_of(1 << 20);
        unsafe {
            let id = libc::shmget(libc::IPC_PRIVATE, size, libc::IPC_CREAT | 0o600);
            if id < 0 {
                self.shm_ok = false;
                return false;
            }
            let addr = libc::shmat(id, std::ptr::null(), 0);
            if addr as isize == -1 {
                libc::shmctl(id, libc::IPC_RMID, std::ptr::null_mut());
                self.shm_ok = false;
                return false;
            }
            let Ok(seg) = self.c.generate_id() else {
                return false;
            };
            let attached = self
                .c
                .shm_attach(seg, id as u32, false)
                .ok()
                .and_then(|ck| ck.check().ok())
                .is_some();
            libc::shmctl(id, libc::IPC_RMID, std::ptr::null_mut());
            if !attached {
                libc::shmdt(addr);
                self.shm_ok = false;
                return false;
            }
            self.shm = Some(Shm {
                seg,
                addr: addr as *mut u8,
                size,
            });
        }
        true
    }

    fn drop_shm(&mut self) {
        if let Some(s) = self.shm.take() {
            let _ = self.c.shm_detach(s.seg);
            unsafe { libc::shmdt(s.addr as *const libc::c_void) };
        }
    }

    /// Paint the border: the window background in the border colour, and
    /// the four strips around the game cleared to it.
    fn paint_border(&mut self, lay: Layout, rgb: u32) -> Res<()> {
        self.c.change_window_attributes(
            self.win,
            &ChangeWindowAttributesAux::new().background_pixel(rgb),
        )?;
        let w = self.w as u16;
        let strips = [
            (0, 0, w, lay.y as u16),
            (
                0,
                (lay.y + lay.h) as i16,
                w,
                (self.h - lay.y - lay.h).max(0) as u16,
            ),
            (0, lay.y as i16, lay.x as u16, lay.h as u16),
            (
                (lay.x + lay.w) as i16,
                lay.y as i16,
                (self.w - lay.x - lay.w).max(0) as u16,
                lay.h as u16,
            ),
        ];
        for (x, y, sw, sh) in strips {
            if sw > 0 && sh > 0 {
                self.c.clear_area(false, self.win, x, y, sw, sh)?;
            }
        }
        Ok(())
    }

    /// Scale the picture into the window and wait until the server has it.
    pub fn present(&mut self, fb: &Fb, lut: &Lut, border: u8, crt: bool) -> Res<()> {
        let lay = scale::layout(self.w, self.h);
        let rgb = lut.rgb(border);
        if self.border != Some(rgb) || self.border_layout != Some(lay) {
            self.paint_border(lay, rgb)?;
            self.border = Some(rgb);
            self.border_layout = Some(lay);
        }
        if self.render.is_some() {
            return self.present_render(fb, lut, lay, crt);
        }
        let n = (lay.w * lay.h) as usize;
        // Only the rows that changed since the last frame are scaled and
        // sent; an unchanged picture costs nothing.
        let key = (lay, crt, lut.color.as_ptr() as usize);
        let (r0, r1) = if self.last_key == Some(key) && self.last.len() == fb.px.len() {
            scale::changed_rows(&self.last, &fb.px)
        } else {
            (0, crate::fb::H as usize)
        };
        if r0 >= r1 {
            return Ok(());
        }
        self.last.clear();
        self.last.extend_from_slice(&fb.px);
        self.last_key = Some(key);
        let s32 = lay.scale as usize;
        let (y0, hh) = (r0 * s32, (r1 - r0) * s32);
        if self.ensure_shm(n * 4) {
            let s = self.shm.as_ref().unwrap();
            // SAFETY: the segment is page aligned and at least n*4 bytes.
            let dst = unsafe { std::slice::from_raw_parts_mut(s.addr as *mut u32, n) };
            scale::upscale_rows(&fb.px, lut, lay.scale, crt, dst, r0, r1);
            self.c.shm_put_image(
                self.win,
                self.gc,
                lay.w as u16,
                lay.h as u16,
                0,
                y0 as u16,
                lay.w as u16,
                hh as u16,
                lay.x as i16,
                (lay.y as usize + y0) as i16,
                self.depth,
                ImageFormat::Z_PIXMAP.into(),
                false,
                s.seg,
                0,
            )?;
        } else {
            if self.scratch.len() < n {
                self.scratch.resize(n, 0);
            }
            scale::upscale_rows(&fb.px, lut, lay.scale, crt, &mut self.scratch[..n], r0, r1);
            // SAFETY: plain u32 pixels viewed as bytes.
            let bytes =
                unsafe { std::slice::from_raw_parts(self.scratch.as_ptr() as *const u8, n * 4) };
            let max = self.c.maximum_request_bytes().saturating_sub(64).max(4096);
            let row = lay.w as usize * 4;
            let rows = (max / row).max(1);
            let mut y = y0;
            while y < y0 + hh {
                let k = rows.min(y0 + hh - y);
                self.c.put_image(
                    ImageFormat::Z_PIXMAP,
                    self.win,
                    self.gc,
                    lay.w as u16,
                    k as u16,
                    lay.x as i16,
                    (lay.y as usize + y) as i16,
                    0,
                    self.depth,
                    &bytes[y * row..(y + k) * row],
                )?;
                y += k;
            }
        }
        self.c.get_input_focus()?.reply()?;
        Ok(())
    }
}

impl Video {
    /// The RENDER path: upload 320x200, let the server scale it.
    fn present_render(&mut self, fb: &Fb, lut: &Lut, lay: Layout, crt: bool) -> Res<()> {
        let (w, h) = (crate::fb::W as usize, crate::fb::H as usize);
        let n = w * h;
        let use_shm = self.ensure_shm(n * 4);
        let Some(r) = self.render.as_mut() else {
            return Ok(());
        };
        if use_shm {
            let s = self.shm.as_ref().unwrap();
            // SAFETY: the segment is page aligned and at least n*4 bytes.
            let dst = unsafe { std::slice::from_raw_parts_mut(s.addr as *mut u32, n) };
            for (o, &p) in dst.iter_mut().zip(fb.px.iter()) {
                *o = lut.color[p as usize];
            }
            self.c.shm_put_image(
                r.pixmap,
                r.gc,
                w as u16,
                h as u16,
                0,
                0,
                w as u16,
                h as u16,
                0,
                0,
                self.depth,
                ImageFormat::Z_PIXMAP.into(),
                false,
                s.seg,
                0,
            )?;
        } else {
            if self.scratch.len() < n {
                self.scratch.resize(n, 0);
            }
            for (o, &p) in self.scratch.iter_mut().zip(fb.px.iter()) {
                *o = lut.color[p as usize];
            }
            // SAFETY: plain u32 pixels viewed as bytes.
            let bytes =
                unsafe { std::slice::from_raw_parts(self.scratch.as_ptr() as *const u8, n * 4) };
            let rows = (self.c.maximum_request_bytes().saturating_sub(64) / (w * 4)).clamp(1, h);
            let mut y = 0;
            while y < h {
                let k = rows.min(h - y);
                self.c.put_image(
                    ImageFormat::Z_PIXMAP,
                    r.pixmap,
                    r.gc,
                    w as u16,
                    k as u16,
                    0,
                    y as i16,
                    0,
                    self.depth,
                    &bytes[y * w * 4..(y + k) * w * 4],
                )?;
                y += k;
            }
        }
        if r.scale != lay.scale {
            let f = 65536 / lay.scale.max(1);
            self.c.render_set_picture_transform(
                r.src,
                render::Transform {
                    matrix11: f,
                    matrix12: 0,
                    matrix13: 0,
                    matrix21: 0,
                    matrix22: f,
                    matrix23: 0,
                    matrix31: 0,
                    matrix32: 0,
                    matrix33: 65536,
                },
            )?;
            r.scale = lay.scale;
        }
        self.c.render_composite(
            PictOp::SRC,
            r.src,
            x11rb::NONE,
            r.dst,
            0,
            0,
            0,
            0,
            lay.x as i16,
            lay.y as i16,
            lay.w as u16,
            lay.h as u16,
        )?;
        let dark = scale::dark_rows(lay.scale);
        if crt && dark > 0 {
            if let Some(fmt) = r.argb {
                if r.scan.as_ref().map(|s| s.0) != Some(lay.scale) {
                    if let Some((_, pm, pic)) = r.scan.take() {
                        let _ = self.c.render_free_picture(pic);
                        let _ = self.c.free_pixmap(pm);
                    }
                    // One column of the scanline pattern: clear rows, then
                    // the dark ones (black at 48 percent).
                    let pm = self.c.generate_id()?;
                    self.c
                        .create_pixmap(32, pm, self.win, 1, lay.scale as u16)?;
                    let gc = self.c.generate_id()?;
                    self.c.create_gc(gc, pm, &CreateGCAux::new())?;
                    let mut data = Vec::new();
                    for row in 0..lay.scale {
                        let a: u32 = if row >= lay.scale - dark {
                            0x7a00_0000
                        } else {
                            0
                        };
                        data.extend_from_slice(&a.to_le_bytes());
                    }
                    self.c.put_image(
                        ImageFormat::Z_PIXMAP,
                        pm,
                        gc,
                        1,
                        lay.scale as u16,
                        0,
                        0,
                        0,
                        32,
                        &data,
                    )?;
                    self.c.free_gc(gc)?;
                    let pic = self.c.generate_id()?;
                    self.c.render_create_picture(
                        pic,
                        pm,
                        fmt,
                        &render::CreatePictureAux::new().repeat(render::Repeat::NORMAL),
                    )?;
                    r.scan = Some((lay.scale, pm, pic));
                }
                if let Some((_, _, pic)) = r.scan {
                    self.c.render_composite(
                        PictOp::OVER,
                        pic,
                        x11rb::NONE,
                        r.dst,
                        0,
                        0,
                        0,
                        0,
                        lay.x as i16,
                        lay.y as i16,
                        lay.w as u16,
                        lay.h as u16,
                    )?;
                }
            }
        }
        // Wait until the server has read the shared image.
        self.c.get_input_focus()?.reply()?;
        Ok(())
    }
}

/// Ask for XInput2 raw motion on the root window: unaccelerated pointer
/// deltas. False when the server has no XInput 2.
fn select_raw_motion(c: &RustConnection, root: Window) -> bool {
    use x11rb::protocol::xinput::{self, ConnectionExt as _};
    let have = c
        .extension_information(xinput::X11_EXTENSION_NAME)
        .ok()
        .flatten()
        .is_some();
    if !have {
        return false;
    }
    let v = c
        .xinput_xi_query_version(2, 0)
        .ok()
        .and_then(|ck| ck.reply().ok());
    if !v.is_some_and(|v| v.major_version >= 2) {
        return false;
    }
    c.xinput_xi_select_events(
        root,
        &[xinput::EventMask {
            // All master devices.
            deviceid: 1,
            mask: vec![xinput::XIEventMask::RAW_MOTION],
        }],
    )
    .ok()
    .and_then(|ck| ck.check().ok())
    .is_some()
}

/// The x and y of a raw motion event (unaccelerated, when the device
/// reports them).
fn raw_delta(r: &x11rb::protocol::xinput::RawMotionEvent) -> (f32, f32) {
    let fp =
        |v: &x11rb::protocol::xinput::Fp3232| v.integral as f32 + v.frac as f32 / 4_294_967_296.0;
    let mut k = 0;
    let (mut dx, mut dy) = (0.0, 0.0);
    let mask = r.valuator_mask.first().copied().unwrap_or(0);
    for axis in 0..2 {
        if mask & (1 << axis) != 0 {
            let v = r
                .axisvalues_raw
                .get(k)
                .or_else(|| r.axisvalues.get(k))
                .map(fp)
                .unwrap_or(0.0);
            if axis == 0 {
                dx = v;
            } else {
                dy = v;
            }
            k += 1;
        }
    }
    (dx, dy)
}

/// Set up RENDER scaling, or None when the server cannot do it.
fn init_render(c: &RustConnection, win: Window, visual: Visualid, depth: u8) -> Option<Render> {
    c.extension_information(render::X11_EXTENSION_NAME).ok()??;
    c.render_query_version(0, 11).ok()?.reply().ok()?;
    let formats = c.render_query_pict_formats().ok()?.reply().ok()?;
    let mut vis_fmt = None;
    for sc in &formats.screens {
        for d in &sc.depths {
            for v in &d.visuals {
                if v.visual == visual {
                    vis_fmt = Some(v.format);
                }
            }
        }
    }
    let vis_fmt = vis_fmt?;
    let argb = formats
        .formats
        .iter()
        .find(|f| {
            f.depth == 32
                && f.type_ == PictType::DIRECT
                && f.direct.alpha_mask == 0xff
                && f.direct.alpha_shift == 24
                && f.direct.red_shift == 16
        })
        .map(|f| f.id);
    let pixmap = c.generate_id().ok()?;
    c.create_pixmap(depth, pixmap, win, crate::fb::W as u16, crate::fb::H as u16)
        .ok()?
        .check()
        .ok()?;
    let gc = c.generate_id().ok()?;
    c.create_gc(gc, pixmap, &CreateGCAux::new().graphics_exposures(0))
        .ok()?;
    let src = c.generate_id().ok()?;
    c.render_create_picture(src, pixmap, vis_fmt, &render::CreatePictureAux::new())
        .ok()?
        .check()
        .ok()?;
    let dst = c.generate_id().ok()?;
    c.render_create_picture(dst, win, vis_fmt, &render::CreatePictureAux::new())
        .ok()?
        .check()
        .ok()?;
    c.render_set_picture_filter(src, b"nearest", &[])
        .ok()?
        .check()
        .ok()?;
    Some(Render {
        pixmap,
        gc,
        src,
        dst,
        argb,
        scale: 0,
        scan: None,
    })
}

impl Drop for Video {
    fn drop(&mut self) {
        self.drop_shm();
        let _ = self.c.flush();
    }
}

/// A 32x32 window icon: the hero's helmet over a raster bar, in C64 colours.
fn icon() -> Vec<u32> {
    let art = crate::art::icon_rows();
    let mut v = vec![32u32, 32];
    for y in 0..32 {
        for x in 0..32 {
            let band = [
                0x352879u32,
                0x6c5eb5,
                0x70a4b2,
                0xffffff,
                0x70a4b2,
                0x6c5eb5,
                0x352879,
            ];
            let bg = if (12..19).contains(&y) {
                band[(y - 12) as usize]
            } else {
                0x000000
            };
            let c = art[y as usize]
                .as_bytes()
                .get(x as usize)
                .copied()
                .unwrap_or(b'.');
            let px = match c {
                b'.' => bg,
                d => {
                    let i = (d as char).to_digit(16).unwrap_or(0) as usize;
                    crate::palette::C64[i]
                }
            };
            v.push(0xff00_0000 | px);
        }
    }
    v
}
