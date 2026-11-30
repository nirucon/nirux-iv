//! NIRUX, the hero: the guardian the Core made and woke when NULL took it.
//! This file is the same in every NIRUX game (NIRUX II adds the side view).
//! NIRUX III adds the small side view for its chambers (`tiny`).
//! NIRUX IV adds the shield bearer to it (`Tiny::Hold`): both arms up,
//! holding the visor's light drawn out into a beam over the helmet.
//! No face and no voice; a pale helmet with a green chevron visor, a blue
//! suit and a red scarf. These colours and shapes are the canon (see
//! docs/LORE.md), so every NIRUX game draws the hero the same way.
//!
//! The portrait is drawn by code at any size: shaded with an ordered
//! dither the way C64 artists shaded by hand, then given a black outline so
//! it reads on raster bars and stars alike.
// The canon is the same file in every game; each uses what it needs.
#![allow(dead_code)]
use crate::fb::{Fb, Sprite};
use crate::palette::*;

/// The canon colours.
pub const ARMOUR: [u8; 4] = [DGREY, GREY, LGREY, WHITE];
pub const SUIT: [u8; 4] = [BLACK, BLUE, LBLUE, CYAN];
pub const SCARF: [u8; 3] = [BROWN, RED, LRED];
pub const VISOR: u8 = LGREEN;
pub const VISOR_HALO: u8 = GREEN;

const BAYER: [[f32; 4]; 4] = [
    [0.03, 0.53, 0.16, 0.66],
    [0.78, 0.28, 0.91, 0.41],
    [0.22, 0.72, 0.09, 0.59],
    [0.97, 0.47, 0.84, 0.34],
];

/// A shade from a ramp, dithered: `v` from 0 (dark) to 1 (light).
fn shade(ramp: &[u8], v: f32, x: i32, y: i32) -> u8 {
    let n = ramp.len() as f32 - 1.0;
    let f = v.clamp(0.0, 1.0) * n;
    let i = f.floor();
    let th = BAYER[(y & 3) as usize][(x & 3) as usize];
    let k = if f - i > th { i + 1.0 } else { i };
    ramp[(k as usize).min(ramp.len() - 1)]
}

/// Light from the upper left, a little in front.
fn lit(nx: f32, ny: f32, nz: f32) -> f32 {
    let (lx, ly, lz) = (-0.48f32, -0.58f32, 0.66f32);
    (nx * lx + ny * ly + nz * lz).max(0.0)
}

/// The visor line: a wide, shallow chevron pointing down.
fn visor_v(u: f32) -> f32 {
    0.10 - 0.30 * u.abs()
}

