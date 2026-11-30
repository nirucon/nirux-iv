//! The guardians at the end of each zone, as paddle-and-ball fights: each
//! has a body the signal bounces off, a weak point that hurts it, phases
//! that change how it fights, and things it throws at the shield (a
//! struck shield is stunned for a moment).
//!
//! - The Breacher (the Outer Rim) rams the Firewall: a weak core under
//!   its hull, bolts of noise, and rows of noise it lays under itself.
//! - The Sandglass (the Glass Dunes) turns over and over: only the lit
//!   bulb can be hurt; it throws glass shards and sets panes of glass.
//! - The Bell Daemon (the Undercroft) swings from the roof: its clapper
//!   is the weak point, every hit tolls and shifts the rows, and it sends
//!   small daemons that turn the controls round.
//! - The Forkbomb (Deep Storage) splits when hurt: one, then two, then
//!   four, all bouncing round the field.
//! - The Static (the Edge) is a wall of noise with one eye that opens and
//!   shuts. It regrows a shield of noise, then fires beams down at the
//!   shield, then comes down itself.
use super::sim::{Cell, Ev, Shot, ShotK, World, CH, FX0, FX1, FY0, K, LOST_Y, SHIELD_Y};
use super::walls::{BossK, COLS, ROWS};
use crate::config::Difficulty;
use crate::sfx::Sfx;

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub gen: u8,
    pub hp: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub k: BossK,
    pub hp: i32,
    pub max: i32,
    pub phase: u8,
    pub t: u32,
    pub x: f32,
    pub y: f32,
    /// Frames the guardian cannot be hurt by the signal again.
    pub inv: u32,
    pub flash: u32,
    /// The Forkbomb's bodies.
    pub bodies: Vec<Body>,
    /// The Static's eye is open; the Sandglass's top bulb is lit.
    pub open: bool,
    /// The Sandglass turning over (frames left).
    pub flip: u32,
    /// The Bell Daemon's swing angle.
    pub angle: f32,
    /// The Static's beams: x, warning frames left, firing frames left.
    pub beams: Vec<(f32, u32, u32)>,
    /// The Static's height.
    pub band: f32,
    pub timer: u32,
    pub timer2: u32,
    pub diff: Difficulty,
}

/// Something a guardian throws.
#[derive(Clone, Debug, PartialEq)]
pub struct Bolt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// 0 noise, 1 a glass shard, 2 a forked spark.
    pub k: u8,
}

/// The Bell Daemon's small daemons.
#[derive(Clone, Debug, PartialEq)]
pub struct Minion {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub t: u32,
}

/// A part of a guardian the signal can touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub weak: bool,
    pub body: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BHit {
    pub weak: bool,
    pub body: usize,
}

pub const FORK_R: [f32; 3] = [13.0, 9.0, 6.0];

impl Boss {
    pub fn new(k: BossK, diff: Difficulty) -> Boss {
        let hp = match k {
            BossK::Breacher => diff.pick(30, 36, 45),
            BossK::Sandglass => diff.pick(30, 36, 45),
            BossK::BellDaemon => diff.pick(33, 42, 51),
            BossK::Forkbomb => 0,
            BossK::Static => diff.pick(48, 60, 72),
        };
        let mut b = Boss {
            k,
            hp,
            max: hp,
            phase: 0,
            t: 0,
            x: 128.0,
            y: 46.0,
            inv: 0,
            flash: 0,
            bodies: Vec::new(),
            open: false,
            flip: 0,
            angle: 0.0,
            beams: Vec::new(),
            band: 22.0,
            timer: 0,
            timer2: 0,
            diff,
        };
        if k == BossK::Forkbomb {
            let hp0 = fork_hp(0, diff);
            b.bodies.push(Body {
                x: 128.0,
                y: 50.0,
                vx: diff.pick(0.45, 0.55, 0.65),
                vy: 0.3,
                gen: 0,
                hp: hp0,
            });
            b.max = hp0 + 2 * fork_hp(1, diff) + 4 * fork_hp(2, diff);
            b.hp = b.max;
        }
        if k == BossK::Sandglass {
            b.y = 62.0;
            b.open = true;
        }
        if k == BossK::Static {
            b.open = true;
        }
        b
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }

