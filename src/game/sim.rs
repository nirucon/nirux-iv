//! The deterministic simulation of one wall: the bricks of noise, ECHO's
//! signal (the ball), NIRUX's shield (the paddle), the power-ups, the
//! weapons and the guardians, stepped 60 times a second from a `Ctl`
//! (what the player or the bot does) and nothing else. Drawing reads it;
//! it never reads the clock, the screen or the sound, so a run replays
//! exactly and the tests can play every wall.
//!
//! The ball moves in sub-steps of at most one pixel, x then y, and stops
//! at the first solid thing on each axis, so it cannot pass through a
//! brick at any speed.
use super::common::Rng;
use super::walls::{self, Bell, WallDef, COLS, ROWS};
use crate::config::Difficulty;
use crate::sfx::Sfx;

pub use super::boss::{Bolt, Boss, Minion};

pub const CW: f32 = 16.0;
pub const CH: f32 = 8.0;
pub const FX0: f32 = 8.0;
pub const FX1: f32 = FX0 + COLS as f32 * CW;
pub const FY0: f32 = 12.0;
/// The top of the brick grid (before the wall descends).
pub const GY0: f32 = 20.0;
/// The top of the shield's beam.
pub const SHIELD_Y: f32 = 180.0;
/// The safety net.
pub const NET_Y: f32 = 197.0;
/// Below this the signal is lost.
pub const LOST_Y: f32 = 206.0;
/// The steepest the signal may fly flat: its vertical share never drops
/// below this, so it never runs along a row forever.
pub const MIN_DY: f32 = 0.42;
/// The stage where the Reaper gives NIRUX the scythe.
pub const REAPERS_FIELD: usize = 21;
/// At most this many signals at once.
pub const MAX_BALLS: usize = 12;
/// Frames without progress before the anti-stall nudges the signal.
pub const STALL: u32 = 60 * 8;

/// A cell's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Empty,
    Noise,
    Hard,
    /// The firewall: never breaks.
    Wall,
    /// A static seed: regrows noise around it.
    Seed,
    /// Splits into two halves when hit.
    Fork,
    /// What a fork leaves: `halves` says which are still there.
    Half,
    /// An explosive packet: clears its neighbours.
    Bomb,
    /// Sends the signal straight back.
    Mirror,
    /// Deflectors: bounce and bend the signal, never break.
    DeflA,
    DeflB,
    /// Drops bits to catch.
    Bits,
    /// Only a weapon breaks it.
    Lock,
    /// A portal, paired by `col`.
    Portal,
    /// A cron bell.
    Bell,
    /// A glass pane: the signal passes and bends, the pane shatters.
    Glass,
    /// A lamp: lit even in the dark.
    Lamp,
}

impl K {
    /// The ball stops at it.
    pub fn solid(self) -> bool {
        !matches!(self, K::Empty | K::Portal | K::Glass)
    }
    /// The ball can never break it.
    pub fn unbreakable(self) -> bool {
        matches!(self, K::Wall | K::DeflA | K::DeflB | K::Lock | K::Portal)
    }
    /// It must go for the wall to fall.
    pub fn required(self) -> bool {
        !matches!(
            self,
            K::Empty | K::Wall | K::DeflA | K::DeflB | K::Lock | K::Portal
        )
    }
    pub fn points(self) -> u32 {
        match self {
            K::Noise => 10,
            K::Hard => 40,
            K::Seed => 150,
            K::Fork => 20,
            K::Half => 15,
            K::Bomb => 30,
            K::Mirror => 60,
            K::Bits => 25,
            K::Lock => 250,
            K::Bell => 100,
            K::Glass => 40,
            K::Lamp => 30,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub k: K,
    pub hp: u8,
    /// Colour variant (noise 0 to 7, 8 regrown static), portal pair.
    pub col: u8,
    /// 1 carries a power-up, 2 a weapon.
    pub drop: u8,
    /// A fork's halves: bit 0 left, bit 1 right.
    pub halves: u8,
    /// Frames of the hit flash.
    pub flash: u8,
    /// Frames since it grew (regrown bricks fade in).
    pub grow: u8,
}

impl Cell {
    pub const EMPTY: Cell = Cell {
        k: K::Empty,
        hp: 0,
        col: 0,
        drop: 0,
        halves: 0,
        flash: 0,
        grow: 255,
    };
    pub fn of(k: K, hp: u8, col: u8) -> Cell {
        Cell {
            k,
            hp,
            col,
            ..Cell::EMPTY
        }
    }
}

/// A map character as a cell (hardness from the difficulty).
pub fn cell_of(ch: u8, diff: Difficulty) -> Cell {
    let noise = |c: u8| Cell::of(K::Noise, 1, c);
    match ch {
        b'a' => noise(0),
        b'c' => noise(1),
        b'd' => noise(2),
        b'e' => noise(3),
        b'h' => noise(4),
        b'i' => noise(5),
        b'j' => noise(6),
        b'k' => noise(7),
        b'2' => Cell::of(K::Hard, diff.pick(1, 2, 2), 0),
        b'3' => Cell::of(K::Hard, diff.pick(2, 3, 3), 0),
        b'#' => Cell::of(K::Wall, 1, 0),
        b's' => Cell::of(K::Seed, diff.pick(1, 2, 2), 8),
        b'f' => Cell::of(K::Fork, 1, 0),
        b'x' => Cell::of(K::Bomb, 1, 0),
        b'm' => Cell::of(K::Mirror, 2, 0),
        b'/' => Cell::of(K::DeflA, 1, 0),
        b'\\' => Cell::of(K::DeflB, 1, 0),
        b'b' => Cell::of(K::Bits, 1, 3),
        b'L' => Cell::of(K::Lock, 2, 0),
        b'P' | b'p' => Cell::of(K::Portal, 1, 0),
        b'Q' | b'q' => Cell::of(K::Portal, 1, 1),
        b'B' => Cell::of(K::Bell, diff.pick(2, 3, 3), 0),
        b'g' => Cell::of(K::Glass, 1, 0),
        b'l' => Cell::of(K::Lamp, 1, 5),
        b'?' => Cell {
            drop: 1,
            ..noise(5)
        },
        b'!' => Cell {
            drop: 2,
            ..noise(6)
        },
        _ => Cell::EMPTY,
    }
}

/// Power-ups, daemon icons and weapons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pw {
    Fork,
    Hold,
    Wide,
    Slow,
    Pierce,
    Heavy,
    Magnet,
    Net,
    Scarf,
    Shrink,
    Reverse,
    Fast,
    Fog,
    Beam,
    Pulse,
    Homing,
    Scythe,
}

pub const ALL_PW: [Pw; 17] = [
    Pw::Fork,
    Pw::Hold,
    Pw::Wide,
    Pw::Slow,
    Pw::Pierce,
    Pw::Heavy,
    Pw::Magnet,
    Pw::Net,
    Pw::Scarf,
    Pw::Shrink,
    Pw::Reverse,
    Pw::Fast,
    Pw::Fog,
    Pw::Beam,
    Pw::Pulse,
    Pw::Homing,
    Pw::Scythe,
];

impl Pw {
    pub fn daemon(self) -> bool {
        matches!(self, Pw::Shrink | Pw::Reverse | Pw::Fast | Pw::Fog)
    }
    pub fn weapon(self) -> bool {
        matches!(self, Pw::Beam | Pw::Pulse | Pw::Homing | Pw::Scythe)
    }
    pub fn name(self) -> &'static str {
        match self {
            Pw::Fork => "FORK",
            Pw::Hold => "ECHO HOLD",
            Pw::Wide => "WIDE SHIELD",
            Pw::Slow => "SLOW CLOCK",
            Pw::Pierce => "PIERCE",
            Pw::Heavy => "HEAVY SIGNAL",
            Pw::Magnet => "MAGNET",
            Pw::Net => "SHIELD FLOOR",
            Pw::Scarf => "SCARF",
            Pw::Shrink => "SHRINK",
            Pw::Reverse => "REVERSE",
            Pw::Fast => "FAST SIGNAL",
            Pw::Fog => "FOG",
            Pw::Beam => "VISOR BEAM",
            Pw::Pulse => "PULSE",
            Pw::Homing => "HOMING BITS",
            Pw::Scythe => "SCYTHE",
        }
    }
    /// Shots (or sweeps) a weapon brings.
    pub fn ammo(self) -> u16 {
        match self {
            Pw::Beam => 24,
            Pw::Pulse => 6,
            Pw::Homing => 10,
            Pw::Scythe => 3,
            _ => 0,
        }
    }
}

