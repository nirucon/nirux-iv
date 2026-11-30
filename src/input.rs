//! Controls: the keyboard (arrows or A and D steer the shield, Space or
//! Ctrl launch and fire, Enter, Esc or P), gamepads (see `pad.rs`, with the
//! left stick read as an analog value) and the mouse (handled by the game:
//! relative motion steers, the buttons launch and fire), merged into one
//! state per frame with edges for the menus.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    /// Launch the signal, fire the weapon.
    pub fire: bool,
    // Pressed this frame.
    pub p_left: bool,
    pub p_right: bool,
    pub p_up: bool,
    pub p_down: bool,
    pub p_fire: bool,
    pub p_start: bool,
    pub p_back: bool,
    /// The pad's left stick, -1 to 1.
    pub stick: f32,
}

impl Input {
    pub fn any_pressed(&self) -> bool {
        self.p_fire || self.p_start || self.p_back
    }
    pub fn any_dir(&self) -> bool {
        self.p_up || self.p_down || self.p_left || self.p_right
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Fire,
    Start,
    Back,
}

const KEYS: usize = 7;

pub const K_F11: u32 = 0xffc8;
pub const K_M: u32 = b'm' as u32;

pub fn map_key(sym: u32) -> Option<Key> {
    Some(match sym {
        0xff51 | 0x61 | 0xff96 => Key::Left,
        0xff53 | 0x64 | 0xff98 => Key::Right,
        0xff52 | 0x77 | 0xff97 => Key::Up,
        0xff54 | 0x73 | 0xff99 => Key::Down,
        0x20 | 0xffe3 | 0xffe4 | 0x78 | 0x7a | 0x6a | 0x6b => Key::Fire,
        0xff0d | 0xff8d => Key::Start,
        0xff1b | 0x70 | 0xff08 => Key::Back,
        _ => return None,
    })
}

pub struct Controls {
    held: [bool; KEYS],
    pressed: [bool; KEYS],
    pub pads: crate::pad::Pads,
    prev: [bool; KEYS],
}

impl Default for Controls {
    fn default() -> Self {
        Self::new()
    }
}

impl Controls {
    pub fn new() -> Controls {
        Controls {
            held: [false; KEYS],
            pressed: [false; KEYS],
            pads: crate::pad::Pads::new(),
            prev: [false; KEYS],
        }
    }

    /// Keyboard (and scripted) input only, for the self test.
    pub fn keyboard_only() -> Controls {
        let mut c = Controls::new();
        c.pads.enabled = false;
        c
    }

    pub fn key(&mut self, k: Key, down: bool) {
        let i = k as usize;
        if down && !self.held[i] {
            self.pressed[i] = true;
        }
        self.held[i] = down;
    }

    pub fn release_all(&mut self) {
        self.held = [false; KEYS];
    }

    /// The state for this frame (call once per frame).
    pub fn frame(&mut self) -> Input {
        self.pads.poll();
        // The pad's left, right, up, down, fire, lamp, start, back, jump:
        // every face button and shoulder launches and fires.
        let a = self.pads.actions();
        let j = [a[0], a[1], a[2], a[3], a[4] || a[5] || a[8], a[6], a[7]];
        let mut held = self.held;
        let mut p = self.pressed;
        for i in 0..KEYS {
            held[i] |= j[i];
            if j[i] && !self.prev[i] {
                p[i] = true;
            }
        }
        self.prev = j;
        self.pressed = [false; KEYS];
        Input {
            left: held[0],
            right: held[1],
            up: held[2],
            down: held[3],
            fire: held[4],
            p_left: p[0],
            p_right: p[1],
            p_up: p[2],
            p_down: p[3],
            p_fire: p[4],
            p_start: p[5],
            p_back: p[6],
            stick: self.pads.stick_x(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_map_and_edges_fire_once() {
        assert_eq!(map_key(0xff51), Some(Key::Left));
        assert_eq!(map_key(0x20), Some(Key::Fire));
        assert_eq!(map_key(0xffe3), Some(Key::Fire));
        assert_eq!(map_key(0x70), Some(Key::Back));
        assert_eq!(map_key(0x41), None);
        let mut c = Controls::keyboard_only();
        c.key(Key::Fire, true);
        let a = c.frame();
        assert!(a.fire && a.p_fire);
        let b = c.frame();
        assert!(b.fire && !b.p_fire);
        c.key(Key::Fire, false);
        assert!(!c.frame().fire);
    }
}
