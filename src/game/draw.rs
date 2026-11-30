//! Drawing a wall: each zone's background, the frame, the bricks of noise,
//! the guardians, ECHO's signal and NIRUX holding the shield, power-up
//! icons, shots, the darkness with the visor's light, and the panel at
//! the side (score, the scarf, power timers, the weapon's meter and
//! ECHO's signal line).
use super::boss::{Boss, FORK_R};
use super::common::hash;
use super::sim::{self, Pw, ShotK, State, World, K, T};
use super::walls::{self, BossK, COLS, ROWS};
use crate::fb::{text_w, Fb, H, W};
use crate::palette::*;

/// The panel at the right.
pub const PANEL_X: i32 = 254;

/// A noise colour: base, light, dark.
pub fn noise_colours(col: u8) -> (u8, u8, u8) {
    match col {
        0 => (RED, LRED, BROWN),
        1 => (CYAN, WHITE, LBLUE),
        2 => (PURPLE, LRED, BLUE),
        3 => (GREEN, LGREEN, DGREY),
        4 => (BLUE, LBLUE, BLACK),
        5 => (YELLOW, WHITE, ORANGE),
        6 => (ORANGE, YELLOW, BROWN),
        7 => (GREY, LGREY, DGREY),
        _ => (RED, LRED, BLACK),
    }
}

/// A 7x7 glyph for each power-up.
pub fn glyph(pw: Pw) -> [&'static str; 7] {
    match pw {
        Pw::Fork => [
            "#..#..#", ".#.#.#.", "..###..", "...#...", "...#...", "...#...", "...#...",
        ],
        Pw::Hold => [
            "...#...", ".......", "#.....#", "#.....#", "#.....#", ".#...#.", "..###..",
        ],
        Pw::Wide => [
            ".......", ".#...#.", "##...##", "#######", "##...##", ".#...#.", ".......",
        ],
        Pw::Slow => [
            "..###..", ".#...#.", "#..#..#", "#..##.#", "#.....#", ".#...#.", "..###..",
        ],
        Pw::Pierce => [
            "...#...", "..###..", ".#.#.#.", "#######", "...#...", "...#...", "...#...",
        ],
        Pw::Heavy => [
            "..###..", ".#####.", "#######", "#######", "#######", ".#####.", "..###..",
        ],
        Pw::Magnet => [
            "##...##", "##...##", "##...##", "##...##", ".#...#.", ".##.##.", "..###..",
        ],
        Pw::Net => [
            ".......", "...#...", "..#.#..", ".......", "#.#.#.#", "#######", ".......",
        ],
        Pw::Scarf => [
            ".......", "##.....", ".###...", "...###.", ".....##", "...###.", "..##...",
        ],
        Pw::Shrink => [
            ".......", "##...##", ".##.##.", "..###..", ".##.##.", "##...##", ".......",
        ],
        Pw::Reverse => [
            "..#....", ".######", "..#....", "....#..", "######.", "....#..", ".......",
        ],
        Pw::Fast => [
            "....##.", "...##..", "..##...", ".#####.", "...##..", "..##...", ".##....",
        ],
        Pw::Fog => [
            ".......", "..##...", ".####.#", "#######", "#######", ".#.#.#.", "#.#.#.#",
        ],
        Pw::Beam => [
            ".#...#.", ".#...#.", ".#...#.", ".#...#.", ".......", "#######", "#######",
        ],
        Pw::Pulse => [
            "..###..", ".#...#.", "#..#..#", "#.###.#", "#..#..#", ".#...#.", "..###..",
        ],
        Pw::Homing => [
            "....###", ".....##", "....#.#", "...#...", "..#....", ".#.....", "#......",
        ],
        Pw::Scythe => [
            ".####..", "#....#.", "......#", ".....#.", "....#..", "...#...", "..#....",
        ],
    }
}

/// The colours of an icon: rim, fill, glyph.
pub fn icon_colours(pw: Pw) -> (u8, u8, u8) {
    if pw.daemon() {
        (LRED, BLACK, LRED)
    } else if pw.weapon() {
        (YELLOW, BROWN, WHITE)
    } else if pw == Pw::Scarf {
        (LGREEN, BLACK, LRED)
    } else {
        (LGREEN, BLACK, WHITE)
    }
}

pub fn draw_glyph(fb: &mut Fb, x: i32, y: i32, pw: Pw, c: u8) {
    for (r, row) in glyph(pw).iter().enumerate() {
        for (k, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                fb.set(x + k as i32, y + r as i32, c);
            }
        }
    }
}

/// A falling power-up: the Core's diamond with a glyph in it; daemons
/// have horns.
pub fn icon(fb: &mut Fb, cx: i32, cy: i32, pw: Pw, t: u32) {
    let (rim, fill, gc) = icon_colours(pw);
    let blink = t % 16 < 8;
    for dy in -7..=7i32 {
        let w = 7 - dy.abs();
        fb.hline(cx - w, cx + w, cy + dy, fill);
        fb.set(cx - w, cy + dy, rim);
        fb.set(cx + w, cy + dy, rim);
    }
    fb.set(cx, cy - 7, if blink { WHITE } else { rim });
    if pw.daemon() {
        fb.set(cx - 4, cy - 6, LRED);
        fb.set(cx - 5, cy - 7, LRED);
        fb.set(cx + 4, cy - 6, LRED);
        fb.set(cx + 5, cy - 7, LRED);
    }
    draw_glyph(fb, cx - 3, cy - 3, pw, gc);
}