/// The portrait, `r` pixels to the helmet's radius (16 is a small badge,
/// 30 fills a story screen). `t` animates the scarf and the visor glint;
/// `glow` from 0 to 1 lights the visor (0 is asleep, as in the prologue).
pub fn portrait(r: f32, t: u32, glow: f32) -> Sprite {
    let w = (r * 4.4) as i32;
    let h = (r * 3.0) as i32;
    // The helmet's centre in the sprite.
    let (cx, cy) = (r * 1.65, r * 1.05);
    let mut px = vec![CLEAR; (w * h) as usize];
    let tf = t as f32;
    let glint = ((t % 240) as f32 / 60.0) - 1.6;
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5 - cx) / r;
            let v = (y as f32 + 0.5 - cy) / r;
            let mut c = CLEAR;
            // The scarf's tail: out from the neck and up into the wind,
            // forked at the end.
            {
                let s = (u - 0.3) / 2.4;
                if (0.0..=1.0).contains(&s) {
                    let ph = tf * 0.08 - s * 5.5;
                    let mid = 0.58 - s * 0.55 + ph.sin() * 0.2 * s;
                    let half = 0.2 * (1.0 - s * 0.5);
                    let d = v - mid;
                    let fork = s > 0.72 && d.abs() < half * 0.28;
                    if d.abs() < half && !fork && !(s > 0.95 && (x + y) % 2 == 0) {
                        let fold = ph.cos() * 0.5 + 0.5;
                        let l = 0.45 + fold * 0.55 - (d / half) * 0.3;
                        c = shade(&SCARF, l, x, y);
                        if (d.abs() - half).abs() < 0.04 && d < 0.0 {
                            c = LRED;
                        }
                    }
                }
            }
            // The chest: a plate with a collar and the Core's mark.
            if v > 0.5 {
                let half = 0.62 + (v - 0.5) * 0.75;
                if u.abs() < half {
                    let mut l = 0.5 - u * 0.4 - (v - 0.5) * 0.35;
                    // The collar's V and the centre seam.
                    let collar = (v - 0.62 - u.abs() * 0.7).abs() < 0.05;
                    if collar {
                        l += 0.45;
                    }
                    if u.abs() < 0.03 && v > 0.9 {
                        l -= 0.4;
                    }
                    c = shade(&SUIT, l, x, y);
                    let (du, dv) = (u.abs(), (v - 1.08).abs());
                    if du + dv < 0.12 {
                        c = match (glow > 0.4, du + dv < 0.05) {
                            (true, true) => WHITE,
                            (true, false) => VISOR,
                            (false, _) => DGREY,
                        };
                    } else if du + dv < 0.18 {
                        c = BLACK;
                    }
                }
            }
            // The shoulder guards: two plates each, a lit rim on top.
            for side in [-1.0f32, 1.0] {
                for (ou, ov, ru, rv, dim) in
                    [(1.02, 1.18, 0.46, 0.3, 0.75), (0.9, 0.88, 0.52, 0.36, 1.0)]
                {
                    let (pu, pv) = ((u - side * ou) / ru, (v - ov) / rv);
                    let q = pu * pu + pv * pv;
                    if q < 1.0 {
                        let nz = (1.0 - q).sqrt();
                        let mut l = (lit(pu, pv, nz) * 1.1 + 0.1) * dim;
                        if q > 0.62 && q < 0.8 && pv < 0.0 {
                            l = 1.0;
                        }
                        c = if q > 0.88 {
                            BLACK
                        } else {
                            shade(&SUIT, l, x, y)
                        };
                    }
                }
            }
            // The neck.
            if u.abs() < 0.3 && (0.40..0.75).contains(&v) && c == CLEAR {
                c = shade(&ARMOUR, 0.15 - u * 0.2, x, y);
            }
            // The scarf wrapped round the neck.
            {
                let mid = 0.60 + 0.14 * u * u;
                let d = v - mid;
                if u.abs() < 0.58 && d.abs() < 0.13 {
                    let l = 0.75 - u * 0.4 - d * 2.0 + ((u * 9.0).sin() * 0.12);
                    c = shade(&SCARF, l, x, y);
                }
            }
            // The helmet: a dome and a jaw guard.
            let (hu, hv) = (u / 0.66, (v + 0.04) / 0.74);
            let q = hu * hu + hv * hv;
            let jaw = (0.15..0.56).contains(&v) && u.abs() < 0.54 - (v - 0.15) * 0.75;
            if q < 1.0 || jaw {
                let (nx, ny, nz) = if q < 1.0 {
                    (hu, hv, (1.0 - q).sqrt())
                } else {
                    (u * 1.2, 0.5, 0.6)
                };
                let mut l = lit(nx, ny, nz) * 1.15;
                // A ridge over the crown.
                if u.abs() < 0.05 && v < -0.2 {
                    l += 0.3;
                } else if (0.05..0.1).contains(&u.abs()) && v < -0.2 {
                    l -= 0.3;
                }
                c = shade(&ARMOUR, l, x, y);
                // Rim light from the right.
                if q < 1.0 && q > 0.78 && nx > 0.55 {
                    c = LBLUE;
                }
                if q < 1.0 && q > 0.9 && nx < -0.2 {
                    c = BLACK;
                }
                // The jaw seam.
                if jaw && q >= 1.0 && (v - 0.33).abs() < 0.03 {
                    c = DGREY;
                }
                // The visor plate and its slit.
                let vv = visor_v(u);
                let d = v - vv;
                if u.abs() < 0.54 && d.abs() < 0.14 {
                    c = if d > 0.1 { DGREY } else { BLACK };
                    // A reflection running down the plate.
                    if ((u + d * 1.6) - 0.28).abs() < 0.03 {
                        c = BLUE;
                    }
                    if glow > 0.0 {
                        if d.abs() < 0.075 && glow > 0.4 {
                            c = VISOR_HALO;
                        }
                        if d.abs() < 0.045 {
                            c = if glow > 0.7 { VISOR } else { VISOR_HALO };
                            if glow > 0.95 && (u - glint).abs() < 0.07 {
                                c = WHITE;
                            }
                        }
                    }
                }
            }
            // The bust fades out at the bottom, dithered.
            if v > 1.45 && c != CLEAR {
                let k = (v - 1.45) / 0.45;
                if BAYER[(y & 3) as usize][(x & 3) as usize] < k {
                    c = CLEAR;
                }
            }
            px[(y * w + x) as usize] = c;
        }
    }
    outline(Sprite { w, h, px })
}