    pub fn centre(&self) -> (f32, f32) {
        match self.k {
            BossK::BellDaemon => self.bell_pos(),
            BossK::Static => (self.x, FY0 + self.band / 2.0),
            BossK::Forkbomb => self
                .bodies
                .first()
                .map(|b| (b.x, b.y))
                .unwrap_or((self.x, self.y)),
            _ => (self.x, self.y),
        }
    }

    pub fn bell_pos(&self) -> (f32, f32) {
        let l = 58.0;
        (128.0 + self.angle.sin() * l, 12.0 + self.angle.cos() * l)
    }

    /// Where the guardian can be hurt now (or will soon be).
    pub fn weak_point(&self) -> Option<(f32, f32)> {
        if self.dead() {
            return None;
        }
        match self.k {
            BossK::Forkbomb => self
                .bodies
                .iter()
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .map(|b| (b.x, b.y)),
            BossK::Sandglass => {
                let top = if self.flip > 0 { !self.open } else { self.open };
                Some((self.x, if top { self.y - 17.0 } else { self.y + 17.0 }))
            }
            _ => self
                .parts_all()
                .iter()
                .find(|p| p.weak)
                .map(|p| (p.x + p.w / 2.0, p.y + p.h / 2.0)),
        }
    }

    /// Every part, weak where it would be weak if open.
    fn parts_all(&self) -> Vec<Part> {
        let mut v = self.parts();
        if self.k == BossK::Static {
            let ey = FY0 + self.band + 6.0;
            v.retain(|p| !p.weak);
            v.push(Part {
                x: self.x - 12.0,
                y: ey - 6.0,
                w: 24.0,
                h: 12.0,
                weak: true,
                body: 0,
            });
        }
        v
    }

    /// The parts the signal bounces off, and which of them hurt.
    pub fn parts(&self) -> Vec<Part> {
        let p = |x: f32, y: f32, w: f32, h: f32, weak: bool| Part {
            x,
            y,
            w,
            h,
            weak,
            body: 0,
        };
        match self.k {
            BossK::Breacher => vec![
                p(self.x - 30.0, self.y - 12.0, 60.0, 18.0, false),
                p(self.x - 9.0, self.y + 6.0, 18.0, 6.0, true),
            ],
            BossK::Sandglass => {
                let lit_top = self.flip == 0 && self.open;
                let lit_bot = self.flip == 0 && !self.open;
                vec![
                    p(self.x - 14.0, self.y - 26.0, 28.0, 18.0, lit_top),
                    p(self.x - 4.0, self.y - 8.0, 8.0, 16.0, false),
                    p(self.x - 14.0, self.y + 8.0, 28.0, 18.0, lit_bot),
                ]
            }
            BossK::BellDaemon => {
                let (bx, by) = self.bell_pos();
                vec![
                    p(bx - 16.0, by - 14.0, 32.0, 22.0, false),
                    p(bx - 5.0, by + 8.0, 10.0, 6.0, true),
                ]
            }
            BossK::Forkbomb => self
                .bodies
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let r = FORK_R[b.gen as usize];
                    Part {
                        x: b.x - r,
                        y: b.y - r,
                        w: r * 2.0,
                        h: r * 2.0,
                        weak: true,
                        body: i,
                    }
                })
                .collect(),
            BossK::Static => {
                let ey = FY0 + self.band + 6.0;
                vec![
                    p(FX0, FY0, FX1 - FX0, self.band, false),
                    p(self.x - 12.0, ey - 6.0, 24.0, 12.0, self.open),
                ]
            }
        }
    }
}

fn fork_hp(gen: u8, diff: Difficulty) -> i32 {
    let base = [18, 9, 6][gen as usize];
    (base as f32 * diff.pick(0.8, 1.0, 1.2)).round() as i32
}