fn zone_bg(fb: &mut Fb, w: &World, t: u32) {
    let (x0, x1, y0, y1) = (sim::FX0 as i32, sim::FX1 as i32 - 1, sim::FY0 as i32, H - 1);
    fb.rect(x0, y0, x1 - x0 + 1, y1 - y0 + 1, BLACK);
    match w.zone {
        0 => {
            // Stars over the rim, drifting slowly.
            for i in 0..60 {
                let h = hash(i, 3);
                let x = x0 + (h % (x1 - x0) as u32) as i32;
                let speed = 1 + (h >> 10) % 3;
                let y = y0 + ((h >> 4) as i32 + (t * speed / 8) as i32).rem_euclid(y1 - y0);
                let c = if (i as u32 + t / 12) % 13 == 0 {
                    WHITE
                } else if speed == 3 {
                    GREY
                } else {
                    DGREY
                };
                fb.set(x, y, c);
            }
            // The Firewall's glow at the bottom.
            for y in 192..H {
                for x in x0..=x1 {
                    if (x + y + (t / 6) as i32) % 4 == 0 {
                        fb.set(x, y, BLUE);
                    }
                }
            }
        }
        1 => {
            // Dunes on the horizon and sand in the wind.
            for x in x0..=x1 {
                let fx = x as f32;
                let top = 150.0 + (fx * 0.03).sin() * 10.0 + (fx * 0.011 + 1.0).sin() * 8.0;
                for y in top as i32..=y1 {
                    if (x + y) % 2 == 0 || y > top as i32 + 16 {
                        fb.set(x, y, BROWN);
                    }
                }
                let top2 = 166.0 + (fx * 0.05 + 2.0).sin() * 6.0;
                for y in top2 as i32..=y1 {
                    if (x + y) % 3 == 0 {
                        fb.set(x, y, ORANGE);
                    }
                }
            }
            let wind = w.wind_now();
            for i in 0..40 {
                let h = hash(i, 9);
                let span = (x1 - x0) as f32;
                let x = x0 as f32
                    + ((h % 1000) as f32 * 0.24 + t as f32 * (0.4 + wind * 3.0)).rem_euclid(span);
                let y = y0 + (h >> 8) as i32 % (y1 - y0);
                let c = if i % 3 == 0 { YELLOW } else { ORANGE };
                fb.set(x as i32, y, c);
                if wind.abs() > 0.4 {
                    fb.set(x as i32 - wind.signum() as i32, y, BROWN);
                }
            }
        }
        2 => {
            // Arches of the Undercroft and their candles.
            for k in 0..5 {
                let cx = x0 + 24 + k * 48;
                for a in 0..40 {
                    let ang = std::f32::consts::PI * a as f32 / 39.0;
                    let x = cx + (ang.cos() * 20.0) as i32;
                    let y = 110 - (ang.sin() * 30.0) as i32;
                    fb.set(x, y, DGREY);
                }
                fb.line(cx - 20, 110, cx - 20, 196, DGREY);
                fb.line(cx + 20, 110, cx + 20, 196, DGREY);
                let f = hash(k, (t / 5) as i32) % 3;
                fb.set(cx, 186 - f as i32, YELLOW);
                fb.set(cx, 187, ORANGE);
                fb.rect(cx - 1, 188, 3, 6, LGREY);
            }
        }
        3 => {
            // The memory banks: rows of cells, bits running down the lines.
            for y in (y0 + 6..y1).step_by(12) {
                for x in (x0 + 6..x1).step_by(12) {
                    fb.set(x, y, DGREY);
                }
            }
            for i in 0..12 {
                let x = x0 + 6 + (hash(i, 5) % 20) as i32 * 12;
                let y = y0 + ((t as i32 * (1 + i % 3)) / 2 + i * 40).rem_euclid(y1 - y0);
                fb.set(x, y, GREEN);
                fb.set(x, y - 1, DGREY);
            }
        }
        _ => {
            // The Edge: the noise itself, tearing.
            let n = 90;
            for i in 0..n {
                let h = hash(i, (t / 3) as i32);
                let x = x0 + (h % (x1 - x0) as u32) as i32;
                let y = y0 + ((h >> 9) % (y1 - y0) as u32) as i32;
                let c = [RED, BROWN, DGREY][(h >> 20) as usize % 3];
                fb.set(x, y, c);
            }
            if t % 90 < 3 {
                let y = y0 + (hash(t as i32, 1) % 180) as i32;
                fb.hline(x0, x1, y, RED);
            }
        }
    }
}

fn frame(fb: &mut Fb, w: &World, t: u32) {
    let f = walls::ZONES[w.zone].frame;
    let (x0, x1) = (sim::FX0 as i32, sim::FX1 as i32);
    let top = sim::FY0 as i32;
    fb.rect(x0 - 4, top - 4, x1 - x0 + 8, 4, f[1]);
    fb.hline(x0 - 4, x1 + 3, top - 4, f[2]);
    fb.hline(x0 - 4, x1 + 3, top - 1, f[0]);
    for (x, side) in [(x0 - 4, 0), (x1, 1)] {
        fb.rect(x, top, 4, H - top, f[1]);
        fb.set(x, top, f[2]);
        for y in top..H {
            fb.set(x + if side == 0 { 0 } else { 3 }, y, f[0]);
            fb.set(x + if side == 0 { 3 } else { 0 }, y, f[2]);
        }
        // Rivets.
        for y in (top + 6..H).step_by(16) {
            fb.set(
                x + 1 + side,
                y,
                if (y + t as i32 / 4) % 64 == 6 {
                    WHITE
                } else {
                    f[2]
                },
            );
        }
    }
}