/// A black line round the sprite's shape.
fn outline(s: Sprite) -> Sprite {
    let mut o = s.clone();
    for y in 0..s.h {
        for x in 0..s.w {
            if s.px[(y * s.w + x) as usize] != CLEAR {
                continue;
            }
            let near = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0
                    && ny >= 0
                    && nx < s.w
                    && ny < s.h
                    && s.px[(ny * s.w + nx) as usize] != CLEAR
            });
            if near {
                o.px[(y * s.w + x) as usize] = BLACK;
            }
        }
    }
    o
}

/// Draws the portrait with its helmet centre near (x, y).
pub fn draw(fb: &mut Fb, x: i32, y: i32, r: f32, t: u32, glow: f32) {
    let s = portrait(r, t, glow);
    fb.blit(&s, x - (r * 1.65) as i32, y - (r * 1.05) as i32);
}

/// The hero on foot, seen from above, over a body already drawn at (x, y)
/// facing (fx, fy): the pale helmet, the visor's green glint towards where
/// NIRUX looks, and the scarf's end fluttering behind.
pub fn topdown(fb: &mut Fb, x: i32, y: i32, fx: f32, fy: f32, t: u32) {
    let (px, py) = (-fy, fx);
    let flut = ((t / 5) % 3) as f32 - 1.0;
    for (k, c) in [(3.5f32, SCARF[1]), (5.0, SCARF[2]), (6.5, SCARF[1])] {
        let sx = x as f32 - fx * k + px * flut * (k - 3.0) * 0.5;
        let sy = y as f32 - 1.0 - fy * k + py * flut * (k - 3.0) * 0.5;
        fb.set(sx.round() as i32, sy.round() as i32, c);
    }
    let hx = x - fx.round() as i32 / 2;
    fb.disc(hx, y - 2, 2, ARMOUR[2]);
    fb.set(hx - 1, y - 3, WHITE);
    fb.set(
        (hx as f32 + fx * 1.6).round() as i32,
        (y as f32 - 2.0 + fy * 1.6).round() as i32,
        VISOR,
    );
}

/// What NIRUX is doing, for the side view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    Stand,
    /// Running; the phase turns once per stride.
    Run(f32),
    /// In the air; negative is rising.
    Air(f32),
    Crouch,
    /// On a ladder; the phase moves the hands.
    Climb(f32),
    Hurt,
}