fn overlaps(p: &Part, x: f32, y: f32, rad: f32) -> bool {
    x + rad > p.x && x - rad < p.x + p.w && y + rad > p.y && y - rad < p.y + p.h
}

/// The guardian part a ball at (x, y) would touch.
pub fn ball_hit(w: &World, x: f32, y: f32, rad: f32) -> Option<BHit> {
    let b = w.boss.as_ref()?;
    if b.dead() {
        return None;
    }
    let parts = b.parts();
    // A weak part wins over the hull it sits on.
    let mut hit = None;
    for p in &parts {
        if overlaps(p, x, y, rad) {
            if p.weak {
                return Some(BHit {
                    weak: true,
                    body: p.body,
                });
            }
            hit = Some(BHit {
                weak: false,
                body: p.body,
            });
        }
    }
    hit
}

pub fn damage_from_ball(w: &mut World, hit: BHit, dmg: u8) {
    let Some(b) = w.boss.as_mut() else {
        return;
    };
    if hit.weak && b.inv == 0 {
        b.inv = 20;
        hurt(w, hit.body, 3 * dmg as i32);
    } else {
        w.ev.push(Ev::Sfx(Sfx::BossClang));
    }
}

/// A weapon's shot reaching the guardian: true if it stops there.
pub fn shot_hit(w: &mut World, s: &Shot) -> bool {
    let Some(b) = w.boss.as_ref() else {
        return false;
    };
    if b.dead() {
        return false;
    }
    let rad = match s.k {
        ShotK::BigPulse => 5.0,
        ShotK::Scythe => 7.0,
        _ => 1.0,
    };
    let parts = b.parts();
    let Some(p) = parts
        .iter()
        .filter(|p| overlaps(p, s.x, s.y, rad))
        .max_by_key(|p| p.weak as u8)
        .copied()
    else {
        return false;
    };
    if p.weak {
        let dmg = match s.k {
            ShotK::BigPulse => 6,
            ShotK::Scythe => 4,
            ShotK::Pulse => 2,
            _ => 1,
        };
        hurt(w, p.body, dmg);
    } else {
        w.ev.push(Ev::Sfx(Sfx::BossClang));
    }
    true
}

fn hurt(w: &mut World, body: usize, pts: i32) {
    let Some(b) = w.boss.as_mut() else {
        return;
    };
    b.flash = 8;
    w.since_progress = 0;
    w.score += 100;
    w.ev.push(Ev::Sfx(Sfx::BossHit));
    let mut split = None;
    if b.k == BossK::Forkbomb {
        if let Some(bd) = b.bodies.get_mut(body) {
            bd.hp -= pts;
            if bd.hp <= 0 {
                split = Some(body);
            }
        }
    }
    b.hp = (b.hp - pts).max(0);
    if let Some(i) = split {
        let bd = b.bodies.remove(i);
        let diff = b.diff;
        if bd.gen < 2 {
            for s in [-1.0f32, 1.0] {
                let sp = [0.55, 0.8, 1.05][bd.gen as usize + 1] * diff.pick(0.85, 1.0, 1.15);
                b.bodies.push(Body {
                    x: bd.x + s * 6.0,
                    y: bd.y,
                    vx: s * sp,
                    vy: -0.5,
                    gen: bd.gen + 1,
                    hp: fork_hp(bd.gen + 1, diff),
                });
            }
            w.ev.push(Ev::Sfx(Sfx::Split));
        }
        w.ev.push(Ev::Explode {
            x: bd.x,
            y: bd.y,
            size: 2.0 - bd.gen as f32 * 0.5,
        });
        // The total is what the bodies have left.
        let b = w.boss.as_mut().unwrap();
        let unborn: i32 = b
            .bodies
            .iter()
            .map(|x| match x.gen {
                0 => 2 * fork_hp(1, diff) + 4 * fork_hp(2, diff),
                1 => 2 * fork_hp(2, diff),
                _ => 0,
            })
            .sum();
        b.hp = b.bodies.iter().map(|x| x.hp.max(0)).sum::<i32>() + unborn;
    }
    let b = w.boss.as_mut().unwrap();
    let phase = if b.hp * 3 > b.max * 2 {
        0
    } else if b.hp * 3 > b.max {
        1
    } else {
        2
    };
    let bell = b.k == BossK::BellDaemon;
    if phase != b.phase && b.hp > 0 {
        b.phase = phase;
        w.ev.push(Ev::Phase(phase));
    }
    if bell && pts >= 3 {
        toll(w);
    }
}