/// One brick at its place.
pub fn brick(fb: &mut Fb, c: &sim::Cell, x: i32, y: i32, t: u32, r: usize, col: usize) {
    if c.k == K::Empty {
        return;
    }
    let flash = c.flash > 3;
    let h = hash(col as i32 * 31 + r as i32, (t / 7) as i32);
    let bevel = |fb: &mut Fb, base: u8, light: u8, dark: u8| {
        fb.rect(x, y, 15, 7, base);
        fb.hline(x, x + 14, y, light);
        fb.set(x, y + 1, light);
        fb.hline(x + 1, x + 14, y + 6, dark);
        fb.set(x + 14, y + 5, dark);
    };
    match c.k {
        K::Noise => {
            let (b, l, d) = noise_colours(c.col);
            if c.col == 8 {
                // Regrown static: raw noise.
                fb.rect(x, y, 15, 7, BLACK);
                for k in 0..30 {
                    let hh = hash(k + x * 7, y + (t / 3) as i32);
                    let (px, py) = ((hh % 15) as i32, ((hh >> 5) % 7) as i32);
                    fb.set(x + px, y + py, if hh & 0x100 != 0 { LRED } else { RED });
                }
                fb.hline(x, x + 14, y, RED);
            } else {
                bevel(fb, b, l, d);
                // The noise in it shimmers.
                for k in 0..3 {
                    let hh = h >> (k * 7);
                    fb.set(
                        x + 2 + (hh % 11) as i32,
                        y + 2 + ((hh >> 4) % 3) as i32,
                        if k == 0 { l } else { d },
                    );
                }
            }
            if c.drop > 0 {
                let cc = if c.drop == 2 { WHITE } else { LGREEN };
                fb.rect(x + 6, y + 2, 3, 3, if t % 20 < 10 { cc } else { d });
            }
        }
        K::Hard => {
            bevel(fb, GREY, WHITE, DGREY);
            fb.rect(x + 2, y + 2, 11, 3, LGREY);
            // Cracks for the damage it took.
            let cracks = 3 - c.hp.min(3);
            if cracks >= 1 {
                fb.line(x + 4, y + 1, x + 6, y + 5, DGREY);
            }
            if cracks >= 2 {
                fb.line(x + 10, y + 1, x + 8, y + 4, DGREY);
                fb.line(x + 8, y + 4, x + 11, y + 6, DGREY);
            }
            if c.hp >= 3 {
                fb.set(x + 2, y + 2, WHITE);
                fb.set(x + 12, y + 4, WHITE);
            }
        }
        K::Wall => {
            // A stone of the Firewall: dark steel with its flame line.
            bevel(fb, DGREY, GREY, BLACK);
            let f = if (t / 4 + col as u32) % 3 == 0 {
                YELLOW
            } else {
                ORANGE
            };
            fb.hline(x + 3, x + 11, y + 3, BROWN);
            fb.set(x + 3 + ((t / 3 + col as u32 * 5) % 9) as i32, y + 3, f);
            fb.set(x + 2, y + 2, LGREY);
            fb.set(x + 12, y + 2, LGREY);
        }
        K::Seed => {
            fb.rect(x, y, 15, 7, BLACK);
            let pulse = (t / 6) % 4;
            fb.disc(x + 7, y + 3, 2 + (pulse == 0) as i32, RED);
            fb.set(x + 7, y + 3, if pulse < 2 { WHITE } else { LRED });
            for (dx, dy) in [
                (-5, -2),
                (5, -2),
                (-5, 2),
                (5, 2),
                (0, -3),
                (0, 3),
                (-7, 0),
                (7, 0),
            ] {
                fb.set(
                    x + 7 + dx,
                    y + 3 + dy,
                    if (t / 4) % 2 == 0 { LRED } else { RED },
                );
            }
            fb.frame(x, y, 15, 7, BROWN);
        }
        K::Fork => {
            bevel(fb, PURPLE, LRED, BLUE);
            fb.set(x + 5, y + 1, WHITE);
            fb.set(x + 9, y + 1, WHITE);
            fb.set(x + 6, y + 2, WHITE);
            fb.set(x + 8, y + 2, WHITE);
            fb.line(x + 7, y + 3, x + 7, y + 5, WHITE);
        }
        K::Half => {
            for (bit, dx) in [(1u8, 0), (2u8, 8)] {
                if c.halves & bit != 0 {
                    fb.rect(x + dx, y + 1, 7, 5, PURPLE);
                    fb.hline(x + dx, x + dx + 6, y + 1, LRED);
                    fb.hline(x + dx, x + dx + 6, y + 5, BLUE);
                }
            }
        }
        K::Bomb => {
            for k in 0..15 {
                let cc = if (k + (t / 8) as i32) % 4 < 2 {
                    YELLOW
                } else {
                    BLACK
                };
                fb.line(x + k, y, x + k, y + 6, cc);
            }
            fb.frame(x, y, 15, 7, ORANGE);
            fb.set(x + 7, y - 1, if t % 6 < 3 { WHITE } else { YELLOW });
        }
        K::Mirror => {
            bevel(fb, LGREY, WHITE, GREY);
            let s = ((t / 3) % 30) as i32 - 8;
            for k in 0..7 {
                let px = x + s + k;
                if (x..x + 15).contains(&px) {
                    fb.set(px, y + 6 - k, WHITE);
                }
            }
            fb.hline(x + 2, x + 12, y + 3, CYAN);
            if c.hp < 2 {
                fb.line(x + 3, y + 1, x + 9, y + 5, GREY);
            }
        }
        K::DeflA | K::DeflB => {
            bevel(fb, DGREY, GREY, BLACK);
            if c.k == K::DeflA {
                fb.line(x + 1, y + 6, x + 13, y, WHITE);
                fb.line(x + 2, y + 6, x + 14, y, LGREY);
            } else {
                fb.line(x + 1, y, x + 13, y + 6, WHITE);
                fb.line(x + 2, y, x + 14, y + 6, LGREY);
            }
        }
        K::Bits => {
            bevel(fb, GREEN, LGREEN, DGREY);
            for k in 0..3 {
                let on = (t / 10 + k as u32) % 3 != 0;
                fb.rect(x + 3 + k * 4, y + 3, 2, 2, if on { WHITE } else { LGREEN });
            }
        }
        K::Lock => {
            bevel(fb, DGREY, GREY, BLACK);
            fb.frame(x + 1, y + 1, 13, 5, BROWN);
            fb.disc(x + 7, y + 3, 1, YELLOW);
            fb.set(x + 7, y + 5, YELLOW);
            if c.hp < 2 {
                fb.line(x + 2, y + 2, x + 5, y + 5, GREY);
            }
        }
        K::Portal => {
            let (a, b) = if c.col == 0 {
                (CYAN, LBLUE)
            } else {
                (PURPLE, LRED)
            };
            fb.rect(x + 1, y + 1, 13, 5, BLACK);
            for k in 0..12 {
                let ang = k as f32 / 12.0 * std::f32::consts::TAU + t as f32 * 0.12;
                let px = x + 7 + (ang.cos() * 6.0).round() as i32;
                let py = y + 3 + (ang.sin() * 3.0).round() as i32;
                fb.set(
                    px,
                    py,
                    if k % 3 == 0 {
                        WHITE
                    } else if k % 2 == 0 {
                        a
                    } else {
                        b
                    },
                );
            }
            fb.set(x + 7, y + 3, a);
        }
        K::Bell => {
            bevel(fb, BROWN, ORANGE, BLACK);
            let sw = ((t as f32 * 0.15).sin() * 1.5).round() as i32;
            fb.rect(x + 5 + sw, y + 1, 5, 2, YELLOW);
            fb.rect(x + 4 + sw, y + 3, 7, 2, YELLOW);
            fb.set(x + 7 + sw, y + 5, WHITE);
            fb.set(x + 5 + sw, y + 1, WHITE);
        }
        K::Glass => {
            fb.frame(x, y, 15, 7, LBLUE);
            let s = ((t / 4 + col as u32 * 3) % 20) as i32;
            if s < 7 {
                fb.set(x + 3 + s, y + 5 - s.min(4), WHITE);
                fb.set(x + 4 + s, y + 5 - s.min(4), CYAN);
            }
            fb.set(x + 2, y + 2, CYAN);
        }
        K::Lamp => {
            bevel(fb, YELLOW, WHITE, ORANGE);
            fb.rect(x + 5, y + 2, 5, 3, if t % 30 < 26 { WHITE } else { YELLOW });
        }
        K::Empty => {}
    }
    if flash {
        fb.rect(x, y, 15, 7, WHITE);
    }
    if c.grow < 40 && c.k == K::Noise {
        // Growing in: dithered away the first frames.
        for py in 0..7 {
            for px in 0..15 {
                if ((px + py) as u8 + c.grow / 8) % 3 != 0 {
                    fb.set(x + px, y + py, BLACK);
                }
            }
        }
    }
}