/// Timed effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum T {
    Wide,
    Shrink,
    Slow,
    Fast,
    Pierce,
    Heavy,
    Magnet,
    Reverse,
    Fog,
    Hold,
    /// A cron bell's quickened tempo.
    Tempo,
}
pub const TIMERS: usize = 11;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ctl {
    /// Shield movement this frame, in picture pixels.
    pub dx: f32,
    /// Fire held.
    pub fire: bool,
    /// Fire pressed this frame: launches.
    pub press: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    /// Riding the shield at this offset.
    pub held: Option<f32>,
    pub held_t: u32,
    /// Portal cooldown.
    pub cd: u8,
    /// Where it was, for the trail.
    pub trail: [(f32, f32); 5],
}

impl Ball {
    fn new(x: f32, y: f32) -> Ball {
        Ball {
            x,
            y,
            dx: 0.0,
            dy: -1.0,
            held: None,
            held_t: 0,
            cd: 0,
            trail: [(x, y); 5],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub pw: Pw,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bit {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotK {
    Beam,
    Pulse,
    BigPulse,
    Homing,
    Scythe,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub k: ShotK,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: u32,
    /// Cells it may still cut through (pulse, scythe).
    pub pierce: u8,
    /// The scythe's home x, for its sweep.
    pub x0: f32,
}

/// What happened, for the sound, the particles and the score texts.
#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Sfx(Sfx),
    /// A brick broke: where, its kind and colour, the points.
    Break {
        x: f32,
        y: f32,
        k: K,
        col: u8,
        pts: u32,
    },
    /// Something was hit and did not break.
    Spark {
        x: f32,
        y: f32,
    },
    Explode {
        x: f32,
        y: f32,
        size: f32,
    },
    /// A power-up, daemon or weapon caught.
    Caught(Pw),
    /// A bit caught.
    Bit {
        x: f32,
        y: f32,
    },
    /// Every signal is gone: a piece of the scarf burns.
    Lost,
    /// A bell rang.
    Ring,
    /// A guardian changed phase (its words come with it).
    Phase(u8),
    /// The guardian falls.
    BossDown {
        x: f32,
        y: f32,
    },
    Combo(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Playing,
    /// The signal was lost; it comes back on the shield after this many
    /// frames.
    Dying(u32),
    /// The guardian is falling apart.
    Falling(u32),
    Cleared,
}

#[derive(Clone)]
pub struct World {
    pub stage: usize,
    pub zone: usize,
    pub diff: Difficulty,
    pub def: &'static WallDef,
    pub cells: [[Cell; COLS]; ROWS],
    /// Cells that held bricks when the wall began: seeds regrow there.
    pub orig: [[bool; COLS]; ROWS],
    pub row_off: [f32; ROWS],
    pub row_vel: [f32; ROWS],
    pub row_span: [(f32, f32); ROWS],
    /// Rows the wall has come down, and the pixels so far (animated).
    pub descent: i32,
    pub desc_px: f32,
    pub balls: Vec<Ball>,
    /// The signal's speed in pixels a frame, before effects.
    pub speed: f32,
    pub max_speed: f32,
    pub shield_x: f32,
    pub shield_vx: f32,
    pub stun: u32,
    pub timers: [u32; TIMERS],
    pub net: bool,
    pub weapon: Option<Pw>,
    pub ammo: u16,
    pub charge: u16,
    pub cooldown: u32,
    fire_was: bool,
    pub shots: Vec<Shot>,
    pub items: Vec<Item>,
    pub bits: Vec<Bit>,
    pub boss: Option<Boss>,
    pub bolts: Vec<Bolt>,
    pub minions: Vec<Minion>,
    pub rng: Rng,
    pub t: u32,
    pub score: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub broken: u32,
    pub lost: u32,
    pub ev: Vec<Ev>,
    pub since_progress: u32,
    pub state: State,
    pub required_left: usize,
    regrow_t: u32,
    descend_t: u32,
    /// Explosions waiting to go off: row, column, frames.
    fuses: Vec<(usize, usize, u8)>,
    /// The bell's next shift direction.
    shift_dir: i32,
    /// Seconds a seed waits to regrow.
    regrow_every: u32,
    /// Frames the anti-stall has been nudging.
    pub nudges: u32,
    /// Where the shield was moving last (for a straight launch).
    last_dir: f32,
}

/// The cell under a point: (row, column).
fn idx(v: f32) -> i32 {
    v.floor() as i32
}

impl World {
    pub fn new(stage: usize, diff: Difficulty, seed: u32) -> World {
        let def = walls::get(stage);
        let zone = walls::zone_of(stage);
        let mut cells = [[Cell::EMPTY; COLS]; ROWS];
        let mut orig = [[false; COLS]; ROWS];
        for (r, row) in def.map.iter().enumerate().take(ROWS) {
            for (c, &ch) in row.iter().enumerate().take(COLS) {
                cells[r][c] = cell_of(ch, diff);
                orig[r][c] = cells[r][c].k != K::Empty && cells[r][c].k != K::Portal;
            }
        }
        // A seed may also regrow what was empty right next to it.
        for r in 0..ROWS {
            for c in 0..COLS {
                if cells[r][c].k == K::Seed {
                    for (rr, cc) in neighbours(r, c) {
                        if cells[rr][cc].k == K::Empty {
                            orig[rr][cc] = true;
                        }
                    }
                }
            }
        }
        let zf = zone as f32;
        let base = diff.pick(2.0, 2.3, 2.6) + zf * 0.08;
        let max = diff.pick(3.7, 4.3, 4.9) + zf * 0.12;
        let mut w = World {
            stage,
            zone,
            diff,
            def,
            cells,
            orig,
            row_off: [0.0; ROWS],
            row_vel: [0.0; ROWS],
            row_span: [(0.0, 0.0); ROWS],
            descent: 0,
            desc_px: 0.0,
            balls: Vec::new(),
            speed: base,
            max_speed: max,
            shield_x: (FX0 + FX1) / 2.0,
            shield_vx: 0.0,
            stun: 0,
            timers: [0; TIMERS],
            net: false,
            weapon: None,
            ammo: 0,
            charge: 0,
            cooldown: 0,
            fire_was: false,
            shots: Vec::new(),
            items: Vec::new(),
            bits: Vec::new(),
            boss: None,
            bolts: Vec::new(),
            minions: Vec::new(),
            rng: Rng::new(seed ^ (stage as u32 + 1).wrapping_mul(0x9e37_79b9)),
            t: 0,
            score: 0,
            combo: 0,
            best_combo: 0,
            broken: 0,
            lost: 0,
            ev: Vec::new(),
            since_progress: 0,
            state: State::Playing,
            required_left: 0,
            regrow_t: 0,
            descend_t: 0,
            fuses: Vec::new(),
            shift_dir: 1,
            regrow_every: 0,
            nudges: 0,
            last_dir: 1.0,
        };
        let rg = if def.regrow > 0 { def.regrow } else { 7 };
        w.regrow_every = diff.pick(rg * 3 / 2, rg, rg * 3 / 4).max(2) * 60;
        for &(r, s) in &def.moves {
            if r < ROWS {
                w.row_vel[r] = s * diff.pick(0.8, 1.0, 1.2);
                w.row_span[r] = w.span_of(r);
            }
        }
        if let Some(k) = def.boss {
            w.boss = Some(Boss::new(k, diff));
        }
        w.spawn_held();
        w.count();
        w
    }

    /// How far a moving row can slide: it stays inside the field.
    fn span_of(&self, r: usize) -> (f32, f32) {
        let used: Vec<usize> = (0..COLS)
            .filter(|&c| self.cells[r][c].k != K::Empty)
            .collect();
        match (used.first(), used.last()) {
            (Some(&a), Some(&b)) => (-(a as f32) * CW, (COLS - 1 - b) as f32 * CW),
            _ => (0.0, 0.0),
        }
    }

    pub fn gy0(&self) -> f32 {
        GY0 + self.desc_px
    }

    pub fn timer(&self, t: T) -> u32 {
        self.timers[t as usize]
    }

    fn set_timer(&mut self, t: T, frames: u32) {
        self.timers[t as usize] = frames;
    }

    /// The shield's half width.
    pub fn half_w(&self) -> f32 {
        let base = self.diff.pick(17.0, 15.0, 14.0);
        if self.timer(T::Wide) > 0 {
            base + 9.0
        } else if self.timer(T::Shrink) > 0 {
            base - 6.0
        } else {
            base
        }
    }

    pub fn ball_r(&self) -> f32 {
        if self.timer(T::Heavy) > 0 {
            3.0
        } else {
            2.0
        }
    }

    /// The signal's speed this frame, with every effect.
    pub fn ball_speed(&self) -> f32 {
        let mut v = self.speed;
        if self.timer(T::Slow) > 0 {
            v *= 0.65;
        }
        if self.timer(T::Fast) > 0 {
            v *= 1.4;
        }
        if self.timer(T::Tempo) > 0 {
            v *= 1.25;
        }
        v.clamp(1.2, 6.5)
    }

    /// A cell's rectangle (x, y, w, h).
    pub fn cell_rect(&self, r: usize, c: usize) -> (f32, f32, f32, f32) {
        (
            FX0 + c as f32 * CW + self.row_off[r],
            self.gy0() + r as f32 * CH,
            CW,
            CH,
        )
    }

    fn ev(&mut self, e: Ev) {
        self.ev.push(e);
    }

    fn sfx(&mut self, s: Sfx) {
        if !self.ev.contains(&Ev::Sfx(s)) {
            self.ev.push(Ev::Sfx(s));
        }
    }

    /// A new signal riding the shield.
    fn spawn_held(&mut self) {
        let mut b = Ball::new(self.shield_x, SHIELD_Y - 3.0);
        b.held = Some(4.0 * self.last_dir);
        self.balls.push(b);
    }

    fn count(&mut self) {
        self.required_left = self
            .cells
            .iter()
            .flatten()
            .filter(|c| c.k.required())
            .count();
    }

    /// Everything that happens in one frame.
    pub fn step(&mut self, c: &Ctl) {
        self.t = self.t.wrapping_add(1);
        match self.state {
            State::Cleared => return,
            State::Falling(n) => {
                if n % 12 == 0 {
                    if let Some(b) = &self.boss {
                        let (x, y) = b.centre();
                        let (ox, oy) = (self.rng.s() * 30.0, self.rng.s() * 16.0);
                        self.ev(Ev::Explode {
                            x: x + ox,
                            y: y + oy,
                            size: 2.0,
                        });
                    }
                    self.sfx(Sfx::Explode);
                }
                self.state = if n == 0 {
                    self.boss = None;
                    self.sfx(Sfx::Clear);
                    State::Cleared
                } else {
                    State::Falling(n - 1)
                };
                self.move_shield(c);
                self.update_items();
                return;
            }
            _ => {}
        }
        for t in self.timers.iter_mut() {
            *t = t.saturating_sub(1);
        }
        for row in self.cells.iter_mut() {
            for cell in row.iter_mut() {
                cell.flash = cell.flash.saturating_sub(1);
                cell.grow = cell.grow.saturating_add(1);
            }
        }
        self.move_shield(c);
        if let State::Dying(n) = self.state {
            if n == 0 {
                self.state = State::Playing;
                self.spawn_held();
            } else {
                self.state = State::Dying(n - 1);
            }
        }
        // Launch what rides the shield.
        let mut launched = false;
        if c.press {
            launched = self.launch();
        }
        self.weapons(c, launched);
        self.move_rows();
        self.descend();
        self.regrow();
        self.fuses();
        let hw = self.half_w();
        for i in 0..self.balls.len() {
            self.step_ball(i, hw);
        }
        let before = self.balls.len();
        self.balls.retain(|b| b.y < LOST_Y);
        if self.balls.len() < before && self.balls.is_empty() && self.state == State::Playing {
            self.signal_lost();
        }
        self.update_shots();
        self.update_items();
        if self.boss.is_some() {
            super::boss::update(self);
        }
        self.anti_stall();
        self.count();
        let boss_alive = self.boss.as_ref().is_some_and(|b| !b.dead());
        let done = if self.def.boss.is_some() {
            !boss_alive
        } else {
            self.required_left == 0
        };
        if done && matches!(self.state, State::Playing | State::Dying(_)) {
            if let Some(b) = &self.boss {
                let (x, y) = b.centre();
                self.ev(Ev::BossDown { x, y });
                self.sfx(Sfx::ExplodeBig);
                self.state = State::Falling(150);
                self.bolts.clear();
                self.minions.clear();
            } else {
                self.state = State::Cleared;
                self.sfx(Sfx::Clear);
            }
        }
    }

    fn move_shield(&mut self, c: &Ctl) {
        let mut dx = c.dx;
        if self.timer(T::Reverse) > 0 {
            dx = -dx;
        }
        if self.stun > 0 {
            // Struck: the shield is slow for a moment.
            self.stun -= 1;
            dx *= 0.3;
        }
        let hw = self.half_w();
        let nx = (self.shield_x + dx).clamp(FX0 + hw, FX1 - hw);
        self.shield_vx = nx - self.shield_x;
        if self.shield_vx.abs() > 0.3 {
            self.last_dir = self.shield_vx.signum();
        }
        self.shield_x = nx;
        let (sx, hw2, vx) = (self.shield_x, hw, self.shield_vx);
        for b in self.balls.iter_mut() {
            if let Some(off) = b.held {
                // The signal rolls along the shield against its motion:
                // that is how it is aimed before it is let go.
                let off = (off - vx * 0.35).clamp(-hw2 + 1.0, hw2 - 1.0);
                b.held = Some(off);
                b.x = sx + off;
                b.y = SHIELD_Y - 3.0;
            }
        }
    }

    /// Where a signal waiting on the shield will go when let go.
    pub fn launch_dir(&self, b: &Ball) -> Option<(f32, f32)> {
        let off = b.held?;
        let mut u = (off / self.half_w()).clamp(-1.0, 1.0);
        if u.abs() < 0.15 {
            u = 0.3 * self.last_dir;
        }
        Some((u.sin(), -u.cos()))
    }

    /// Let go of every signal on the shield; true if there was one.
    fn launch(&mut self) -> bool {
        let mut any = false;
        for i in 0..self.balls.len() {
            if let Some((dx, dy)) = self.launch_dir(&self.balls[i]) {
                let b = &mut self.balls[i];
                b.held = None;
                b.dx = dx;
                b.dy = dy;
                b.held_t = 0;
                any = true;
            }
        }
        if any {
            self.sfx(Sfx::Launch);
        }
        any
    }

    fn move_rows(&mut self) {
        for r in 0..ROWS {
            let v = self.row_vel[r];
            if v == 0.0 {
                continue;
            }
            let (lo, hi) = self.row_span[r];
            let mut o = self.row_off[r] + v;
            if o < lo {
                o = lo;
                self.row_vel[r] = v.abs();
            } else if o > hi {
                o = hi;
                self.row_vel[r] = -v.abs();
            }
            self.row_off[r] = o;
        }
    }

    fn descend(&mut self) {
        let target = self.descent as f32 * CH;
        if self.desc_px < target {
            self.desc_px = (self.desc_px + 0.25).min(target);
        }
        if self.def.descend == 0 || self.state != State::Playing {
            return;
        }
        let every = self.diff.pick(
            self.def.descend * 3 / 2,
            self.def.descend,
            self.def.descend * 3 / 4,
        ) * 60;
        self.descend_t += 1;
        if self.descend_t < every.max(120) {
            return;
        }
        self.descend_t = 0;
        // Never lower than a safe line above the shield.
        let lowest = (0..ROWS)
            .rev()
            .find(|&r| self.cells[r].iter().any(|c| c.k != K::Empty))
            .unwrap_or(0);
        let bottom = GY0 + (self.descent + 1) as f32 * CH + (lowest + 1) as f32 * CH;
        if bottom <= 140.0 {
            self.descent += 1;
            self.sfx(Sfx::Descend);
        }
    }

    /// Seeds fill what is empty around them.
    fn regrow(&mut self) {
        let seeds: Vec<(usize, usize)> = (0..ROWS)
            .flat_map(|r| (0..COLS).map(move |c| (r, c)))
            .filter(|&(r, c)| self.cells[r][c].k == K::Seed)
            .collect();
        if seeds.is_empty() {
            return;
        }
        self.regrow_t += 1;
        if self.regrow_t < self.regrow_every {
            return;
        }
        self.regrow_t = 0;
        let mut grew = false;
        for (r, c) in seeds {
            let mut free: Vec<(usize, usize)> = Vec::new();
            for rr in r.saturating_sub(2)..(r + 3).min(ROWS) {
                for cc in c.saturating_sub(2)..(c + 3).min(COLS) {
                    if self.cells[rr][cc].k == K::Empty
                        && self.orig[rr][cc]
                        && !self.ball_near(rr, cc)
                    {
                        free.push((rr, cc));
                    }
                }
            }
            if free.is_empty() {
                continue;
            }
            let (rr, cc) = free[self.rng.below(free.len() as u32) as usize];
            let mut n = Cell::of(K::Noise, 1, 8);
            n.grow = 0;
            self.cells[rr][cc] = n;
            grew = true;
        }
        if grew {
            self.sfx(Sfx::Regrow);
        }
    }

    fn ball_near(&self, r: usize, c: usize) -> bool {
        let (x, y, w, h) = self.cell_rect(r, c);
        let m = 6.0;
        self.balls
            .iter()
            .any(|b| b.x > x - m && b.x < x + w + m && b.y > y - m && b.y < y + h + m)
    }

    fn fuses(&mut self) {
        let mut go = Vec::new();
        for f in self.fuses.iter_mut() {
            f.2 = f.2.saturating_sub(1);
            if f.2 == 0 {
                go.push((f.0, f.1));
            }
        }
        self.fuses.retain(|f| f.2 > 0);
        for (r, c) in go {
            let (x, y, _, _) = self.cell_rect(r, c);
            self.ev(Ev::Explode {
                x: x + 8.0,
                y: y + 4.0,
                size: 1.5,
            });
            self.sfx(Sfx::Explode);
            for (rr, cc) in neighbours(r, c) {
                let k = self.cells[rr][cc].k;
                if k.required() {
                    self.destroy(rr, cc);
                }
            }
        }
    }

    /// The solid cell the ball's box touches, nearest its centre first.
    fn cell_hit(&self, x: f32, y: f32, rad: f32) -> Option<(usize, usize)> {
        let g = self.gy0();
        let r0 = idx((y - rad - g) / CH).max(0);
        let r1 = idx((y + rad - 0.001 - g) / CH).min(ROWS as i32 - 1);
        let mut best: Option<(f32, usize, usize)> = None;
        for r in r0..=r1 {
            let r = r as usize;
            let off = self.row_off[r];
            let c0 = idx((x - rad - FX0 - off) / CW).max(0);
            let c1 = idx((x + rad - 0.001 - FX0 - off) / CW).min(COLS as i32 - 1);
            for c in c0..=c1 {
                let c = c as usize;
                let cell = &self.cells[r][c];
                if !cell.k.solid() {
                    continue;
                }
                let (cx, cy, _, _) = self.cell_rect(r, c);
                if cell.k == K::Half {
                    // Only the halves still there count.
                    let left = x - rad < cx + 8.0 && cell.halves & 1 != 0;
                    let right = x + rad > cx + 8.0 && cell.halves & 2 != 0;
                    if !left && !right {
                        continue;
                    }
                }
                let d = (cx + 8.0 - x).abs() / CW + (cy + 4.0 - y).abs() / CH;
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, r, c));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn step_ball(&mut self, i: usize, hw: f32) {
        if self.balls[i].held.is_some() {
            // ECHO does not wait forever.
            let wait = if self.timer(T::Hold) > 0 { 180 } else { 300 };
            self.balls[i].held_t += 1;
            if self.balls[i].held_t > wait {
                if let Some((dx, dy)) = self.launch_dir(&self.balls[i]) {
                    let b = &mut self.balls[i];
                    b.held = None;
                    b.dx = dx;
                    b.dy = dy;
                    self.sfx(Sfx::Launch);
                }
            }
            return;
        }
        let rad = self.ball_r();
        {
            let b = &mut self.balls[i];
            b.trail.rotate_right(1);
            b.trail[0] = (b.x, b.y);
            b.cd = b.cd.saturating_sub(1);
        }
        // A brick that moved into the signal pushes it out.
        if let Some((r, c)) = self.cell_hit(self.balls[i].x, self.balls[i].y, rad) {
            let (_, cy, _, _) = self.cell_rect(r, c);
            let b = &mut self.balls[i];
            if b.y < cy + 4.0 {
                b.y = cy - rad - 0.01;
                b.dy = -b.dy.abs();
            } else {
                b.y = cy + CH + rad + 0.01;
                b.dy = b.dy.abs();
            }
        }
        // The wind off the dunes.
        if self.def.wind > 0.0 {
            let w = self.wind();
            let b = &mut self.balls[i];
            b.dx += w * 0.012;
            normalise(b);
        }
        // The magnet draws a falling signal over the shield.
        if self.timer(T::Magnet) > 0 {
            let sx = self.shield_x;
            let b = &mut self.balls[i];
            if b.dy > 0.0 && b.y > 120.0 {
                b.dx += (sx - b.x).signum() * 0.01;
                normalise(b);
            }
        }
        let v = self.ball_speed();
        let n = v.ceil().max(1.0) as usize;
        let step = v / n as f32;
        for _ in 0..n {
            if !self.sub_step(i, step, rad, hw) {
                break;
            }
        }
    }

    /// One sub-step of at most a pixel; false once the ball is gone or
    /// held.
    fn sub_step(&mut self, i: usize, step: f32, rad: f32, hw: f32) -> bool {
        let pierce = self.timer(T::Pierce) > 0;
        let dmg = if self.timer(T::Heavy) > 0 { 2 } else { 1 };
        // Along x.
        let (bx, by, bdx) = (self.balls[i].x, self.balls[i].y, self.balls[i].dx);
        let nx = bx + bdx * step;
        let mut blocked = false;
        if let Some((r, c)) = self.cell_hit(nx, by, rad) {
            blocked = self.ball_hits_cell(i, r, c, true, pierce, dmg);
        } else if let Some(hit) = super::boss::ball_hit(self, nx, by, rad) {
            blocked = true;
            self.balls[i].dx = -self.balls[i].dx;
            super::boss::damage_from_ball(self, hit, dmg);
        }
        if !blocked {
            self.balls[i].x = nx;
        }
        // Along y.
        let (bx, by, bdy) = (self.balls[i].x, self.balls[i].y, self.balls[i].dy);
        let ny = by + bdy * step;
        let mut blocked = false;
        if let Some((r, c)) = self.cell_hit(bx, ny, rad) {
            blocked = self.ball_hits_cell(i, r, c, false, pierce, dmg);
        } else if let Some(hit) = super::boss::ball_hit(self, bx, ny, rad) {
            blocked = true;
            self.balls[i].dy = -self.balls[i].dy;
            super::boss::damage_from_ball(self, hit, dmg);
        }
        if !blocked {
            // The shield: crossing its top while falling, over the beam.
            let sx = self.shield_x;
            if bdy > 0.0
                && by + rad <= SHIELD_Y
                && ny + rad > SHIELD_Y
                && (bx - sx).abs() <= hw + rad
            {
                self.shield_bounce(i, hw, rad);
                return self.balls[i].held.is_none();
            }
            self.balls[i].y = ny;
        }
        // The field's edges.
        let b = &mut self.balls[i];
        let mut edge = false;
        if b.x - rad < FX0 {
            b.x = FX0 + rad;
            b.dx = b.dx.abs();
            edge = true;
        } else if b.x + rad > FX1 {
            b.x = FX1 - rad;
            b.dx = -b.dx.abs();
            edge = true;
        }
        if b.y - rad < FY0 {
            b.y = FY0 + rad;
            b.dy = b.dy.abs();
            edge = true;
        }
        if edge {
            min_angle(b);
            self.sfx(Sfx::Edge);
        }
        // The safety net, once.
        if self.net && self.balls[i].dy > 0.0 && self.balls[i].y + rad >= NET_Y {
            let b = &mut self.balls[i];
            b.y = NET_Y - rad;
            b.dy = -b.dy.abs();
            min_angle(b);
            self.net = false;
            self.sfx(Sfx::Net);
        }
        self.pass_through(i);
        self.balls[i].y < LOST_Y
    }

    /// Portals and glass: things the signal passes through.
    fn pass_through(&mut self, i: usize) {
        let (x, y) = (self.balls[i].x, self.balls[i].y);
        let g = self.gy0();
        let r = idx((y - g) / CH);
        if !(0..ROWS as i32).contains(&r) {
            return;
        }
        let r = r as usize;
        let c = idx((x - FX0 - self.row_off[r]) / CW);
        if !(0..COLS as i32).contains(&c) {
            return;
        }
        let c = c as usize;
        match self.cells[r][c].k {
            K::Portal if self.balls[i].cd == 0 => {
                let id = self.cells[r][c].col;
                let other = (0..ROWS)
                    .flat_map(|rr| (0..COLS).map(move |cc| (rr, cc)))
                    .find(|&(rr, cc)| {
                        (rr, cc) != (r, c)
                            && self.cells[rr][cc].k == K::Portal
                            && self.cells[rr][cc].col == id
                    });
                if let Some((rr, cc)) = other {
                    let (ox, oy, _, _) = self.cell_rect(rr, cc);
                    let turn = self.rng.range(-0.4, 0.4);
                    let b = &mut self.balls[i];
                    b.x = ox + 8.0;
                    b.y = oy + 4.0;
                    b.cd = 30;
                    // The pipe throws the signal out at a slight angle.
                    let (sn, co) = turn.sin_cos();
                    let (dx, dy) = (b.dx * co - b.dy * sn, b.dx * sn + b.dy * co);
                    b.dx = dx;
                    b.dy = dy;
                    min_angle(b);
                    b.trail = [(b.x, b.y); 5];
                    self.since_progress = self.since_progress.saturating_sub(60);
                    self.sfx(Sfx::Portal);
                }
            }
            K::Glass => {
                // The pane bends the signal further the way it flies.
                let b = &mut self.balls[i];
                let a = if b.dx >= 0.0 { 0.35 } else { -0.35 };
                let (s, co) = (a as f32).sin_cos();
                let (dx, dy) = (b.dx * co - b.dy * s, b.dx * s + b.dy * co);
                b.dx = dx;
                b.dy = dy;
                min_angle(b);
                self.destroy(r, c);
                self.sfx(Sfx::Glass);
            }
            _ => {}
        }
    }

    /// The signal meets a cell; true if it bounced.
    fn ball_hits_cell(
        &mut self,
        i: usize,
        r: usize,
        c: usize,
        x_axis: bool,
        pierce: bool,
        dmg: u8,
    ) -> bool {
        let k = self.cells[r][c].k;
        self.cells[r][c].flash = 6;
        if pierce && !k.unbreakable() && k != K::Mirror {
            self.destroy(r, c);
            return false;
        }
        let b = &mut self.balls[i];
        match k {
            K::Mirror => {
                b.dx = -b.dx;
                b.dy = -b.dy;
            }
            K::DeflA | K::DeflB => {
                if x_axis {
                    b.dx = -b.dx;
                } else {
                    b.dy = -b.dy;
                }
                let a: f32 = if k == K::DeflA { 0.45 } else { -0.45 };
                let (s, co) = a.sin_cos();
                let (dx, dy) = (b.dx * co - b.dy * s, b.dx * s + b.dy * co);
                b.dx = dx;
                b.dy = dy;
            }
            _ => {
                if x_axis {
                    b.dx = -b.dx;
                } else {
                    b.dy = -b.dy;
                }
            }
        }
        min_angle(b);
        if k == K::Mirror {
            self.sfx(Sfx::Mirror);
        }
        if k.unbreakable() {
            self.sfx(Sfx::Wall);
            if k == K::Lock {
                let (x, y, _, _) = self.cell_rect(r, c);
                self.ev(Ev::Spark {
                    x: x + 8.0,
                    y: y + 4.0,
                });
            }
        } else {
            self.damage(r, c, dmg, false);
        }
        true
    }

    /// Hurt a cell; `weapon` also hurts locks.
    pub fn damage(&mut self, r: usize, c: usize, dmg: u8, weapon: bool) {
        let k = self.cells[r][c].k;
        if k == K::Empty || matches!(k, K::Wall | K::DeflA | K::DeflB | K::Portal) {
            return;
        }
        if k == K::Lock && !weapon {
            return;
        }
        self.since_progress = 0;
        self.cells[r][c].flash = 6;
        match k {
            K::Fork => {
                let mut h = Cell::of(K::Half, 1, 0);
                h.halves = 3;
                h.flash = 6;
                self.cells[r][c] = h;
                self.score += 20;
                self.sfx(Sfx::Split);
                return;
            }
            K::Half => {
                // One half at a time, the left one first.
                let h = self.cells[r][c].halves;
                let left = h & 1 != 0;
                self.cells[r][c].halves &= if left { !1 } else { !2 };
                if self.cells[r][c].halves == 0 {
                    self.destroy(r, c);
                } else {
                    self.score += 15;
                    self.sfx(Sfx::Break);
                }
                return;
            }
            _ => {}
        }
        let cell = &mut self.cells[r][c];
        if cell.hp > dmg {
            cell.hp -= dmg;
            self.sfx(Sfx::Hit);
            let (x, y, _, _) = self.cell_rect(r, c);
            self.ev(Ev::Spark {
                x: x + 8.0,
                y: y + 4.0,
            });
        } else {
            self.destroy(r, c);
        }
        // A bell rings after the hit: it may shift the rows.
        if k == K::Bell {
            self.ring();
        }
    }

    /// A brick breaks: points, drops, explosions.
    pub fn destroy(&mut self, r: usize, c: usize) {
        let cell = self.cells[r][c];
        if cell.k == K::Empty || cell.k.unbreakable() && cell.k != K::Lock {
            return;
        }
        self.cells[r][c] = Cell::EMPTY;
        self.since_progress = 0;
        self.broken += 1;
        self.combo += 1;
        self.best_combo = self.best_combo.max(self.combo);
        let mult = 1 + (self.combo / 5).min(4);
        let pts = cell.k.points() * mult;
        self.score += pts;
        if self.combo > 0 && self.combo % 10 == 0 {
            self.ev(Ev::Combo(self.combo));
        }
        let (x, y, _, _) = self.cell_rect(r, c);
        let (cx, cy) = (x + 8.0, y + 4.0);
        self.ev(Ev::Break {
            x: cx,
            y: cy,
            k: cell.k,
            col: cell.col,
            pts,
        });
        self.sfx(if cell.k == K::Glass {
            Sfx::Glass
        } else {
            Sfx::Break
        });
        // The signal speeds up a little with every brick.
        self.speed = (self.speed + 0.01).min(self.max_speed);
        match cell.k {
            K::Bomb => self.fuses.push((r, c, 6)),
            K::Bits => {
                for k in 0..4 {
                    let a = -1.2 + k as f32 * 0.8;
                    self.bits.push(Bit {
                        x: cx,
                        y: cy,
                        vx: a * 0.6,
                        vy: -1.2,
                    });
                }
            }
            K::Seed => {
                self.ev(Ev::Explode {
                    x: cx,
                    y: cy,
                    size: 1.0,
                });
            }
            _ => {}
        }
        match cell.drop {
            1 => {
                let pw = self.roll(false, true);
                self.drop_item(pw, cx, cy);
            }
            2 => {
                let pw = self.roll(true, false);
                self.drop_item(pw, cx, cy);
            }
            _ => {
                let p = self.diff.pick(0.13, 0.105, 0.09);
                if self.items.len() < 3 && self.rng.chance(p) {
                    let pw = self.roll(false, false);
                    self.drop_item(pw, cx, cy);
                }
            }
        }
    }

    fn drop_item(&mut self, pw: Pw, x: f32, y: f32) {
        self.items.push(Item { pw, x, y });
    }

    /// Which weapons this stage may drop.
    fn weapons_open(&self) -> Vec<Pw> {
        let s = self.stage;
        let mut v = Vec::new();
        if s >= 2 {
            v.push(Pw::Beam);
        }
        if s >= 9 {
            v.push(Pw::Pulse);
        }
        if s >= 17 {
            v.push(Pw::Homing);
        }
        // The Reaper lends its edge in its field.
        if s >= REAPERS_FIELD {
            v.push(Pw::Scythe);
        }
        v
    }

    /// A random drop: power-ups mostly, daemons now and then, a weapon
    /// rarely (or always, for a weapon carrier).
    fn roll(&mut self, weapon: bool, good: bool) -> Pw {
        let weapons = self.weapons_open();
        if weapon && self.stage == REAPERS_FIELD {
            return Pw::Scythe;
        }
        if weapon && !weapons.is_empty() {
            // The newest weapon a little more often.
            let i = if self.rng.chance(0.4) {
                weapons.len() - 1
            } else {
                self.rng.below(weapons.len() as u32) as usize
            };
            return weapons[i];
        }
        let bad = self.diff.pick(0.5, 1.0, 1.5);
        let fog = if self.stage >= 8 { 4.0 } else { 0.0 };
        let mut table: Vec<(Pw, f32)> = vec![
            (Pw::Fork, 10.0),
            (Pw::Hold, 7.0),
            (Pw::Wide, 10.0),
            (Pw::Slow, 8.0),
            (Pw::Pierce, 5.0),
            (Pw::Heavy, 6.0),
            (Pw::Magnet, 6.0),
            (Pw::Net, 7.0),
            (Pw::Scarf, 2.5),
        ];
        if !good {
            table.extend([
                (Pw::Shrink, 5.0 * bad),
                (Pw::Reverse, 3.0 * bad),
                (Pw::Fast, 5.0 * bad),
                (Pw::Fog, fog * bad),
            ]);
            for w in weapons {
                table.push((w, 3.0));
            }
        }
        let total: f32 = table.iter().map(|t| t.1).sum();
        let mut x = self.rng.f() * total;
        for (pw, wgt) in &table {
            if x < *wgt {
                return *pw;
            }
            x -= wgt;
        }
        Pw::Wide
    }

    /// A cron bell rings.
    fn ring(&mut self) {
        self.sfx(Sfx::Bell);
        self.ev(Ev::Ring);
        match self.def.bell {
            Bell::Tempo => {
                self.set_timer(T::Slow, 0);
                self.set_timer(T::Tempo, 360);
            }
            Bell::Slow => {
                self.set_timer(T::Tempo, 0);
                self.set_timer(T::Fast, 0);
                self.set_timer(T::Slow, 300);
            }
            Bell::Shift => self.shift_rows(),
            Bell::None => {}
        }
    }

    /// Every row that does not move shifts one cell, each the other way.
    pub fn shift_rows(&mut self) {
        let d = self.shift_dir;
        self.shift_dir = -d;
        for r in 0..ROWS {
            if self.row_vel[r] != 0.0 {
                continue;
            }
            let row_dir = if r % 2 == 0 { d } else { -d };
            if row_dir > 0 {
                self.cells[r].rotate_right(1);
                self.orig[r].rotate_right(1);
            } else {
                self.cells[r].rotate_left(1);
                self.orig[r].rotate_left(1);
            }
        }
    }

    fn signal_lost(&mut self) {
        self.lost += 1;
        self.combo = 0;
        self.ev(Ev::Lost);
        self.sfx(Sfx::Lost);
        self.timers = [0; TIMERS];
        self.net = false;
        self.weapon = None;
        self.ammo = 0;
        self.charge = 0;
        self.items.clear();
        self.shots.clear();
        self.speed = (self.speed - 0.4).max(self.diff.pick(2.0, 2.3, 2.6));
        self.state = State::Dying(70);
    }

    fn shield_bounce(&mut self, i: usize, hw: f32, rad: f32) {
        let sx = self.shield_x;
        let hold = self.timer(T::Hold) > 0;
        self.combo = 0;
        let b = &mut self.balls[i];
        b.y = SHIELD_Y - rad;
        let u = ((b.x - sx) / (hw + rad)).clamp(-1.0, 1.0);
        // Up to 60 degrees from straight up at the very ends.
        let a = u * 1.047;
        b.dx = a.sin();
        b.dy = -a.cos();
        if hold {
            b.held = Some(b.x - sx);
            b.held_t = 0;
        }
        self.sfx(Sfx::Shield);
    }

    fn wind(&self) -> f32 {
        let t = self.t as f32;
        self.def.wind * ((t * 0.006).sin() + 0.4 * (t * 0.017).sin())
    }

    /// The wind's strength and direction now (for drawing the sand).
    pub fn wind_now(&self) -> f32 {
        if self.def.wind > 0.0 {
            self.wind()
        } else {
            0.0
        }
    }

    /// When nothing breaks for a long time, the signal is nudged; after a
    /// longer time it is steered at a brick that is left.
    fn anti_stall(&mut self) {
        if self.state != State::Playing || self.balls.iter().all(|b| b.held.is_some()) {
            self.since_progress = 0;
            return;
        }
        self.since_progress += 1;
        let s = self.since_progress;
        if s < STALL || s % 90 != 0 {
            return;
        }
        self.nudges += 1;
        for k in 0..self.balls.len() {
            if self.balls[k].held.is_some() {
                continue;
            }
            let (x, y) = (self.balls[k].x, self.balls[k].y);
            let target = if s >= STALL * 2 {
                // Only what can be reached at a fair angle.
                let steep = |&(tx, ty): &(f32, f32)| {
                    let (dx, dy) = (tx - x, ty - y);
                    dy.abs() >= (MIN_DY + 0.05) * (dx * dx + dy * dy).sqrt()
                };
                let mut seen: Vec<(f32, f32)> = self
                    .visible_targets(x, y)
                    .into_iter()
                    .filter(steep)
                    .collect();
                if seen.is_empty() {
                    seen = self.relay_targets(x, y).into_iter().filter(steep).collect();
                }
                if seen.is_empty() {
                    None
                } else {
                    Some(seen[self.rng.below(seen.len() as u32) as usize])
                }
            } else {
                None
            };
            if let Some((tx, ty)) = target {
                let (dx, dy) = (tx - x, ty - y);
                let l = (dx * dx + dy * dy).sqrt().max(0.01);
                let b = &mut self.balls[k];
                b.dx = dx / l;
                b.dy = dy / l;
            } else {
                let a = self.rng.range(0.17, 0.35) * if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let b = &mut self.balls[k];
                let (sn, co) = a.sin_cos();
                let (dx, dy) = (b.dx * co - b.dy * sn, b.dx * sn + b.dy * co);
                b.dx = dx;
                b.dy = dy;
            }
            min_angle(&mut self.balls[k]);
        }
    }

    /// Whether a straight line from (x0, y0) reaches cell (r, c) without
    /// touching another solid cell on the way.
    pub fn line_clear(&self, x0: f32, y0: f32, r: usize, c: usize) -> bool {
        let (cx, cy, _, _) = self.cell_rect(r, c);
        let (x1, y1) = (cx + 8.0, cy + 4.0);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let n = ((dx.abs().max(dy.abs())) / 2.0).ceil().max(1.0) as usize;
        let g = self.gy0();
        for k in 0..n {
            let f = k as f32 / n as f32;
            let (x, y) = (x0 + dx * f, y0 + dy * f);
            for (ox, oy) in [(-2.0, 0.0), (2.0, 0.0)] {
                let rr = idx((y + oy - g) / CH);
                if !(0..ROWS as i32).contains(&rr) {
                    continue;
                }
                let rr = rr as usize;
                let cc = idx((x + ox - FX0 - self.row_off[rr]) / CW);
                if !(0..COLS as i32).contains(&cc) {
                    continue;
                }
                let cc = cc as usize;
                if (rr, cc) != (r, c) && self.cells[rr][cc].k.solid() {
                    return false;
                }
            }
        }
        true
    }

    /// Bricks that must go and can be seen in a straight line from a
    /// point: their centres.
    pub fn visible_targets(&self, x: f32, y: f32) -> Vec<(f32, f32)> {
        let mut v = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.cells[r][c].k.required() && self.line_clear(x, y, r, c) {
                    let (cx, cy, _, _) = self.cell_rect(r, c);
                    v.push((cx + 8.0, cy + 4.0));
                }
            }
        }
        if v.is_empty() {
            // Nothing in sight: a portal might lead to it.
            for r in 0..ROWS {
                for c in 0..COLS {
                    if self.cells[r][c].k == K::Portal && self.line_clear(x, y, r, c) {
                        let (cx, cy, _, _) = self.cell_rect(r, c);
                        v.push((cx + 8.0, cy + 4.0));
                    }
                }
            }
        }
        v
    }

    /// Open cells in sight of a point from which a brick that must go is
    /// in sight: where to send the signal into a closed room.
    pub fn relay_targets(&self, x: f32, y: f32) -> Vec<(f32, f32)> {
        let mut v = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.cells[r][c].k != K::Empty || !self.line_clear(x, y, r, c) {
                    continue;
                }
                let (cx, cy, _, _) = self.cell_rect(r, c);
                let (px, py) = (cx + 8.0, cy + 4.0);
                if (py - y).abs() < 1.0 && (px - x).abs() < 1.0 {
                    continue;
                }
                let sees = (0..ROWS).any(|rr| {
                    (0..COLS).any(|cc| {
                        self.cells[rr][cc].k.required() && self.line_clear(px, py, rr, cc)
                    })
                });
                if sees {
                    v.push((px, py));
                }
            }
        }
        v
    }

    /// The nearest brick that must go (or the guardian's weak spot).
    pub fn nearest_target(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        if let Some(b) = &self.boss {
            if let Some((wx, wy)) = b.weak_point() {
                return Some((wx, wy));
            }
        }
        let mut best: Option<(f32, f32, f32)> = None;
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.cells[r][c].k.required() {
                    let (cx, cy, _, _) = self.cell_rect(r, c);
                    let (tx, ty) = (cx + 8.0, cy + 4.0);
                    let d = (tx - x).powi(2) + (ty - y).powi(2);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, tx, ty));
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn weapons(&mut self, c: &Ctl, launched: bool) {
        self.cooldown = self.cooldown.saturating_sub(1);
        let Some(w) = self.weapon else {
            self.fire_was = c.fire;
            return;
        };
        let sx = self.shield_x;
        let hw = self.half_w();
        let y = SHIELD_Y - 2.0;
        let shot = |k, x: f32, vx: f32, vy: f32, pierce: u8| Shot {
            k,
            x,
            y,
            vx,
            vy,
            life: 0,
            pierce,
            x0: x,
        };
        match w {
            Pw::Beam => {
                if c.fire && !launched && self.cooldown == 0 && self.ammo > 0 {
                    self.shots
                        .push(shot(ShotK::Beam, sx - hw + 3.0, 0.0, -6.0, 0));
                    self.shots
                        .push(shot(ShotK::Beam, sx + hw - 3.0, 0.0, -6.0, 0));
                    self.ammo -= 1;
                    self.cooldown = 10;
                    self.sfx(Sfx::Beam);
                }
            }
            Pw::Pulse => {
                if c.fire && !launched && self.ammo > 0 {
                    self.charge = (self.charge + 1).min(60);
                    if self.charge % 15 == 1 {
                        self.sfx(Sfx::Charge);
                    }
                } else if self.fire_was && !c.fire && self.charge > 0 {
                    let big = self.charge >= 40;
                    self.shots.push(shot(
                        if big { ShotK::BigPulse } else { ShotK::Pulse },
                        sx,
                        0.0,
                        -5.0,
                        if big { 8 } else { 0 },
                    ));
                    self.ammo -= 1;
                    self.charge = 0;
                    self.sfx(Sfx::Pulse);
                }
            }
            Pw::Homing => {
                if c.fire && !launched && self.cooldown == 0 && self.ammo > 0 {
                    for k in [-1.0, 0.0, 1.0] {
                        self.shots
                            .push(shot(ShotK::Homing, sx + k * 6.0, k * 1.5, -3.5, 0));
                    }
                    self.ammo -= 1;
                    self.cooldown = 30;
                    self.sfx(Sfx::Homing);
                }
            }
            Pw::Scythe if c.fire && !launched && self.cooldown == 0 && self.ammo > 0 => {
                self.shots.push(shot(ShotK::Scythe, sx, 0.0, -2.6, 10));
                self.ammo -= 1;
                self.cooldown = 50;
                self.sfx(Sfx::Scythe);
            }
            _ => {}
        }
        self.fire_was = c.fire;
        if self.ammo == 0 && self.charge == 0 && self.cooldown == 0 {
            self.weapon = None;
        }
    }

    fn update_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        for s in shots.iter_mut() {
            s.life += 1;
            match s.k {
                ShotK::Homing => {
                    if s.life > 8 {
                        if let Some((tx, ty)) = self.nearest_target(s.x, s.y) {
                            let (dx, dy) = (tx - s.x, ty - s.y);
                            let l = (dx * dx + dy * dy).sqrt().max(0.01);
                            s.vx += dx / l * 0.5;
                            s.vy += dy / l * 0.5;
                            let v = (s.vx * s.vx + s.vy * s.vy).sqrt().max(0.01);
                            s.vx = s.vx / v * 4.0;
                            s.vy = s.vy / v * 4.0;
                        }
                    }
                }
                ShotK::Scythe => {
                    s.vx = (s.life as f32 * 0.09).cos() * 2.2;
                }
                _ => {}
            }
            // Two half steps so nothing is skipped.
            for _ in 0..2 {
                if s.life == u32::MAX {
                    break;
                }
                s.x += s.vx * 0.5;
                s.y += s.vy * 0.5;
                let rad = match s.k {
                    ShotK::BigPulse => 5.0,
                    ShotK::Scythe => 7.0,
                    _ => 1.0,
                };
                if let Some((r, c)) = self.cell_hit(s.x, s.y, rad) {
                    let k = self.cells[r][c].k;
                    let dmg = match s.k {
                        ShotK::BigPulse => 3,
                        ShotK::Scythe => 4,
                        _ => 1,
                    };
                    if k.unbreakable() && k != K::Lock {
                        s.life = u32::MAX;
                        self.sfx(Sfx::Wall);
                    } else {
                        self.damage(r, c, dmg, true);
                        if s.pierce > 0 {
                            s.pierce -= 1;
                            if self.cells[r][c].k != K::Empty {
                                // Cut through what is left of it.
                                self.destroy(r, c);
                            }
                        } else {
                            s.life = u32::MAX;
                        }
                    }
                }
                if s.life != u32::MAX && super::boss::shot_hit(self, s) {
                    s.life = u32::MAX;
                }
            }
            if s.y < FY0 || s.x < FX0 || s.x > FX1 || s.life > 400 {
                s.life = u32::MAX;
            }
        }
        shots.retain(|s| s.life != u32::MAX);
        // Shots fired while these were updated stay too.
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    fn update_items(&mut self) {
        let sx = self.shield_x;
        let hw = self.half_w();
        let magnet = self.timer(T::Magnet) > 0;
        let wind = self.wind_now();
        let mut caught = Vec::new();
        let catch_now = self.state != State::Cleared;
        self.items.retain_mut(|it| {
            it.y += 0.9;
            it.x += wind * 0.3;
            if magnet && it.y > 60.0 {
                it.x += (sx - it.x).clamp(-1.2, 1.2);
            }
            it.x = it.x.clamp(FX0 + 6.0, FX1 - 6.0);
            if catch_now
                && it.y + 6.0 >= SHIELD_Y
                && it.y - 6.0 <= SHIELD_Y + 4.0
                && (it.x - sx).abs() <= hw + 6.0
            {
                caught.push(it.pw);
                return false;
            }
            it.y < LOST_Y
        });
        for pw in caught {
            self.apply(pw);
        }
        let mut got = Vec::new();
        self.bits.retain_mut(|b| {
            b.vy += 0.06;
            b.x += b.vx;
            b.y += b.vy;
            b.vx *= 0.98;
            if magnet && b.y > 60.0 {
                b.x += (sx - b.x).clamp(-1.5, 1.5);
            }
            if b.x < FX0 + 2.0 || b.x > FX1 - 2.0 {
                b.vx = -b.vx;
                b.x = b.x.clamp(FX0 + 2.0, FX1 - 2.0);
            }
            if b.vy > 0.0
                && b.y >= SHIELD_Y - 1.0
                && b.y <= SHIELD_Y + 4.0
                && (b.x - sx).abs() <= hw + 2.0
            {
                got.push((b.x, b.y));
                return false;
            }
            b.y < LOST_Y
        });
        for (x, y) in got {
            self.score += 50;
            self.ev(Ev::Bit { x, y });
            self.sfx(Sfx::Bit);
        }
    }

    /// A caught power-up, daemon or weapon takes effect.
    pub fn apply(&mut self, pw: Pw) {
        self.ev(Ev::Caught(pw));
        self.score += 100;
        self.sfx(if pw.daemon() {
            Sfx::Daemon
        } else if pw.weapon() {
            Sfx::Arm
        } else {
            Sfx::Power
        });
        let s = 60;
        match pw {
            Pw::Fork => {
                // Every flying signal becomes three.
                if self.balls.iter().all(|b| b.held.is_some()) {
                    self.launch();
                }
                let mut new = Vec::new();
                for b in &self.balls {
                    if b.held.is_some() {
                        continue;
                    }
                    for a in [-0.45f32, 0.45] {
                        let (sn, co) = a.sin_cos();
                        let mut n = b.clone();
                        n.dx = b.dx * co - b.dy * sn;
                        n.dy = b.dx * sn + b.dy * co;
                        min_angle(&mut n);
                        new.push(n);
                    }
                }
                for n in new {
                    if self.balls.len() < MAX_BALLS {
                        self.balls.push(n);
                    }
                }
            }
            Pw::Hold => self.set_timer(T::Hold, 20 * s),
            Pw::Wide => {
                self.set_timer(T::Shrink, 0);
                self.set_timer(T::Wide, 20 * s);
            }
            Pw::Slow => {
                self.set_timer(T::Fast, 0);
                self.set_timer(T::Slow, 12 * s);
            }
            Pw::Pierce => self.set_timer(T::Pierce, 9 * s),
            Pw::Heavy => self.set_timer(T::Heavy, 15 * s),
            Pw::Magnet => self.set_timer(T::Magnet, 20 * s),
            Pw::Net => self.net = true,
            Pw::Scarf => {}
            Pw::Shrink => {
                self.set_timer(T::Wide, 0);
                self.set_timer(T::Shrink, 12 * s);
            }
            Pw::Reverse => self.set_timer(T::Reverse, 7 * s),
            Pw::Fast => {
                self.set_timer(T::Slow, 0);
                self.set_timer(T::Fast, 9 * s);
            }
            Pw::Fog => self.set_timer(T::Fog, 12 * s),
            Pw::Beam | Pw::Pulse | Pw::Homing | Pw::Scythe => {
                self.weapon = Some(pw);
                self.ammo = pw.ammo();
                self.charge = 0;
                self.cooldown = 0;
            }
        }
        // Keep the shield inside the field after it changed size.
        let hw = self.half_w();
        self.shield_x = self.shield_x.clamp(FX0 + hw, FX1 - hw);
    }

    /// Cells hit by a guardian's attack or pushed out of the way.
    pub fn set_cell(&mut self, r: usize, c: usize, cell: Cell) {
        if r < ROWS && c < COLS && !self.ball_near(r, c) {
            self.cells[r][c] = cell;
        }
    }

    /// The darkness: only the signal, the shield's visor light and lamps
    /// show (or a daemon's fog).
    pub fn dark(&self) -> bool {
        self.def.dark || self.timer(T::Fog) > 0
    }

    /// The shield is struck by a guardian.
    pub fn strike(&mut self) {
        if self.stun > 0 {
            return;
        }
        self.stun = self.diff.pick(24, 32, 40);
        self.sfx(Sfx::Stun);
        let (x, y) = (self.shield_x, SHIELD_Y);
        self.ev(Ev::Explode { x, y, size: 0.6 });
    }

    /// The wall as text, for finding out why a test run got stuck.
    pub fn picture(&self) -> String {
        let mut out = String::new();
        for r in 0..ROWS {
            let mut line = String::new();
            for c in 0..COLS {
                let cell = &self.cells[r][c];
                line.push(match cell.k {
                    K::Empty => '.',
                    K::Noise => {
                        if cell.col == 8 {
                            'n'
                        } else {
                            'a'
                        }
                    }
                    K::Hard => (b'0' + cell.hp) as char,
                    K::Wall => '#',
                    K::Seed => 's',
                    K::Fork => 'f',
                    K::Half => 'h',
                    K::Bomb => 'x',
                    K::Mirror => 'm',
                    K::DeflA => '/',
                    K::DeflB => '\\',
                    K::Bits => 'b',
                    K::Lock => 'L',
                    K::Portal => 'P',
                    K::Bell => 'B',
                    K::Glass => 'g',
                    K::Lamp => 'l',
                });
            }
            out += &format!("{line}  off {:.0}\n", self.row_off[r]);
        }
        for b in &self.balls {
            out += &format!(
                "ball {:.1},{:.1} dir {:.2},{:.2} held {:?}\n",
                b.x, b.y, b.dx, b.dy, b.held
            );
        }
        out += &format!(
            "speed {:.2} descent {} weapon {:?} ammo {} stall {} nudges {}\n",
            self.ball_speed(),
            self.descent,
            self.weapon,
            self.ammo,
            self.since_progress,
            self.nudges
        );
        out
    }

    #[cfg(test)]
    pub fn cleared(&self) -> bool {
        self.state == State::Cleared
    }

    pub fn take_events(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.ev)
    }