/// NIRUX seen from the side, feet at (x, y), facing right if `f` is 1 and
/// left if -1. `scarf` is how many pieces are left (0 to 3): the scarf is
/// the health, and it is drawn that long. `aim_up` raises the arm.
#[allow(clippy::too_many_arguments)]
pub fn side(
    fb: &mut Fb,
    x: i32,
    y: i32,
    pose: Pose,
    f: i32,
    t: u32,
    scarf: u8,
    firing: bool,
    aim_up: bool,
) {
    let fx = |dx: i32| x + dx * f;
    let (hip, crouch) = match pose {
        Pose::Crouch => (y - 6, true),
        _ => (y - 9, false),
    };
    let top = if crouch { hip - 8 } else { hip - 9 };
    // The scarf first, behind everything: it streams back from the neck,
    // longer the more is left, and flies higher when running or falling.
    let len = [0, 5, 9, 13][scarf.min(3) as usize];
    let lift = match pose {
        Pose::Run(_) => 1.0,
        Pose::Air(vy) => (vy * 0.6).clamp(-1.5, 2.0),
        _ => -0.6,
    };
    let (nx, ny) = (fx(-1), top + 2);
    fb.set(nx, ny, SCARF[1]);
    fb.set(fx(0), ny, SCARF[1]);
    for k in 1..=len {
        let kf = k as f32;
        let wave = (t as f32 * 0.3 - kf * 0.8).sin() * (kf * 0.12 + 0.3);
        let sy = ny as f32 + wave - lift * kf * 0.18
            + if matches!(pose, Pose::Stand | Pose::Crouch) {
                kf * 0.45
            } else {
                0.0
            };
        let sx = nx - f * k;
        let c = if k % 3 == 0 { SCARF[2] } else { SCARF[1] };
        fb.set(sx, sy.round() as i32, c);
        if k < len - 2 {
            fb.set(sx, sy.round() as i32 + 1, SCARF[0]);
        }
    }
    if len > 4 {
        // The forked end.
        let k = len + 1;
        let wave = (t as f32 * 0.3 - k as f32 * 0.8).sin() * 1.5;
        fb.set(nx - f * k, ny + wave.round() as i32 - 1, SCARF[2]);
        fb.set(nx - f * k, ny + wave.round() as i32 + 2, SCARF[1]);
    }
    // Legs.
    let leg = |fb: &mut Fb, hx: i32, hy: i32, kx: i32, ky: i32, ex: i32, ey: i32, c: u8| {
        fb.line(hx, hy, kx, ky, c);
        fb.line(hx + 1, hy, kx + 1, ky, c);
        fb.line(kx, ky, ex, ey, c);
        fb.line(kx + 1, ky, ex + 1, ey, c);
        fb.hline(ex.min(ex + 2 * f), ex.max(ex + 2 * f), ey, BLACK);
    };
    match pose {
        Pose::Run(ph) => {
            for (side, c) in [(1.0f32, SUIT[1]), (-1.0, SUIT[2])] {
                let a = ph * std::f32::consts::TAU
                    + if side > 0.0 {
                        0.0
                    } else {
                        std::f32::consts::PI
                    };
                let fxo = (a.sin() * 4.0) as i32;
                let up = (a.cos().max(0.0) * 3.0) as i32;
                leg(
                    fb,
                    x,
                    hip,
                    fx(fxo / 2 + 1),
                    hip + 4 - up / 2,
                    fx(fxo),
                    y - up,
                    c,
                );
            }
        }
        Pose::Air(_) => {
            leg(fb, x, hip, fx(3), hip + 2, fx(1), hip + 6, SUIT[1]);
            leg(fb, x, hip, fx(-1), hip + 4, fx(-3), y - 1, SUIT[2]);
        }
        Pose::Crouch => {
            leg(fb, x, hip, fx(4), hip + 2, fx(3), y, SUIT[1]);
            leg(fb, x, hip, fx(-2), hip + 3, fx(-3), y, SUIT[2]);
        }
        Pose::Climb(ph) => {
            let a = ((ph * std::f32::consts::TAU).sin() * 2.0) as i32;
            leg(
                fb,
                x,
                hip,
                x - 1,
                hip + 4 + a,
                x - 1,
                y - 1 + a.min(0),
                SUIT[1],
            );
            leg(
                fb,
                x,
                hip,
                x + 2,
                hip + 4 - a,
                x + 2,
                y - 1 - a.max(0),
                SUIT[2],
            );
        }
        _ => {
            leg(fb, x, hip, fx(1), hip + 4, fx(1), y, SUIT[1]);
            leg(fb, x, hip, fx(-1), hip + 4, fx(-2), y, SUIT[2]);
        }
    }
    // The body.
    let hurt = pose == Pose::Hurt;
    let body = if hurt && t % 4 < 2 { WHITE } else { SUIT[2] };
    fb.rect(x - 3, top + 2, 7, hip - top - 1, body);
    fb.line(fx(-3), top + 2, fx(-3), hip, SUIT[1]);
    fb.hline(x - 3, x + 3, hip, SUIT[1]);
    fb.set(fx(2), top + 3, SUIT[3]);
    fb.set(fx(1), top + 5, VISOR);
    // The shoulder guard.
    fb.disc(fx(-1), top + 3, 2, SUIT[2]);
    fb.set(fx(-1), top + 1, SUIT[3]);
    fb.set(fx(-2), top + 2, SUIT[3]);
    // The arm: forward, raised, or reaching for the rungs.
    let (sx, sy) = (fx(0), top + 3);
    let (hx, hy) = match pose {
        Pose::Climb(ph) => (x + if (ph * 2.0) as i32 % 2 == 0 { 1 } else { -1 }, top - 3),
        _ if aim_up => (fx(3), top - 5),
        _ if firing => (fx(7), top + 3),
        _ => (fx(4), top + 6),
    };
    fb.line(sx, sy, hx, hy, SUIT[1]);
    fb.line(sx, sy + 1, hx, hy + 1, SUIT[2]);
    fb.set(hx, hy, ARMOUR[1]);
    fb.set(hx, hy + 1, ARMOUR[0]);
    // The helmet, the visor's chevron towards where NIRUX looks, its glint.
    let (cx, cy) = (x, top - 2);
    fb.disc(cx, cy, 3, ARMOUR[2]);
    fb.set(fx(-2), cy - 2, WHITE);
    fb.set(fx(-1), cy - 3, WHITE);
    fb.set(fx(-3), cy + 1, ARMOUR[1]);
    fb.set(fx(-2), cy + 2, ARMOUR[1]);
    fb.set(fx(1), cy, BLACK);
    fb.set(fx(2), cy, VISOR);
    fb.set(fx(3), cy - 1, VISOR);
    fb.set(fx(2), cy + 1, BLACK);
    fb.set(fx(3), cy, if t % 90 < 4 { WHITE } else { VISOR_HALO });
    fb.set(fx(0), cy + 3, ARMOUR[0]);
}