/// The row of the grid at a height.
fn row_at(w: &World, y: f32) -> Option<usize> {
    let r = ((y - w.gy0()) / CH).floor() as i32;
    (0..ROWS as i32).contains(&r).then_some(r as usize)
}

fn col_at(x: f32) -> usize {
    (((x - FX0) / 16.0).floor() as i32).clamp(0, COLS as i32 - 1) as usize
}

/// One frame of the guardian.
pub fn update(w: &mut World) {
    let Some(mut b) = w.boss.take() else {
        return;
    };
    if b.dead() {
        w.boss = Some(b);
        return;
    }
    b.t += 1;
    b.inv = b.inv.saturating_sub(1);
    b.flash = b.flash.saturating_sub(1);
    let d = w.diff;
    let fast = 1.0 + b.phase as f32 * 0.35;
    let mut bolts: Vec<Bolt> = Vec::new();
    let mut new_cells: Vec<(usize, usize, Cell)> = Vec::new();
    match b.k {
        BossK::Breacher => {
            let tt = b.t as f32;
            b.x = 128.0 + (tt * 0.011 * fast).sin() * 72.0;
            b.timer += 1;
            let every = (d.pick(150.0, 120.0, 95.0) / fast) as u32;
            if b.timer >= every {
                b.timer = 0;
                if b.phase >= 2 {
                    for vx in [-0.6, 0.0, 0.6] {
                        bolts.push(Bolt {
                            x: b.x,
                            y: b.y + 12.0,
                            vx,
                            vy: 1.5,
                            k: 0,
                        });
                    }
                } else {
                    bolts.push(Bolt {
                        x: b.x,
                        y: b.y + 12.0,
                        vx: 0.0,
                        vy: 1.6,
                        k: 0,
                    });
                }
            }
            // Rows of noise laid under the hull.
            b.timer2 += 1;
            if b.timer2 >= d.pick(600, 480, 400) {
                b.timer2 = 0;
                if let Some(r) = row_at(w, b.y + 26.0) {
                    let c = col_at(b.x);
                    for cc in c.saturating_sub(1)..=(c + 1).min(COLS - 1) {
                        if w.cells[r][cc].k == K::Empty {
                            let mut n = Cell::of(K::Noise, 1, 8);
                            n.grow = 0;
                            new_cells.push((r, cc, n));
                        }
                    }
                }
            }
        }
        BossK::Sandglass => {
            let tt = b.t as f32;
            b.x = 128.0 + (tt * 0.008 * fast).sin() * 56.0;
            b.timer += 1;
            if b.flip > 0 {
                b.flip -= 1;
                if b.flip == 0 {
                    b.open = !b.open;
                }
            } else if b.timer >= (d.pick(320.0, 280.0, 240.0) / fast) as u32 {
                b.timer = 0;
                b.flip = 40;
                w.ev.push(Ev::Sfx(Sfx::Glass));
                if b.phase >= 1 {
                    // Panes of glass in the open rows.
                    for _ in 0..2 {
                        let r = 8 + w.rng.below(3) as usize;
                        let c = w.rng.below(COLS as u32) as usize;
                        if w.cells[r][c].k == K::Empty {
                            new_cells.push((r, c, Cell::of(K::Glass, 1, 0)));
                        }
                    }
                }
            }
            b.timer2 += 1;
            if b.timer2 >= (d.pick(130.0, 100.0, 80.0) / fast) as u32 {
                b.timer2 = 0;
                let vx = w.rng.s() * 0.9;
                bolts.push(Bolt {
                    x: b.x,
                    y: b.y + 24.0,
                    vx,
                    vy: 1.3,
                    k: 1,
                });
            }
        }
        BossK::BellDaemon => {
            let tt = b.t as f32;
            b.angle = (tt * 0.02 * fast).sin() * 0.85;
            let (bx, by) = b.bell_pos();
            b.timer += 1;
            if b.timer >= (d.pick(260.0, 210.0, 170.0) / fast) as u32 {
                b.timer = 0;
                let vx = if w.rng.chance(0.5) { 0.5 } else { -0.5 };
                w.minions.push(Minion {
                    x: bx,
                    y: by + 10.0,
                    vx,
                    t: 0,
                });
            }
        }
        BossK::Forkbomb => {
            let lo = FY0 + 4.0;
            let hi = 124.0;
            for bd in b.bodies.iter_mut() {
                let r = FORK_R[bd.gen as usize];
                bd.x += bd.vx;
                bd.y += bd.vy;
                if bd.x - r < FX0 {
                    bd.x = FX0 + r;
                    bd.vx = bd.vx.abs();
                }
                if bd.x + r > FX1 {
                    bd.x = FX1 - r;
                    bd.vx = -bd.vx.abs();
                }
                if bd.y - r < lo {
                    bd.y = lo + r;
                    bd.vy = bd.vy.abs();
                }
                if bd.y + r > hi {
                    bd.y = hi - r;
                    bd.vy = -bd.vy.abs();
                }
            }
            b.timer += 1;
            if b.timer >= d.pick(150, 120, 95) && !b.bodies.is_empty() {
                b.timer = 0;
                let i = w.rng.below(b.bodies.len() as u32) as usize;
                let bd = &b.bodies[i];
                if bd.gen < 2 {
                    bolts.push(Bolt {
                        x: bd.x,
                        y: bd.y + FORK_R[bd.gen as usize],
                        vx: 0.0,
                        vy: 1.4,
                        k: 2,
                    });
                }
            }
        }
        BossK::Static => {
            let tt = b.t as f32;
            b.x = 128.0 + (tt * 0.01 * fast).sin() * 64.0;
            let want = if b.phase >= 2 { 34.0 } else { 22.0 };
            if b.band < want {
                b.band += 0.1;
            }
            // The eye opens and shuts.
            b.timer += 1;
            let (open_f, shut_f) = (d.pick(260, 220, 180), 150);
            if b.open && b.timer >= open_f {
                b.open = false;
                b.timer = 0;
            } else if !b.open && b.timer >= shut_f {
                b.open = true;
                b.timer = 0;
            }
            // Phase 0 and up: a shield of noise regrows under the eye.
            b.timer2 += 1;
            if b.timer2 % d.pick(420, 360, 300) == 0 {
                if let Some(r) = row_at(w, FY0 + b.band + 26.0) {
                    let c = col_at(b.x);
                    for cc in c.saturating_sub(1)..=(c + 1).min(COLS - 1) {
                        if w.cells[r][cc].k == K::Empty {
                            let mut n = Cell::of(K::Noise, 1, 8);
                            n.grow = 0;
                            new_cells.push((r, cc, n));
                        }
                    }
                }
            }
            // Phase 1: beams down at the shield.
            if b.phase >= 1 && b.timer2 % d.pick(240, 190, 150) == 0 {
                b.beams.push((w.shield_x, 60, 30));
            }
            // Phase 2: noise rains.
            if b.phase >= 2 && b.timer2 % d.pick(90, 70, 55) == 0 {
                let x = FX0 + 8.0 + w.rng.f() * (FX1 - FX0 - 16.0);
                bolts.push(Bolt {
                    x,
                    y: FY0 + b.band,
                    vx: 0.0,
                    vy: 1.5,
                    k: 0,
                });
            }
            let mut struck = false;
            let (sx, hw) = (w.shield_x, w.half_w());
            for beam in b.beams.iter_mut() {
                if beam.1 > 0 {
                    beam.1 -= 1;
                    if beam.1 == 0 {
                        w.ev.push(Ev::Sfx(Sfx::BossShot));
                    }
                } else if beam.2 > 0 {
                    beam.2 -= 1;
                    if (sx - beam.0).abs() < hw + 4.0 {
                        struck = true;
                    }
                }
            }
            b.beams.retain(|beam| beam.1 > 0 || beam.2 > 0);
            if struck {
                w.strike();
            }
        }
    }
    if !bolts.is_empty() {
        w.ev.push(Ev::Sfx(Sfx::BossShot));
    }
    w.bolts.extend(bolts);
    for (r, c, cell) in new_cells {
        w.set_cell(r, c, cell);
    }
    // Push the signal out of a guardian that moved into it.
    let rad = w.ball_r();
    let parts = b.parts();
    for ball in w.balls.iter_mut() {
        if ball.held.is_some() {
            continue;
        }
        for p in &parts {
            if overlaps(p, ball.x, ball.y, rad) {
                if ball.y > p.y + p.h / 2.0 {
                    ball.y = p.y + p.h + rad + 0.01;
                    ball.dy = ball.dy.abs();
                } else {
                    ball.y = p.y - rad - 0.01;
                    ball.dy = -ball.dy.abs();
                }
            }
        }
    }
    w.boss = Some(b);
    update_missiles(w);
}