fn bricks(fb: &mut Fb, w: &World, t: u32) {
    for r in 0..ROWS {
        for c in 0..COLS {
            let cell = &w.cells[r][c];
            if cell.k == K::Empty {
                continue;
            }
            let (x, y, _, _) = w.cell_rect(r, c);
            brick(fb, cell, x.round() as i32, y.round() as i32, t, r, c);
        }
    }
}

fn boss(fb: &mut Fb, b: &Boss, t: u32) {
    let flash = b.flash > 4;
    let col = |c: u8| if flash { WHITE } else { c };
    match b.k {
        BossK::Breacher => {
            let (x, y) = (b.x as i32, b.y as i32);
            // The hull: a ram of dark iron, studs and a red visor slit.
            fb.rect(x - 30, y - 12, 60, 18, col(DGREY));
            fb.hline(x - 30, x + 29, y - 12, col(GREY));
            fb.hline(x - 30, x + 29, y + 5, col(BLACK));
            for k in 0..6 {
                fb.set(x - 25 + k * 10, y - 9, col(LGREY));
            }
            fb.rect(x - 34, y - 6, 4, 8, col(GREY));
            fb.rect(x + 30, y - 6, 4, 8, col(GREY));
            let eye = ((t / 3) % 40) as i32;
            fb.hline(x - 20, x + 19, y - 3, col(BROWN));
            fb.hline(x - 20 + eye, x - 16 + eye, y - 3, col(LRED));
            // The core underneath.
            let glow = if b.inv > 0 {
                WHITE
            } else if t % 20 < 10 {
                YELLOW
            } else {
                ORANGE
            };
            fb.rect(x - 9, y + 6, 18, 6, col(BROWN));
            fb.rect(x - 7, y + 7, 14, 4, col(glow));
            fb.rect(x - 3, y + 8, 6, 2, WHITE);
            // Drills at the front.
            for k in 0..3 {
                let dx = -20 + k * 20;
                let spin = ((t / 2) % 3) as i32;
                fb.line(x + dx - 3, y - 12, x + dx, y - 17 - spin, col(LGREY));
                fb.line(x + dx + 3, y - 12, x + dx, y - 17 - spin, col(GREY));
            }
        }
        BossK::Sandglass => {
            let (x, y) = (b.x as i32, b.y as i32);
            let lit_top = b.flip == 0 && b.open;
            let lit_bot = b.flip == 0 && !b.open;
            let shake = if b.flip > 0 {
                ((t / 2) % 3) as i32 - 1
            } else {
                0
            };
            let x = x + shake;
            fb.rect(x - 16, y - 28, 32, 3, col(BROWN));
            fb.rect(x - 16, y + 25, 32, 3, col(BROWN));
            for (top, lit) in [(true, lit_top), (false, lit_bot)] {
                for k in 0..18 {
                    let yy = if top { y - 25 + k } else { y + 8 + k };
                    let narrow = if top { k } else { 17 - k };
                    let half = 14 - narrow * 10 / 17;
                    fb.hline(x - half, x + half, yy, col(if lit { LBLUE } else { BLUE }));
                    fb.set(x - half, yy, col(CYAN));
                    fb.set(x + half, yy, col(CYAN));
                    // The sand, falling to the lower bulb.
                    let sand_top = if top {
                        18 - b.hp * 14 / b.max.max(1)
                    } else {
                        18
                    };
                    if (top && k >= sand_top)
                        || (!top && k >= 18 - (b.max - b.hp) * 14 / b.max.max(1))
                    {
                        fb.hline(
                            x - half + 1,
                            x + half - 1,
                            yy,
                            col(if lit { YELLOW } else { ORANGE }),
                        );
                    }
                }
                if lit && t % 16 < 8 {
                    let yy = if top { y - 18 } else { y + 16 };
                    fb.circle(x, yy, 11, WHITE);
                }
            }
            fb.rect(x - 4, y - 8, 8, 16, col(LBLUE));
            fb.line(x, y - 8, x, y + 8, if t % 4 < 2 { YELLOW } else { ORANGE });
            for s in [-1, 1] {
                fb.line(x + s * 17, y - 27, x + s * 17, y + 27, col(BROWN));
            }
        }
        BossK::BellDaemon => {
            let (bx, by) = b.bell_pos();
            let (bx, by) = (bx as i32, by as i32);
            fb.line(128, 12, bx, by - 14, GREY);
            fb.line(129, 12, bx + 1, by - 14, DGREY);
            // The bell.
            for k in 0..22 {
                let half = 8 + k * 8 / 21;
                let yy = by - 14 + k;
                fb.hline(
                    bx - half,
                    bx + half,
                    yy,
                    col(if k < 3 { YELLOW } else { ORANGE }),
                );
                fb.set(bx - half, yy, col(YELLOW));
                fb.set(bx + half, yy, col(BROWN));
            }
            fb.hline(bx - 16, bx + 16, by + 7, col(BROWN));
            // A daemon's face on it.
            fb.set(bx - 4, by - 6, LRED);
            fb.set(bx + 4, by - 6, LRED);
            fb.hline(bx - 3, bx + 3, by, BROWN);
            fb.set(bx - 7, by - 15, RED);
            fb.set(bx + 7, by - 15, RED);
            fb.set(bx - 8, by - 16, RED);
            fb.set(bx + 8, by - 16, RED);
            // The clapper: the weak point.
            let glow = if b.inv > 0 {
                WHITE
            } else if t % 20 < 10 {
                LGREY
            } else {
                YELLOW
            };
            fb.rect(bx - 5, by + 8, 10, 6, col(glow));
            fb.frame(bx - 5, by + 8, 10, 6, BROWN);
        }
        BossK::Forkbomb => {
            for bd in &b.bodies {
                let r = FORK_R[bd.gen as usize] as i32;
                let (x, y) = (bd.x as i32, bd.y as i32);
                fb.disc(x, y, r, col(PURPLE));
                fb.circle(x, y, r, col(LRED));
                fb.disc(x - r / 3, y - r / 3, r / 3, col(LRED));
                // A fork mark and a fuse.
                fb.line(x, y + r / 2, x, y - 1, WHITE);
                fb.line(x, y - 1, x - r / 3, y - r / 2, WHITE);
                fb.line(x, y - 1, x + r / 3, y - r / 2, WHITE);
                fb.set(x, y - r - 1, if t % 6 < 3 { YELLOW } else { WHITE });
                let hp = bd.hp.max(0);
                for k in 0..hp.min(18) {
                    fb.set(x - 9 + k, y + r + 3, LGREEN);
                }
            }
        }
        BossK::Static => {
            let (x0, x1) = (sim::FX0 as i32, sim::FX1 as i32 - 1);
            let y0 = sim::FY0 as i32;
            let y1 = y0 + b.band as i32;
            for y in y0..y1 {
                for x in x0..=x1 {
                    let h = hash(x, y + (t as i32) * 7);
                    let c = match h % 7 {
                        0 => LRED,
                        1 | 2 => RED,
                        3 => BROWN,
                        4 => {
                            if y > y1 - 4 {
                                RED
                            } else {
                                BLACK
                            }
                        }
                        _ => BLACK,
                    };
                    fb.set(x, y, if flash && h % 3 == 0 { WHITE } else { c });
                }
            }
            // Its edge drips.
            for x in (x0..=x1).step_by(3) {
                let d = (hash(x, (t / 4) as i32) % 5) as i32;
                fb.line(x, y1, x, y1 + d, RED);
            }
            // The eye.
            let (ex, ey) = (b.x as i32, y1 + 6);
            fb.disc(ex, ey, 9, BLACK);
            if b.open {
                fb.disc(ex, ey, 7, if b.inv > 0 { WHITE } else { LRED });
                fb.disc(ex, ey, 4, RED);
                fb.disc(ex, ey, 2, if t % 30 < 26 { BLACK } else { WHITE });
            } else {
                fb.hline(ex - 8, ex + 8, ey, RED);
                fb.hline(ex - 6, ex + 6, ey + 1, BROWN);
            }
            // Beams: a flicker as a warning, then the burn.
            for &(bx, warn, fire) in &b.beams {
                let bx = bx as i32;
                if warn > 0 {
                    if t % 6 < 3 {
                        for y in (y1..sim::SHIELD_Y as i32).step_by(4) {
                            fb.set(bx, y, LRED);
                        }
                    }
                } else if fire > 0 {
                    for dx in -3i32..=3 {
                        let c = match dx.abs() {
                            0 => WHITE,
                            1 => YELLOW,
                            2 => LRED,
                            _ => RED,
                        };
                        fb.line(bx + dx, y1, bx + dx, H - 1, c);
                    }
                }
            }
        }
    }
}