/// What NIRUX is doing in a chamber (NIRUX III), for the small side view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tiny {
    Stand,
    /// Walking; the phase turns once per step.
    Walk(f32),
    /// Digging or reaching towards a direction (0 up, 1 ahead, 2 down),
    /// the phase from 0 to 1 through one stroke.
    Dig(u8, f32),
    /// Leaning into a block.
    Push(f32),
    /// An arm raised: a shard taken.
    Cheer,
    /// Both arms up, holding the shield's beam over the helmet (NIRUX IV);
    /// the phase sways the arms as NIRUX runs with it.
    Hold(f32),
}

/// NIRUX seen from the side at the size of one 16 pixel tile (NIRUX III):
/// feet at (x, y), centred on x, facing right if `f` is 1 and left if -1.
/// The same helmet, chevron visor, blue suit, red scarf and chest diamond,
/// in fewer pixels and with a black outline so it reads on any ground;
/// `scarf` (0 to 3) is drawn that long.
#[allow(clippy::too_many_arguments)]
pub fn tiny(fb: &mut Fb, x: i32, y: i32, pose: Tiny, f: i32, t: u32, scarf: u8) {
    use std::cell::RefCell;
    thread_local! {
        static SCRATCH: RefCell<Fb> = RefCell::new(Fb::new());
    }
    // Drawn on a scratch picture first, then copied with its outline.
    const OX: i32 = 20;
    const OY: i32 = 24;
    SCRATCH.with(|s| {
        let mut s = s.borrow_mut();
        for yy in 0..OY + 4 {
            for xx in 0..OX * 2 {
                s.px[(yy * crate::fb::W + xx) as usize] = CLEAR;
            }
        }
        tiny_body(&mut s, OX, OY, pose, f, t, scarf);
        let at = |s: &Fb, xx: i32, yy: i32| {
            if xx < 0 || yy < 0 || xx >= OX * 2 || yy >= OY + 4 {
                CLEAR
            } else {
                s.px[(yy * crate::fb::W + xx) as usize]
            }
        };
        for yy in 0..OY + 4 {
            for xx in 0..OX * 2 {
                let c = at(&s, xx, yy);
                let (dx, dy) = (x - OX + xx, y - OY + yy);
                if c != CLEAR {
                    fb.set(dx, dy, c);
                } else if at(&s, xx - 1, yy) != CLEAR
                    || at(&s, xx + 1, yy) != CLEAR
                    || at(&s, xx, yy - 1) != CLEAR
                    || at(&s, xx, yy + 1) != CLEAR
                {
                    fb.set(dx, dy, BLACK);
                }
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn tiny_body(fb: &mut Fb, x: i32, y: i32, pose: Tiny, f: i32, t: u32, scarf: u8) {
    let fx = |dx: i32| x + dx * f;
    let crouch = matches!(pose, Tiny::Dig(2, _) | Tiny::Push(_));
    let dy = if crouch { 1 } else { 0 };
    let hip = y - 4 + dy;
    let top = y - 8 + dy;
    let cy = top - 3;
    // The scarf, behind everything, streaming back from the neck: two
    // pixels thick, as long as there are lives to burn.
    let len = [0, 4, 7, 10][scarf.min(3) as usize];
    let moving = matches!(pose, Tiny::Walk(_) | Tiny::Push(_));
    let mut end = (fx(-2), top + 1);
    for k in 1..=len {
        let kf = k as f32;
        let wave = (t as f32 * 0.3 - kf * 0.8).sin() * (0.2 + kf * 0.09);
        let droop = if moving { -0.12 * kf } else { 0.3 * kf };
        let sy = (top as f32 + 0.5 + wave + droop * 0.7).round() as i32;
        let sx = fx(-2 - k);
        fb.set(sx, sy, SCARF[2]);
        fb.set(sx, sy + 1, if k % 3 == 2 { SCARF[0] } else { SCARF[1] });
        end = (sx, sy);
    }
    if len > 0 {
        // The forked end.
        let wave = ((t as f32 * 0.3 - len as f32 * 0.8).sin() * 1.2).round() as i32;
        fb.set(end.0 - f, end.1 - 1 + wave, SCARF[2]);
        fb.set(end.0 - f, end.1 + 2 + wave, SCARF[1]);
    }
    fb.hline(x - 2, x + 2, top, SCARF[1]);
    fb.set(fx(-2), top + 1, SCARF[0]);
    fb.set(fx(1), top, SCARF[2]);
    // Legs, two pixels wide.
    let leg = |fb: &mut Fb, fx0: i32, c: u8| {
        fb.line(x, hip, fx0, y, c);
        fb.line(x + 1, hip, fx0 + 1, y, c);
        fb.hline(fx0.min(fx0 + f * 2), fx0.max(fx0 + f * 2) + 1, y, ARMOUR[0]);
    };
    match pose {
        Tiny::Walk(ph) | Tiny::Push(ph) => {
            let a = (ph * std::f32::consts::TAU).sin();
            let s = (a * 2.6).round() as i32;
            leg(fb, fx(s) - 1, SUIT[1]);
            leg(fb, fx(-s) - 1, SUIT[2]);
        }
        _ if crouch => {
            leg(fb, fx(2) - 1, SUIT[1]);
            leg(fb, fx(-2) - 1, SUIT[2]);
        }
        _ => {
            leg(fb, fx(1) - 1, SUIT[1]);
            leg(fb, fx(-1) - 1, SUIT[2]);
        }
    }
    // The body, the shoulder guard and the Core's diamond on the chest.
    fb.rect(x - 3, top + 1, 7, hip - top, SUIT[2]);
    fb.line(fx(-3), top + 1, fx(-3), hip, SUIT[1]);
    fb.hline(x - 3, x + 3, hip, SUIT[1]);
    fb.line(fx(3), top + 2, fx(3), hip - 1, SUIT[3]);
    fb.disc(fx(-1), top + 2, 2, SUIT[2]);
    fb.hline(fx(-2).min(fx(0)), fx(-2).max(fx(0)), top + 1, SUIT[3]);
    let pulse = (t / 8) % 6;
    let core = if pulse < 2 { WHITE } else { VISOR };
    fb.set(fx(1), top + 3, core);
    fb.set(fx(1), top + 2, VISOR);
    fb.set(fx(1), top + 4, VISOR);
    fb.set(fx(0), top + 3, VISOR_HALO);
    fb.set(fx(2), top + 3, VISOR_HALO);
    // The arm.
    let (sx, sy) = (fx(0), top + 2);
    let stroke = |p: f32| ((p * std::f32::consts::TAU).sin() * 1.5).round() as i32;
    let (hx, hy) = match pose {
        Tiny::Dig(0, p) => (fx(2), top - 6 - stroke(p).abs().min(1)),
        Tiny::Dig(1, p) => (fx(6 + stroke(p)), top + 2),
        Tiny::Dig(_, p) => (fx(4), y - 1 + stroke(p).min(0)),
        Tiny::Push(_) => (fx(5), top + 2),
        Tiny::Cheer => (fx(2), top - 7),
        Tiny::Walk(ph) => (fx(3 + stroke(ph).signum()), top + 5),
        Tiny::Stand => (fx(3), top + 5),
        Tiny::Hold(ph) => (fx(5 + stroke(ph).signum().max(0)), top - 7),
    };
    fb.line(sx, sy, hx, hy, SUIT[1]);
    fb.line(sx, sy + 1, hx, hy + 1, SUIT[1]);
    fb.rect(hx.min(hx + f), hy, 2, 2, ARMOUR[1]);
    if let Tiny::Hold(ph) = pose {
        // The other arm, up on the near side of the helmet.
        let hx2 = fx(-5 - stroke(ph + 0.5).signum().max(0));
        fb.line(fx(-2), sy, hx2, top - 7, SUIT[2]);
        fb.line(fx(-2), sy + 1, hx2, top - 6, SUIT[1]);
        fb.rect(hx2.min(hx2 - f), top - 7, 2, 2, ARMOUR[1]);
    }
    if let Tiny::Dig(d, p) = pose {
        // Sparks where the hand bites.
        if (p * 4.0) as i32 % 2 == 0 {
            let (kx, ky) = match d {
                0 => (hx, hy - 2),
                1 => (hx + 2 * f, hy),
                _ => (hx + 2 * f, hy + 1),
            };
            fb.set(kx, ky, YELLOW);
            fb.set(kx + f, ky - 1, WHITE);
        }
    }
    // The helmet: a pale dome with a ridge, the jaw guard, the chevron
    // visor towards where NIRUX looks, and its glint.
    fb.disc(x, cy, 4, ARMOUR[2]);
    fb.hline(x - 2, x + 2, cy - 4, ARMOUR[3]);
    fb.set(fx(-1), cy - 3, WHITE);
    fb.set(fx(-2), cy - 2, WHITE);
    fb.set(fx(-4), cy + 1, ARMOUR[1]);
    fb.set(fx(-3), cy + 2, ARMOUR[1]);
    fb.set(fx(-2), cy + 3, ARMOUR[1]);
    fb.hline(fx(0).min(fx(2)), fx(0).max(fx(2)), cy + 4, ARMOUR[0]);
    // The visor plate and its glowing slit.
    for (dx, dyy) in [
        (1, -1),
        (2, -1),
        (3, -1),
        (4, -1),
        (1, 0),
        (2, 1),
        (3, 1),
        (4, 0),
        (2, 0),
        (3, 0),
    ] {
        fb.set(fx(dx), cy + dyy, BLACK);
    }
    fb.set(fx(4), cy + 1, BLACK);
    let glint = t % 120 < 6;
    fb.set(fx(1), cy, VISOR_HALO);
    fb.set(fx(2), cy, VISOR);
    fb.set(fx(3), cy, if glint { WHITE } else { VISOR });
    fb.set(fx(4), cy - 1, VISOR);
    fb.set(fx(2), cy + 1, VISOR_HALO);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_portrait_has_its_canon_parts_at_every_size() {
        for r in [12.0, 18.0, 30.0] {
            let s = portrait(r, 0, 1.0);
            let has = |c: u8| s.px.contains(&c);
            assert!(has(VISOR), "visor at {r}");
            assert!(
                has(SCARF[1]) && has(SUIT[2]) && has(ARMOUR[2]),
                "colours at {r}"
            );
            // The outline closes the shape: no edge pixel is coloured.
            for x in 0..s.w {
                assert_eq!(s.px[x as usize], CLEAR);
            }
        }
        // Asleep, the visor is dark.
        assert!(!portrait(18.0, 0, 0.0).px.contains(&VISOR));
    }

    #[test]
    fn the_small_side_view_fits_a_tile_and_shows_the_canon() {
        for pose in [
            Tiny::Stand,
            Tiny::Walk(0.3),
            Tiny::Dig(0, 0.2),
            Tiny::Dig(1, 0.6),
            Tiny::Dig(2, 0.9),
            Tiny::Push(0.5),
            Tiny::Cheer,
            Tiny::Hold(0.0),
            Tiny::Hold(0.6),
        ] {
            for f in [1, -1] {
                let mut fb = Fb::new();
                tiny(&mut fb, 40, 40, pose, f, 7, 3);
                let mut seen = std::collections::HashSet::new();
                for y in 0..crate::fb::H {
                    for x in 0..crate::fb::W {
                        let c = fb.px[(y * crate::fb::W + x) as usize];
                        if c != BLACK {
                            assert!((40 - 13..=40 + 13).contains(&x), "{pose:?} x {x}");
                            assert!((40 - 18..=40).contains(&y), "{pose:?} y {y}");
                            seen.insert(c);
                        }
                    }
                }
                for c in [VISOR, SCARF[1], SUIT[2], ARMOUR[2]] {
                    assert!(seen.contains(&c), "{pose:?} lacks colour {c}");
                }
            }
        }
    }
}