    #[cfg(test)]
    /// The bricks and guardians, for the anti-cheat of the tests: a quick
    /// fingerprint of the state.
    pub fn fingerprint(&self) -> u64 {
        let mut h: u64 = 1469598103934665603;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(1099511628211);
        };
        for row in &self.cells {
            for c in row {
                mix(c.k as u64 * 7 + c.hp as u64);
            }
        }
        for b in &self.balls {
            mix(b.x.to_bits() as u64);
            mix(b.y.to_bits() as u64);
        }
        mix(self.score as u64);
        mix(self.shield_x.to_bits() as u64);
        h
    }
}

/// The eight cells around one.
pub fn neighbours(r: usize, c: usize) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for dr in -1i32..=1 {
        for dc in -1i32..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let (rr, cc) = (r as i32 + dr, c as i32 + dc);
            if (0..ROWS as i32).contains(&rr) && (0..COLS as i32).contains(&cc) {
                v.push((rr as usize, cc as usize));
            }
        }
    }
    v
}

fn normalise(b: &mut Ball) {
    let l = (b.dx * b.dx + b.dy * b.dy).sqrt().max(1e-6);
    b.dx /= l;
    b.dy /= l;
    min_angle(b);
}

/// Never too flat: the vertical share stays at least `MIN_DY`.
pub fn min_angle(b: &mut Ball) {
    let l = (b.dx * b.dx + b.dy * b.dy).sqrt().max(1e-6);
    b.dx /= l;
    b.dy /= l;
    if b.dy.abs() < MIN_DY {
        let sy = if b.dy < 0.0 {
            -1.0
        } else if b.dy > 0.0 {
            1.0
        } else {
            -1.0
        };
        let sx = if b.dx < 0.0 { -1.0 } else { 1.0 };
        b.dy = sy * MIN_DY;
        b.dx = sx * (1.0 - MIN_DY * MIN_DY).sqrt();
    }
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