/// The shield's beam and NIRUX holding it.
fn shield(fb: &mut Fb, w: &World, lives: i32, t: u32) {
    let sx = w.shield_x.round() as i32;
    let hw = w.half_w() as i32;
    let y = sim::SHIELD_Y as i32;
    let stunned = w.stun > 0;
    let face = if w.shield_vx < -0.3 { -1 } else { 1 };
    let ph = (t as f32 * 0.08 * (1.0 + w.shield_vx.abs())).fract();
    let scarf = lives.clamp(0, 3) as u8;
    if !(stunned && t % 4 < 2) {
        crate::hero::tiny(fb, sx, y + 17, crate::hero::Tiny::Hold(ph), face, t, scarf);
    }
    let (a, b, c) = if stunned {
        if t % 4 < 2 {
            (GREY, WHITE, DGREY)
        } else {
            (DGREY, GREY, BLACK)
        }
    } else if w.timer(T::Shrink) > 0 {
        (LRED, WHITE, RED)
    } else {
        (LGREEN, WHITE, GREEN)
    };
    fb.hline(sx - hw, sx + hw, y, a);
    fb.hline(sx - hw, sx + hw, y + 1, b);
    fb.hline(sx - hw, sx + hw, y + 2, c);
    // Light runs along the beam from the middle.
    let run = ((t * 2) % (hw as u32 + 1).max(1)) as i32;
    fb.set(sx - run, y + 1, if stunned { GREY } else { LGREEN });
    fb.set(sx + run, y + 1, if stunned { GREY } else { LGREEN });
    for e in [sx - hw, sx + hw] {
        fb.rect(e - 1, y - 1, 3, 5, if stunned { GREY } else { WHITE });
    }
    if w.timer(T::Hold) > 0 {
        for k in (-hw + 3..hw - 2).step_by(5) {
            fb.set(sx + k, y - 1, if (t / 4) % 2 == 0 { LGREEN } else { GREEN });
        }
    }
    if let Some(wp) = w.weapon {
        let c = match wp {
            Pw::Beam => LGREEN,
            Pw::Pulse => CYAN,
            Pw::Homing => YELLOW,
            _ => LGREY,
        };
        fb.rect(sx - hw + 2, y - 3, 2, 3, c);
        fb.rect(sx + hw - 3, y - 3, 2, 3, c);
        if wp == Pw::Pulse && w.charge > 0 {
            let r = (w.charge as i32 / 10).min(5);
            fb.circle(
                sx,
                y - 5,
                r,
                if w.charge >= 40 && t % 4 < 2 {
                    WHITE
                } else {
                    CYAN
                },
            );
        }
    }
}