/// Bolts and small daemons: they fall, strike the shield, or die.
fn update_missiles(w: &mut World) {
    let (sx, hw) = (w.shield_x, w.half_w());
    let mut struck = false;
    w.bolts.retain_mut(|b| {
        b.x += b.vx;
        b.y += b.vy;
        if b.x < FX0 + 2.0 || b.x > FX1 - 2.0 {
            b.vx = -b.vx;
        }
        if b.y + 3.0 >= SHIELD_Y && b.y - 3.0 <= SHIELD_Y + 4.0 && (b.x - sx).abs() <= hw + 2.0 {
            struck = true;
            return false;
        }
        b.y < LOST_Y
    });
    if struck {
        w.strike();
    }
    let rad = w.ball_r();
    let mut reversed = false;
    let mut killed = Vec::new();
    let balls: Vec<(f32, f32)> = w
        .balls
        .iter()
        .filter(|b| b.held.is_none())
        .map(|b| (b.x, b.y))
        .collect();
    let shots: Vec<(f32, f32)> = w.shots.iter().map(|s| (s.x, s.y)).collect();
    w.minions.retain_mut(|m| {
        m.t += 1;
        m.y += 0.55;
        m.x += m.vx + (m.t as f32 * 0.08).sin() * 0.6;
        if m.x < FX0 + 5.0 || m.x > FX1 - 5.0 {
            m.vx = -m.vx;
            m.x = m.x.clamp(FX0 + 5.0, FX1 - 5.0);
        }
        let hit = |&(x, y): &(f32, f32)| (x - m.x).abs() < 5.0 + rad && (y - m.y).abs() < 5.0 + rad;
        if balls.iter().any(hit) || shots.iter().any(hit) {
            killed.push((m.x, m.y));
            return false;
        }
        if m.y + 4.0 >= SHIELD_Y && m.y - 4.0 <= SHIELD_Y + 4.0 && (m.x - sx).abs() <= hw + 4.0 {
            reversed = true;
            return false;
        }
        m.y < LOST_Y
    });
    for (x, y) in killed {
        w.score += 50;
        w.ev.push(Ev::Explode { x, y, size: 0.7 });
        w.ev.push(Ev::Sfx(Sfx::Break));
    }
    if reversed {
        let t = &mut w.timers[super::sim::T::Reverse as usize];
        *t = (*t).max(180);
        w.ev.push(Ev::Sfx(Sfx::Daemon));
    }
}

/// The Bell Daemon's toll on a hit: the rows shift.
pub fn toll(w: &mut World) {
    w.shift_rows();
    w.ev.push(Ev::Sfx(Sfx::Bell));
    w.ev.push(Ev::Ring);
}