fn balls(fb: &mut Fb, w: &World, t: u32) {
    let heavy = w.timer(T::Heavy) > 0;
    let pierce = w.timer(T::Pierce) > 0;
    for b in &w.balls {
        // Waiting on the shield: a dotted line shows where it will go.
        if let Some((dx, dy)) = w.launch_dir(b) {
            for k in 2..9 {
                let d = k as f32 * 4.0 + (t % 8) as f32 * 0.5;
                let (x, y) = (b.x + dx * d, b.y + dy * d);
                fb.set(
                    x.round() as i32,
                    y.round() as i32,
                    if k % 2 == 0 { LGREEN } else { GREEN },
                );
            }
        }
        for (k, &(px, py)) in b.trail.iter().enumerate().skip(1) {
            let c = if k < 3 { GREEN } else { DGREY };
            fb.set(px.round() as i32, py.round() as i32, c);
        }
        let (x, y) = (b.x.round() as i32, b.y.round() as i32);
        let (core, halo) = if pierce {
            (WHITE, CYAN)
        } else {
            (WHITE, LGREEN)
        };
        if heavy {
            fb.disc(x, y, 3, halo);
            fb.circle(x, y, 3, GREEN);
            fb.disc(x, y, 1, core);
        } else {
            fb.disc(x, y, 2, halo);
            fb.set(x, y, core);
            fb.set(x - 1, y - 1, core);
        }
        if t % 8 < 4 {
            fb.set(x, y - 3 - heavy as i32, GREEN);
        }
    }
}

fn shots(fb: &mut Fb, w: &World, t: u32) {
    for s in &w.shots {
        let (x, y) = (s.x.round() as i32, s.y.round() as i32);
        match s.k {
            ShotK::Beam => {
                fb.line(x, y, x, y + 4, LGREEN);
                fb.set(x, y, WHITE);
            }
            ShotK::Pulse => fb.disc(x, y, 2, CYAN),
            ShotK::BigPulse => {
                fb.disc(x, y, 5, CYAN);
                fb.disc(x, y, 3, WHITE);
                fb.circle(x, y, 6 + (t % 3) as i32, LBLUE);
            }
            ShotK::Homing => {
                fb.set(x, y, YELLOW);
                fb.set(x + 1, y, WHITE);
                fb.set(x, y + 1, ORANGE);
            }
            ShotK::Scythe => {
                // A grey crescent, turning.
                let a0 = t as f32 * 0.4;
                for k in 0..14 {
                    let a = a0 + k as f32 * 0.22;
                    let (px, py) = (x + (a.cos() * 7.0) as i32, y + (a.sin() * 7.0) as i32);
                    fb.set(px, py, if k < 4 { WHITE } else { LGREY });
                    let (qx, qy) = (x + (a.cos() * 5.0) as i32, y + (a.sin() * 5.0) as i32);
                    fb.set(qx, qy, GREY);
                }
            }
        }
    }
    for b in &w.bolts {
        let (x, y) = (b.x.round() as i32, b.y.round() as i32);
        match b.k {
            1 => {
                fb.line(x - 1, y - 2, x + 1, y + 2, LBLUE);
                fb.set(x, y, WHITE);
            }
            2 => {
                fb.disc(x, y, 2, PURPLE);
                fb.set(x, y, LRED);
            }
            _ => {
                for k in 0..6 {
                    let h = hash(x + k, y + t as i32);
                    fb.set(
                        x - 1 + (h % 3) as i32,
                        y - 3 + k,
                        if h & 8 != 0 { LRED } else { RED },
                    );
                }
            }
        }
    }
    for m in &w.minions {
        let (x, y) = (m.x.round() as i32, m.y.round() as i32);
        let flap = (m.t / 6) % 2 == 0;
        fb.disc(x, y, 3, RED);
        fb.set(x - 1, y - 1, YELLOW);
        fb.set(x + 1, y - 1, YELLOW);
        fb.set(x - 2, y - 4, RED);
        fb.set(x + 2, y - 4, RED);
        let wy = if flap { y - 2 } else { y + 1 };
        fb.line(x - 3, y, x - 6, wy, BROWN);
        fb.line(x + 3, y, x + 6, wy, BROWN);
    }
}

/// Only what has light shows in the dark: the signals, the visor's cone
/// above the shield and the lamps.
fn darkness(fb: &mut Fb, w: &World) {
    let mut lights: Vec<(f32, f32, f32)> = w
        .balls
        .iter()
        .map(|b| (b.x, b.y, if w.timer(T::Heavy) > 0 { 34.0 } else { 28.0 }))
        .collect();
    for r in 0..ROWS {
        for c in 0..COLS {
            if w.cells[r][c].k == K::Lamp {
                let (x, y, _, _) = w.cell_rect(r, c);
                lights.push((x + 8.0, y + 4.0, 24.0));
            }
        }
    }
    let sx = w.shield_x;
    let (x0, x1) = (sim::FX0 as i32, sim::FX1 as i32);
    for y in sim::FY0 as i32..sim::SHIELD_Y as i32 {
        let up = sim::SHIELD_Y - y as f32;
        let cone = if up < 80.0 { 10.0 + up * 0.45 } else { -1.0 };
        for x in x0..x1 {
            let fx = x as f32;
            if (fx - sx).abs() < cone {
                continue;
            }
            let mut lit = false;
            let mut edge = false;
            for &(lx, ly, r) in &lights {
                let d = (fx - lx).powi(2) + (y as f32 - ly).powi(2);
                if d < r * r {
                    lit = true;
                    break;
                }
                if d < (r + 5.0) * (r + 5.0) {
                    edge = true;
                }
            }
            if !lit && !(edge && (x + y) % 2 == 0) {
                fb.set(x, y, BLACK);
            }
        }
    }
}

/// The panel at the side.
fn panel(fb: &mut Fb, w: &World, score: u32, hi: u32, lives: i32, t: u32) {
    let x0 = PANEL_X;
    fb.rect(x0, 0, W - x0, H, BLACK);
    let f = walls::ZONES[w.zone].frame;
    fb.line(x0, 0, x0, H - 1, f[0]);
    let x = x0 + 2;
    fb.text(x, 3, "SCORE", GREY);
    fb.text(x, 12, &format!("{score:07}"), WHITE);
    fb.text(x, 24, "HI", GREY);
    fb.text(x, 33, &format!("{:07}", hi.max(score)), LGREY);
    fb.text(x, 46, &format!("ZONE {}", w.zone + 1), f[2]);
    let label = walls::label(w.stage);
    let short = if walls::is_guardian(w.stage) {
        "GUARDIAN".to_string()
    } else {
        label
    };
    fb.text(x, 55, &short, WHITE);
    // The scarf: one red piece a life.
    fb.text(x, 68, "SCARF", GREY);
    for i in 0..lives.clamp(0, 9) {
        let (px, py) = (x + (i % 5) * 12, 78 + (i / 5) * 7);
        let wave = ((t as f32 * 0.2 + i as f32).sin() * 1.2).round() as i32;
        fb.rect(px, py + wave.min(0), 9, 3, RED);
        fb.hline(px, px + 8, py + wave.min(0), LRED);
        fb.set(px + 9, py + 1 + wave, BROWN);
    }
    // Active effects with their timers.
    let mut y = 96;
    if let Some(b) = &w.boss {
        fb.text(x, y, "GUARDIAN", LRED);
        let len = b.hp.max(0) * 56 / b.max.max(1);
        fb.rect(x, y + 10, 56, 4, DGREY);
        fb.rect(x, y + 10, len, 4, if b.flash > 0 { WHITE } else { LRED });
        y += 20;
    }
    let shown: [(T, Pw, u32); 9] = [
        (T::Wide, Pw::Wide, 1200),
        (T::Slow, Pw::Slow, 720),
        (T::Pierce, Pw::Pierce, 540),
        (T::Heavy, Pw::Heavy, 900),
        (T::Magnet, Pw::Magnet, 1200),
        (T::Hold, Pw::Hold, 1200),
        (T::Shrink, Pw::Shrink, 720),
        (T::Reverse, Pw::Reverse, 420),
        (T::Fast, Pw::Fast, 540),
    ];
    let mut rows: Vec<(Pw, u32, u32)> = shown
        .iter()
        .filter(|s| w.timer(s.0) > 0)
        .map(|s| (s.1, w.timer(s.0), s.2))
        .collect();
    if w.timer(T::Fog) > 0 {
        rows.push((Pw::Fog, w.timer(T::Fog), 720));
    }
    for (pw, left, full) in rows.into_iter().take(6) {
        if y > 160 {
            break;
        }
        let (_, _, gc) = icon_colours(pw);
        let gc = if pw.daemon() { LRED } else { gc };
        draw_glyph(fb, x, y, pw, gc);
        let len = (left * 46 / full.max(1)).min(46) as i32;
        let blink = left < 120 && t % 10 < 5;
        if !blink {
            fb.rect(x + 10, y + 2, len, 3, if pw.daemon() { RED } else { GREEN });
        }
        y += 10;
    }
    if w.net {
        draw_glyph(fb, x, y, Pw::Net, LGREEN);
        fb.text(x + 10, y, "NET", GREEN);
    }
    // The weapon and its meter.
    if let Some(wp) = w.weapon {
        draw_glyph(fb, x, 168, wp, YELLOW);
        let n = wp.ammo().max(1) as i32;
        let left = w.ammo as i32;
        let pip = (46 / n).clamp(1, 6);
        for k in 0..n.min(46) {
            let c = if k < left { YELLOW } else { DGREY };
            fb.rect(x + 10 + k * pip, 170, (pip - 1).max(1), 3, c);
        }
        if wp == Pw::Pulse && w.charge > 0 {
            let l = (w.charge as i32 * 46 / 40).min(46);
            fb.rect(x + 10, 175, l, 1, if w.charge >= 40 { WHITE } else { CYAN });
        }
    }
    // ECHO's signal line: alive while she flies, flat when lost.
    let lost = matches!(w.state, State::Dying(_));
    let amp = (w.balls.len() as f32).min(4.0) * 1.5 + 1.0;
    let mut py = 0;
    for k in 0..58 {
        let v = if lost {
            0.0
        } else {
            ((k as f32 * 0.5 + t as f32 * 0.25).sin() * amp
                + (k as f32 * 1.7 + t as f32 * 0.6).sin() * 0.8)
                .round()
        };
        let yy = 189 + v as i32;
        if k > 0 {
            fb.line(x + k - 1, py, x + k, yy, if lost { LRED } else { LGREEN });
        }
        py = yy;
    }
    fb.text(
        x,
        180,
        "ECHO",
        if lost && t % 10 < 5 { LRED } else { GREEN },
    );
}

/// The whole wall.
pub fn world(fb: &mut Fb, w: &World, score: u32, hi: u32, lives: i32, t: u32, shake: (i32, i32)) {
    let _ = shake;
    zone_bg(fb, w, t);
    bricks(fb, w, t);
    if let Some(b) = &w.boss {
        boss(fb, b, t);
    }
    shots(fb, w, t);
    for b in &w.bits {
        let (x, y) = (b.x.round() as i32, b.y.round() as i32);
        fb.rect(x - 1, y - 1, 2, 2, if t % 6 < 3 { LGREEN } else { WHITE });
    }
    if w.dark() {
        darkness(fb, w);
    }
    for it in &w.items {
        icon(fb, it.x.round() as i32, it.y.round() as i32, it.pw, t);
    }
    if w.net {
        for x in (sim::FX0 as i32..sim::FX1 as i32).step_by(4) {
            fb.hline(
                x,
                x + 1,
                sim::NET_Y as i32,
                if (x / 4 + t as i32 / 6) % 2 == 0 {
                    LGREEN
                } else {
                    GREEN
                },
            );
        }
    }
    balls(fb, w, t);
    shield(fb, w, lives, t);
    frame(fb, w, t);
    panel(fb, w, score, hi, lives, t);
}

/// A message in a box over the field.
pub fn field_box(fb: &mut Fb, y: i32, lines: &[(&str, u8)]) {
    let n = lines.len() as i32;
    let wmax = lines.iter().map(|l| text_w(l.0)).max().unwrap_or(0);
    let cx = (sim::FX0 as i32 + sim::FX1 as i32) / 2;
    let (bx, bw) = (cx - wmax / 2 - 4, wmax + 8);
    fb.rect(bx, y - 3, bw, n * 10 + 4, BLACK);
    fb.frame(bx, y - 3, bw, n * 10 + 4, DGREY);
    for (i, (s, c)) in lines.iter().enumerate() {
        let x = cx - text_w(s) / 2;
        fb.text(x, y + i as i32 * 10, s, *c);
    }
}
