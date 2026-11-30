//! Drawing the screens around the walls: the title with its raster bars,
//! logo and sine scroller, the menus, the prologue, the zone briefings,
//! pause, wall clear, game over with its continue, the high scores and
//! name entry, the zone select and the ending with the credits.
use super::common::{hash, Stars};
use super::walls::{self, STAGES_PER_ZONE, WALLS_PER_ZONE, ZONES};
use super::{Game, Scr};
use crate::fb::{text_w, Fb, H, W};
use crate::palette::*;
use std::sync::OnceLock;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const SCROLL: &str = "NIRUX IV ...  THE FIREWALL ...  THE STATIC BUILDS WALLS OF NOISE AT THE \
    EDGE OF THE WORLD AND THEY CREEP IN TOWARDS THE SECTORS ...  ECHO IS THE SIGNAL, NIRUX \
    IS THE SHIELD ...  MOVE THE MOUSE TO STEER THE SHIELD, CLICK TO LET ECHO GO, RIGHT \
    CLICK FIRES A WEAPON ...  ARROWS OR A AND D, SPACE OR CTRL WORK TOO, AND GAMEPADS ...  \
    CATCH THE DIAMONDS, AVOID THE HORNED ONES ...  ESC PAUSES, F11 FULLSCREEN, M MUTES ...  \
    AN ORIGINAL GAME FOR THE NIRUX DESKTOP ...  HOLD THE LINE, NIRUX ...          ";

/// The prologue, page by page. Lines fit the screen (38 characters).
const STORY: [&[&str]; 5] = [
    &[
        "ECHO IS WHOLE AGAIN.",
        "THE STATIC FELL BACK INTO THE",
        "NOISE OUTSIDE EVERYTHING,",
        "AND THE GUARDIAN RESTED.",
    ],
    &[
        "BUT THE STATIC FILLS WHAT IS EMPTY.",
        "",
        "AT THE VERY EDGE OF THE WORLD",
        "IT BUILDS WALLS OF NOISE,",
        "AND THE WALLS CREEP INWARD.",
    ],
    &[
        "THEY CLOSE ON THE FIREWALL:",
        "THE OUTER WALL OF THE CORE'S WORLD.",
        "",
        "WE FILL WHAT IS EMPTY.",
    ],
    &[
        "ECHO: NIRUX. I CAN HELP YOU NOW.",
        "ECHO: I WILL BE YOUR SIGNAL.",
        "",
        "THE VISOR'S LIGHT DRAWS OUT",
        "INTO A SHIELD.",
    ],
    &[
        "",
        "",
        "",
        "",
        "HOLD THE LINE, NIRUX.",
        "TOGETHER, THIS TIME.",
    ],
];

pub const STORY_PAGES: usize = STORY.len();

/// How many characters a page types out.
pub fn story_page_len(p: usize) -> usize {
    STORY
        .get(p)
        .map(|l| l.iter().map(|s| s.len() + 4).sum())
        .unwrap_or(0)
}

/// Chrome: sky above the horizon line, fire below it.
const CHROME: [u8; 42] = [
    WHITE, WHITE, WHITE, LGREY, LGREY, LGREY, GREY, GREY, GREY, LGREY, LGREY, WHITE, WHITE, LGREY,
    GREY, DGREY, GREY, LGREY, WHITE, WHITE, BLACK, BROWN, RED, RED, ORANGE, ORANGE, YELLOW, YELLOW,
    ORANGE, RED, RED, RED, BROWN, BROWN, RED, LRED, LRED, RED, BROWN, BROWN, PURPLE, PURPLE,
];

/// The NIRUX logo: chrome blocks with a bevel, a drop shadow, a gentle
/// wave and a glint that sweeps across now and then.
pub fn logo(fb: &mut Fb, y0: i32, t: u32) {
    let a = crate::art::get();
    let rows = &a.logo;
    let cols = rows[0].len() as i32;
    let (bw, bh) = (4, 6);
    let x0 = (W - cols * bw) / 2;
    let filled = |r: i32, c: i32| {
        r >= 0
            && c >= 0
            && (r as usize) < rows.len()
            && (c as usize) < rows[0].len()
            && rows[r as usize].as_bytes()[c as usize] == b'#'
    };
    let glint = (t % 300) as i32 * 2 - 40;
    for pass in 0..2 {
        for r in 0..rows.len() as i32 {
            for py in 0..bh {
                let ly = r * bh + py;
                let y = y0 + ly;
                let wave = ((r as f32 * 0.7 + t as f32 * 0.05).sin() * 2.0).round() as i32;
                for c in 0..cols {
                    if !filled(r, c) {
                        continue;
                    }
                    for px in 0..bw {
                        let x = x0 + c * bw + px + wave;
                        if pass == 0 {
                            fb.rect(x - 1, y - 1, 3, 3, BLACK);
                            fb.set(x + 3, y + 3, RED);
                            continue;
                        }
                        let mut col = CHROME[(ly as usize).min(CHROME.len() - 1)];
                        let lx = c * bw + px;
                        let g = lx - ly / 2 - glint;
                        if (0..4).contains(&g) {
                            col = WHITE;
                        }
                        if (px == bw - 1 && !filled(r, c + 1))
                            || (py == bh - 1 && !filled(r + 1, c))
                        {
                            col = BROWN;
                        } else if ((px == 0 && !filled(r, c - 1)) || (py == 0 && !filled(r - 1, c)))
                            && col != BLACK
                        {
                            col = WHITE;
                        }
                        fb.set(x, y, col);
                    }
                }
            }
        }
    }
}

/// A wall of noise building up behind the title, brick by brick.
fn noise_wall(fb: &mut Fb, t: u32, y0: i32, rows: i32) {
    for r in 0..rows {
        for c in 0..21 {
            let x = c * 16 - 8 + if r % 2 == 1 { 8 } else { 0 };
            let y = y0 + r * 8;
            let h = hash(c, r);
            let born = h % 400;
            if (t + born) % 900 < 120 {
                continue;
            }
            let (b, l, d) = super::draw::noise_colours((h % 3) as u8 * 3 % 8);
            let b = if (h >> 8) % 5 == 0 { b } else { d };
            fb.rect(x, y, 15, 7, b);
            fb.hline(x, x + 14, y, if (h >> 4) % 3 == 0 { l } else { b });
        }
    }
}

/// ECHO's signal: a green pulse bouncing on a little shield.
fn signal_toy(fb: &mut Fb, t: u32, x0: i32, y0: i32, w: i32) {
    let p = (t % 120) as f32 / 120.0;
    let x = x0 + (((t as f32 * 0.9) % (2.0 * w as f32)) - w as f32).abs() as i32;
    let y = y0 + (60.0 * (2.0 * p - 1.0).powi(2)) as i32;
    fb.disc(x, y, 2, LGREEN);
    fb.set(x, y, WHITE);
    fb.hline(x - 10, x + 10, y0 + 63, LGREEN);
    fb.hline(x - 10, x + 10, y0 + 64, WHITE);
    fb.hline(x - 10, x + 10, y0 + 65, GREEN);
}

fn title(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -0.4);
        s.draw(fb, t);
    }
    noise_wall(fb, t, 0, 1);
    let ramps: [&[u8]; 3] = [&RAMP_FIRE, &RAMP_GREEN, &RAMP_FIRE];
    for (i, r) in ramps.iter().enumerate() {
        let y = 32 + ((t as f32 * 0.035 + i as f32 * 2.1).sin() * 18.0) as i32;
        raster_bar(fb, y, r);
    }
    logo(fb, 12, t);
    fb.text_center_sh(
        58,
        "THE FIREWALL",
        if t % 300 < 4 { WHITE } else { YELLOW },
        RED,
    );
    let items = [
        "START GAME".to_string(),
        "ZONE SELECT".to_string(),
        format!("DIFFICULTY  {}", g.cfg.difficulty.name()),
        "CONTROLS".to_string(),
        "OPTIONS".to_string(),
        "HIGH SCORES".to_string(),
        "THE STORY".to_string(),
        "QUIT".to_string(),
    ];
    for (i, s) in items.iter().enumerate() {
        menu_item(fb, 74 + i as i32 * 11, s, g.sel == i, t);
    }
    for (i, &c) in [RED, BLACK, LRED, BLACK, RED, RED].iter().enumerate() {
        fb.hline(0, W - 1, 173 + i as i32 * 2, c);
    }
    // NIRUX keeps watch beside the menu, ECHO bounces on the other side.
    let glow = if t % 400 < 6 { 0.5 } else { 1.0 };
    crate::hero::draw(fb, 288, 112, 10.0, t, glow);
    signal_toy(fb, t, 14, 92, 24);
    if g.veteran {
        fb.text(4, 74, "WELCOME", LGREEN);
        fb.text(4, 84, "BACK", LGREEN);
    }
    scroller(fb, 184, t);
    fb.text(W - text_w(VERSION) - 16, 164, &format!("V{VERSION}"), DGREY);
    fb.text(8, 164, &format!("HI {:07}", g.hi()), DGREY);
}

fn select(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.5, 0.0);
        s.draw(fb, t);
    }
    raster_bar(fb, 6, &RAMP_FIRE);
    fb.text_big_center(16, "ZONE SELECT", 2, WHITE, Some(RED));
    let reached = g.save.best_reached() as usize;
    for (i, z) in ZONES.iter().enumerate() {
        let y = 44 + i as i32 * 20;
        let open = i < reached;
        let sel = g.sel == i;
        if sel {
            fb.rect(14, y - 4, W - 28, 17, if open { BLUE } else { DGREY });
            fb.frame(14, y - 4, W - 28, 17, if t % 16 < 8 { LBLUE } else { CYAN });
        }
        fb.rect(20, y - 2, 13, 13, z.border);
        fb.text(23, y + 1, &format!("{}", i + 1), WHITE);
        if open {
            fb.text_sh(
                42,
                y + 1,
                z.name,
                if sel { THEME_ACCENT } else { WHITE },
                BLACK,
            );
            let first = i * walls::WALLS_PER_ZONE + 1;
            let s = format!("WALLS {}-{}", first, first + walls::WALLS_PER_ZONE - 1);
            fb.text(
                W - 20 - text_w(&s),
                y + 1,
                &s,
                if sel { CYAN } else { GREY },
            );
        } else {
            fb.text(42, y + 1, "UNDER SIEGE", DGREY);
        }
    }
    menu_item(fb, 150, "BACK", g.sel == ZONES.len(), t);
    if g.sel < ZONES.len() && g.sel >= reached {
        fb.text_center(170, "BEAT THE GUARDIAN BEFORE IT", GREY);
    } else if g.sel < ZONES.len() {
        let boss = walls::get(g.sel * STAGES_PER_ZONE + WALLS_PER_ZONE)
            .name
            .clone();
        fb.text_center(170, &format!("ITS GUARDIAN: {boss}"), LRED);
    }
    fb.text_center(
        186,
        &format!("DIFFICULTY {}", g.cfg.difficulty.name()),
        GREY,
    );
}

fn options(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 14, &RAMP_GREEN);
    fb.text_big_center(26, "OPTIONS", 2, WHITE, Some(GREEN));
    let c = &g.cfg;
    let on = |b: bool| if b { "ON" } else { "OFF" };
    let bar = |v: u8| {
        let mut s = String::new();
        for i in 0..10 {
            s.push(if i < v { '#' } else { '-' });
        }
        s
    };
    let items = [
        format!("CRT SCANLINES   {:>3}", on(c.crt)),
        format!("FULLSCREEN      {:>3}", on(c.fullscreen)),
        format!("MUSIC  {}", bar(c.music)),
        format!("EFFECTS {}", bar(c.sfx)),
        format!("ECHO            {:>3}", on(c.echo)),
        format!("MOUSE  {}", bar(c.mouse)),
        "BACK".to_string(),
    ];
    for (i, s) in items.iter().enumerate() {
        menu_item(fb, 58 + i as i32 * 15, s, g.sel == i, t);
    }
    let hint = if g.sel == 5 {
        "HOW FAR THE SHIELD MOVES WITH THE MOUSE"
    } else {
        "LEFT AND RIGHT CHANGE A SETTING"
    };
    fb.text_center(170, hint, THEME_MUTED);
    fb.text_center(182, "F11 FULLSCREEN   M MUTE", DGREY);
}

fn over(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    for i in 0..4 {
        let y = 50 + i * 22 + ((t as f32 * 0.05 + i as f32).sin() * 6.0) as i32;
        raster_bar(fb, y, &RAMP_FIRE);
    }
    static_rows(fb, t, 8, 0, H);
    fb.rect(0, 60, W, 50, BLACK);
    let k = t.min(50) as i32;
    fb.text_big_center(
        68 - (50 - k),
        "SIGNAL",
        3,
        if t % 8 < 4 { LRED } else { RED },
        Some(BROWN),
    );
    fb.text_big_center(
        68 + 26 + (50 - k),
        "LOST",
        3,
        if t % 8 < 4 { LRED } else { RED },
        Some(BROWN),
    );
    if t > 40 {
        fb.text_center_sh(128, &format!("SCORE {:07}", g.stats.score), WHITE, DGREY);
        fb.text_center(139, &walls::label(g.stage), GREY);
    }
    if t > 60 {
        let z = walls::ZONES[g.zone()].name;
        menu_item(fb, 156, &format!("CONTINUE: {z}"), g.sel == 0, t);
        menu_item(fb, 169, "GIVE UP", g.sel == 1, t);
        let left = 15u32.saturating_sub(t / 60);
        fb.text_center(184, &format!("SCORE STARTS AT ZERO   {left}"), DGREY);
    }
}

fn controls(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 4, &RAMP_GREEN);
    fb.text_big_center(14, "CONTROLS", 2, WHITE, Some(GREEN));
    pad_picture(fb, 160, 50, t);
    let rows: [(&str, &str, &str); 9] = [
        ("SHIELD", "MOUSE  ARROWS A D", "STICK D-PAD"),
        ("LET ECHO GO", "CLICK  SPACE CTRL", "A B X Y"),
        ("FIRE A WEAPON", "RIGHT  SPACE CTRL", "A B X Y"),
        ("CHARGE A PULSE", "HOLD, THEN LET GO", ""),
        ("PAUSE", "ESC P", "START"),
        ("BACK", "ESC  RIGHT CLICK", "SELECT"),
        ("MENUS", "WHEEL  CLICK", "D-PAD A"),
        ("CONFIRM", "ENTER", "START"),
        ("SCREEN", "F11, M MUTES", ""),
    ];
    fb.text(4, 74, "ACTION", GREY);
    fb.text(124, 74, "KEYS, MOUSE", GREY);
    fb.text(264, 74, "PAD", GREY);
    fb.hline(4, W - 5, 83, DGREY);
    for (i, (a, k, p)) in rows.iter().enumerate() {
        let y = 87 + i as i32 * 9;
        fb.text(4, y, a, YELLOW);
        fb.text(124, y, k, WHITE);
        fb.text(264, y, &p[..p.len().min(7)], CYAN);
    }
    let pad = match &g.pad {
        crate::pad::Status::Connected(n) => (format!("PAD: {}", printable(n, 34)), LGREEN),
        crate::pad::Status::NotReadable(_) => {
            ("PAD FOUND, NOT READABLE: CHECK PERMISSIONS".into(), LRED)
        }
        crate::pad::Status::None => ("NO GAMEPAD FOUND (PLUG ONE IN ANY TIME)".into(), GREY),
    };
    fb.text_center(170, &printable(&pad.0, 40), pad.1);
    if t % 40 < 28 {
        fb.text_center(186, "PRESS FIRE TO GO BACK", WHITE);
    }
}

/// The legend of power-ups, for the briefing of zone one: what each
/// diamond does, and the horned ones to keep away from.
fn legend(fb: &mut Fb, y: i32, t: u32) {
    use super::draw::{draw_glyph, icon_colours};
    use super::sim::ALL_PW;
    fb.text_center(y, "CATCH THE DIAMONDS ON THE SHIELD", LGREEN);
    for (i, pw) in ALL_PW.iter().enumerate() {
        let col = (i / 9) as i32;
        let row = (i % 9) as i32;
        let (x, yy) = (20 + col * 150, y + 12 + row * 8);
        let (rim, _, gc) = icon_colours(*pw);
        let c = if pw.daemon() {
            LRED
        } else if pw.weapon() {
            YELLOW
        } else {
            gc
        };
        draw_glyph(fb, x, yy, *pw, c);
        let blink = pw.daemon() && t % 30 < 15;
        fb.text(x + 12, yy, pw.name(), if blink { RED } else { rim });
    }
    fb.text(170, y + 12 + 8 * 8, "HORNS: DAEMONS", LRED);
}

/// Before a zone or a guardian: the zone's name, the walls and the
/// guardian as pips, and what ECHO, the Static or the Reaper have to say.
fn brief(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    let zone = g.zone();
    let z = &walls::ZONES[zone];
    let guardian = walls::is_guardian(g.stage);
    let ramp: &[u8] = match zone {
        0 => &RAMP_BLUE,
        1 => &RAMP_FIRE,
        2 => &RAMP_PURPLE,
        3 => &RAMP_GREEN,
        _ => &RAMP_FIRE,
    };
    for i in 0..6 {
        let y = ((t as i32 * 2 + i * 40) % 260) - 30;
        raster_bar(fb, y, ramp);
    }
    fb.rect(0, 24, W, 168, BLACK);
    fb.hline(0, W - 1, 24, z.border);
    fb.hline(0, W - 1, 191, z.border);
    let show = t.min(50) as i32;
    let head = if guardian {
        "GUARDIAN".to_string()
    } else {
        format!("ZONE {}", zone + 1)
    };
    let x = W / 2 - text_w(&head);
    let hc = if guardian && t % 16 < 8 { LRED } else { WHITE };
    fb.text_big(x - (50 - show) * 7 + 2, 30 + 2, &head, 2, z.border);
    fb.text_big(x - (50 - show) * 7, 30, &head, 2, hc);
    let def = walls::get(g.stage);
    if t > 20 {
        let name = if guardian { def.name.as_str() } else { z.name };
        fb.text_center_sh(52, name, YELLOW, ORANGE);
    }
    // The zone's walls and its guardian.
    for i in 0..STAGES_PER_ZONE {
        let stage = zone * STAGES_PER_ZONE + i;
        let x = 160 - STAGES_PER_ZONE as i32 * 10 + i as i32 * 20 + 2;
        let done = stage < g.stage;
        let cur = stage == g.stage && t % 20 < 12;
        let c = if done {
            LGREEN
        } else if cur {
            WHITE
        } else {
            DGREY
        };
        if i == WALLS_PER_ZONE {
            fb.disc(x + 6, 68, 5, if cur { LRED } else { c });
            fb.set(x + 4, 67, BLACK);
            fb.set(x + 8, 67, BLACK);
        } else {
            fb.rect(x, 65, 15, 7, c);
            fb.hline(x, x + 14, 65, if done { WHITE } else { GREY });
        }
    }
    // The voices, typed two frames a character.
    let mut lines: Vec<(&str, u8, &str)> = Vec::new();
    let zl: Vec<&str>;
    if guardian {
        for l in &def.echo {
            lines.push(("ECHO:", LGREEN, l));
        }
        for l in &def.static_says {
            lines.push(("STATIC:", LRED, l));
        }
    } else {
        zl = z.echo.to_vec();
        for l in zl {
            lines.push(("ECHO:", LGREEN, l));
        }
        for l in z.static_says {
            lines.push(("STATIC:", LRED, l));
        }
        for l in z.reaper {
            lines.push(("REAPER:", GREY, l));
        }
    }
    fb.text_center(
        76,
        &format!("SCARF {}   {}", g.stats.lives, g.diff.name()),
        GREY,
    );
    let total: usize = lines.iter().map(|l| l.2.len() + 6).sum();
    let legend_at = 40 + total as u32 * 2 + 150;
    if zone == 0 && !guardian && t > legend_at {
        legend(fb, 88, t);
    } else {
        let mut k = (t as usize).saturating_sub(40) / 2;
        let mut y = 90;
        let mut last = "";
        for (who, col, l) in &lines {
            if k == 0 {
                break;
            }
            if *who != last {
                if !last.is_empty() {
                    y += 3;
                }
                let c = if *who == "ECHO:" && t % 24 >= 16 {
                    GREEN
                } else {
                    *col
                };
                fb.text(8, y, who, c);
                last = who;
                y += 10;
            }
            let shown: String = l.chars().take(k).collect();
            fb.text(24, y, &shown, *col);
            k = k.saturating_sub(l.len() + 6);
            y += 10;
        }
    }
    if (guardian || zone == 4) && t % 90 < 30 {
        static_rows(fb, t, 3, 26, 148);
    }
    if t > 50 && t % 30 < 20 {
        let s = if guardian {
            "PRESS FIRE TO FIGHT"
        } else {
            "PRESS FIRE TO HOLD THE LINE"
        };
        fb.text_center_sh(178, s, WHITE, z.border);
    }
}

/// The prologue: the hero's portrait under a slow raster sky, the walls
/// of noise building, the story typed out page by page.
fn story(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    let p = g.page.min(STORY_PAGES - 1);
    let pt = g.page_t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, 0.3);
        s.draw(fb, t);
    }
    for i in 0..3 {
        let y = 70 + ((t as f32 * 0.02 + i as f32 * 2.1).sin() * 16.0) as i32;
        let ramp: &[u8] = if p == 1 || p == 2 {
            &RAMP_FIRE
        } else {
            &RAMP_GREEN
        };
        raster_bar(fb, y, ramp);
    }
    match p {
        1 | 2 => {
            // The walls of noise, rising.
            let rows = ((pt / 12) as i32).min(10);
            noise_wall(fb, t, 96 - rows * 8, rows);
            static_rows(fb, t, 4 + (pt / 30).min(10), 4, 96);
            crate::hero::draw(fb, 160, 30, 14.0, t, 1.0);
        }
        4 => {
            logo(fb, 14, t);
            fb.text_center_sh(60, "THE FIREWALL", YELLOW, RED);
            crate::hero::draw(fb, 160, 82, 11.0, t, 1.0);
        }
        _ => {
            let glow = if p == 0 {
                (pt as f32 / 120.0).min(1.0)
            } else {
                1.0
            };
            crate::hero::draw(fb, 160, 46, 24.0, t, glow);
        }
    }
    if p == 3 {
        signal_toy(fb, t, 40, 20, 30);
        signal_toy(fb, t + 60, 220, 20, 30);
    }
    if g.veteran && p == 0 && t % 80 < 64 {
        fb.text_center_sh(4, "WELCOME BACK, NIRUX", LGREEN, GREEN);
    }
    let lines = STORY[p];
    let mut left = pt as usize / 2;
    let y0 = 106;
    fb.rect(0, y0 - 6, W, 76, BLACK);
    fb.hline(0, W - 1, y0 - 6, DGREY);
    fb.hline(0, W - 1, y0 + 69, DGREY);
    for (i, l) in lines.iter().enumerate() {
        let n = left.min(l.len());
        let y = y0 + i as i32 * 11;
        let x = (W - text_w(l)) / 2;
        let c = if l.starts_with("ECHO:") {
            LGREEN
        } else if l.starts_with("WE FILL") {
            LRED
        } else if p == 4 {
            WHITE
        } else {
            LGREY
        };
        fb.text(x, y, &l[..n], c);
        if n < l.len() {
            if n > 0 || left > 0 {
                fb.rect(
                    x + text_w(&l[..n]),
                    y,
                    7,
                    7,
                    if t % 16 < 8 { LGREEN } else { BLACK },
                );
            }
            break;
        }
        left -= n + 4.min(left - n);
    }
    if t % 60 < 44 {
        let s = if g.story_attract {
            "PRESS FIRE"
        } else {
            "FIRE: NEXT    ESC: SKIP"
        };
        fb.text_center(188, s, DGREY);
    }
}

const DARK: [u8; 16] = [0, 12, 9, 6, 6, 9, 0, 8, 9, 0, 2, 0, 11, 5, 6, 11];

fn pause(g: &Game, fb: &mut Fb) {
    if let Some(p) = &g.play {
        p.draw(fb, &g.stats, g.hi());
    }
    fb.remap(0, 0, W, H, &DARK);
    fb.remap(0, 0, W, H, &DARK);
    raster_bar(fb, 40, &RAMP_GREY);
    fb.rect(0, 43, W, 1, WHITE);
    fb.text_big_center(50, "PAUSED", 3, WHITE, Some(BLUE));
    let items = [
        "CONTINUE",
        "RESTART WALL",
        "CONTROLS",
        "OPTIONS",
        "QUIT TO TITLE",
    ];
    for (i, s) in items.iter().enumerate() {
        menu_item(fb, 86 + i as i32 * 13, s, g.sel == i, g.t);
    }
    if g.sel == 1 {
        fb.text_center(156, "IT COSTS A PIECE OF THE SCARF", LRED);
    }
    if let Some(p) = &g.play {
        let s = format!(
            "{}  {}",
            walls::label(p.w.stage),
            walls::get(p.w.stage).name
        );
        fb.text_center(170, &printable(&s, 39), LGREY);
    }
}

fn clear(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -1.2);
        s.draw(fb, t);
    }
    for i in 0..3 {
        let y = 12 + ((t as f32 * 0.04 + i as f32 * 2.0).sin() * 8.0) as i32;
        raster_bar(fb, y, &RAMP_GREEN);
        let y = 187 + ((t as f32 * 0.05 + i as f32 * 2.0).sin() * 4.0) as i32;
        raster_bar(fb, y, &RAMP_BLUE);
    }
    // NIRUX holds the shield up, ECHO bounces on it.
    let sx = 160;
    crate::hero::tiny(
        fb,
        sx,
        172,
        crate::hero::Tiny::Hold(0.0),
        1,
        t,
        g.stats.lives.clamp(0, 3) as u8,
    );
    fb.hline(sx - 16, sx + 16, 155, LGREEN);
    fb.hline(sx - 16, sx + 16, 156, WHITE);
    fb.hline(sx - 16, sx + 16, 157, GREEN);
    let by = 152 - (((t % 50) as f32 / 25.0 - 1.0).powi(2) * -30.0 + 30.0) as i32;
    fb.disc(sx, by, 2, LGREEN);
    fb.set(sx, by, WHITE);
    fb.hline(0, W - 1, 173, DGREY);
    let guardian = walls::is_guardian(g.stage);
    fb.text_big_center(26, &walls::label(g.stage), 2, WHITE, Some(GREEN));
    fb.text_big_center(
        44,
        if guardian { "DEFEATED" } else { "DOWN" },
        3,
        if t % 12 < 6 { YELLOW } else { WHITE },
        Some(ORANGE),
    );
    fb.text_center_sh(72, &walls::get(g.stage).name, LGREEN, GREEN);
    let [wall, clean, combo] = g.tally;
    let line = |fb: &mut Fb, y: i32, a: &str, b: String, c: u8| {
        fb.text(40, y, a, LGREY);
        fb.text(W - 40 - text_w(&b), y, &b, c);
    };
    let shown = g.tally_shown;
    let mut acc = 0;
    let mut part = |v: u32| {
        let s = shown.saturating_sub(acc).min(v);
        acc += v;
        s
    };
    if t > 20 {
        let a = if guardian {
            "GUARDIAN BONUS"
        } else {
            "WALL BONUS"
        };
        line(fb, 88, a, part(wall).to_string(), YELLOW);
    }
    if t > 30 {
        let s = if clean > 0 {
            part(clean).to_string()
        } else {
            "-".to_string()
        };
        line(fb, 99, "SCARF WHOLE", s, LRED);
    }
    if t > 40 {
        line(
            fb,
            110,
            &format!("BEST COMBO {}", g.last_combo),
            part(combo).to_string(),
            CYAN,
        );
    }
    if t > 50 {
        let total = g.stats.score - (wall + clean + combo) + shown.min(wall + clean + combo);
        line(fb, 123, "SCORE", format!("{total:07}"), WHITE);
    }
    if t > 100 && t % 30 < 20 {
        fb.text_center(136, "PRESS FIRE", CYAN);
    }
}

const CREDITS: &[&str] = &[
    "NIRUX IV",
    "",
    "THE FIREWALL",
    "AN ORIGINAL GAME",
    "FOR THE NIRUX DESKTOP",
    "",
    "* STARRING *",
    "NIRUX, THE GUARDIAN",
    "ECHO, THE VOICE OF THE CORE",
    "THE REAPER",
    "AND THE STATIC",
    "",
    "* THE GUARDIANS *",
    "THE BREACHER",
    "THE SANDGLASS",
    "THE BELL DAEMON",
    "THE FORKBOMB",
    "THE STATIC ITSELF",
    "",
    "* THE SIEGE *",
    "THE OUTER RIM",
    "GLASS DUNES",
    "THE UNDERCROFT",
    "DEEP STORAGE",
    "THE EDGE",
    "",
    "* THE SOUNDTRACK *",
    "THE FIREWALL  SIEGE",
    "OUTER RIM  GLASS DUNES",
    "CRON CRYPT  PIPES AND BANKS",
    "THE EDGE  GUARDIAN",
    "THE CALL",
    "THE FIREWALL HOLDS",
    "",
    "PLAYED LIVE BY A",
    "THREE VOICE SYNTHESISER",
    "WRITTEN FOR NIRUX",
    "",
    "* MADE WITH *",
    "RUST, X11 AND",
    "THE 16 COLOURS OF 1982",
    "",
    "THANK YOU FOR PLAYING",
    "",
    "",
    "NIRUX WILL RETURN",
    "THE GUARDIAN RESTS",
];

pub fn credits_stop() -> i32 {
    H + (CREDITS.len() as i32 - 2) * 14 - 92
}

/// The ending: the Static falls back, the walls crumble, the Firewall
/// holds, ECHO speaks, and the credits roll.
fn victory(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, 0.6);
        s.draw(fb, t);
    }
    if t < 1100 {
        let ramps: [&[u8]; 3] = [&RAMP_GREEN, &RAMP_BLUE, &RAMP_GREEN];
        for (i, r) in ramps.iter().enumerate() {
            let y = 16 + ((t as f32 * 0.05 + i as f32 * 2.1).sin() * 10.0) as i32;
            raster_bar(fb, y, r);
        }
        // The walls of noise crumble away.
        let rows = 6 - (t as i32 / 40).min(6);
        if rows > 0 {
            noise_wall(fb, t, 40, rows);
        }
        if t < 200 {
            static_rows(fb, t, (200 - t) / 12, 0, 100);
        }
        // ECHO's signal and the shield, together, over the guardian.
        if t > 200 {
            crate::hero::draw(fb, 160, 46, 14.0, t, 1.0);
        }
        signal_toy(fb, t, 40, 14, 30);
        signal_toy(fb, t + 60, 220, 14, 30);
        let score = format!("FINAL SCORE {:07}", g.stats.score);
        let lines = [
            "THE STATIC FALLS BACK INTO THE",
            "NOISE OUTSIDE EVERYTHING.",
            "THE WALLS CRUMBLE. THE FIREWALL HOLDS.",
            "",
            "ECHO: WE HELD IT, NIRUX. TOGETHER.",
            "ECHO: REST NOW. I WILL KEEP WATCH.",
            "",
            &score,
        ];
        for (i, l) in lines.iter().enumerate() {
            if t as usize > 240 + i * 50 {
                let c = if i == 2 {
                    [YELLOW, WHITE, CYAN][(t as usize / 6) % 3]
                } else if l.starts_with("ECHO:") {
                    LGREEN
                } else {
                    LGREY
                };
                fb.text_center(96 + i as i32 * 10, l, c);
            }
        }
        // NIRUX walks home along the Firewall.
        let x = (t as i32) % (W + 80) - 40;
        fb.hline(0, W - 1, 186, DGREY);
        for k in (0..W).step_by(16) {
            fb.rect(k, 187, 15, 6, BROWN);
            fb.hline(k, k + 14, 187, ORANGE);
        }
        crate::hero::tiny(
            fb,
            x,
            186,
            crate::hero::Tiny::Walk((t as f32 * 0.05) % 1.0),
            1,
            t,
            g.stats.lives.clamp(1, 3) as u8,
        );
        return;
    }
    let k = ((t - 1100) as i32 / 2).min(credits_stop());
    let last = CREDITS.len() - 2;
    for (i, l) in CREDITS.iter().enumerate() {
        let y = H + i as i32 * 14 - k;
        if !(-8..H).contains(&y) {
            continue;
        }
        if i == last {
            fb.text_big_center(y - 4, l, 2, LGREEN, Some(GREEN));
        } else if i == last + 1 {
            fb.text_center_sh(y + 2, l, if t % 40 < 30 { GREEN } else { LGREEN }, BLACK);
        } else if i == 0 {
            fb.text_big_center(
                y - 4,
                l,
                2,
                [YELLOW, WHITE, CYAN, LGREEN][(t as usize / 8) % 4],
                Some(RED),
            );
        } else {
            let c = if l.starts_with('*') { LGREEN } else { LGREY };
            fb.text_center(y, l, c);
        }
    }
    for i in 0..3 {
        let y = 4 + ((t as f32 * 0.04 + i as f32 * 2.0).sin() * 3.0) as i32;
        raster_bar(fb, y, &RAMP_GREEN);
        raster_bar(fb, H - 11 + i % 2, &RAMP_FIRE);
    }
}

pub fn draw(g: &Game, fb: &mut Fb) {
    match g.scr {
        Scr::Title => title(g, fb),
        Scr::Select => select(g, fb),
        Scr::Options => options(g, fb),
        Scr::Scores => scores(g, fb),
        Scr::Brief => brief(g, fb),
        Scr::Play | Scr::Demo => {
            if let Some(p) = &g.play {
                p.draw(fb, &g.stats, g.hi());
            }
            if g.scr == Scr::Demo {
                fb.rect(8, H - 32, 240, 12, BLACK);
                if g.t % 40 < 28 {
                    fb.text_sh(36, H - 30, "DEMO  PRESS FIRE", YELLOW, RED);
                }
            }
        }
        Scr::Pause => pause(g, fb),
        Scr::Clear => clear(g, fb),
        Scr::Over => over(g, fb),
        Scr::Entry => entry(g, fb),
        Scr::Victory => victory(g, fb),
        Scr::Controls => controls(g, fb),
        Scr::Story => story(g, fb),
    }
}

fn stars() -> &'static std::sync::Mutex<Stars> {
    static S: OnceLock<std::sync::Mutex<Stars>> = OnceLock::new();
    S.get_or_init(|| std::sync::Mutex::new(Stars::new(90, 99)))
}

/// Rows of red noise tearing across the picture: the Static.
fn static_rows(fb: &mut Fb, t: u32, n: u32, y0: i32, h: i32) {
    let mut r = t.wrapping_mul(2_654_435_761) | 1;
    for _ in 0..n {
        r = r.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let y = y0 + (r >> 8) as i32 % h.max(1);
        let len = (r >> 20) as i32 % 120 + 20;
        let x = (r >> 4) as i32 % W;
        for k in 0..len {
            let c = if (k + y) % 3 == 0 { LRED } else { RED };
            if (r >> (k % 16)) & 1 == 1 {
                fb.set(x + k - 60, y, c);
            }
        }
    }
}

pub fn raster_bar(fb: &mut Fb, y: i32, ramp: &[u8]) {
    for (i, &c) in ramp.iter().enumerate() {
        fb.hline(0, W - 1, y + i as i32, c);
    }
}

fn scroller(fb: &mut Fb, y: i32, t: u32) {
    let chars: Vec<char> = SCROLL.chars().collect();
    let total = chars.len() as i32 * 8;
    let off = (t as i32 * 2) % total;
    let rainbow = [
        WHITE, YELLOW, LGREEN, CYAN, LBLUE, PURPLE, LRED, ORANGE, YELLOW,
    ];
    let first = off / 8;
    for i in 0..42 {
        let ci = (first + i) as usize % chars.len();
        let x = i * 8 - off % 8;
        let wy = ((x as f32 * 0.045 + t as f32 * 0.07).sin() * 5.0) as i32;
        let c = rainbow[((x / 16 + t as i32 / 6).rem_euclid(rainbow.len() as i32)) as usize];
        fb.char(x + 1, y + wy + 1, chars[ci], BLUE);
        fb.char(x, y + wy, chars[ci], c);
    }
}

fn menu_item(fb: &mut Fb, y: i32, s: &str, selected: bool, t: u32) {
    if selected {
        let ramp = [BLUE, LBLUE, BLUE];
        for (i, &c) in ramp.iter().enumerate() {
            fb.hline(60, W - 61, y - 2 + i as i32 * 4, c);
        }
        fb.rect(60, y - 1, W - 120, 9, BLUE);
        fb.hline(60, W - 61, y - 2, LBLUE);
        fb.hline(60, W - 61, y + 8, LBLUE);
        let w = text_w(s);
        let x = (W - w) / 2;
        fb.text_sh(
            x,
            y,
            s,
            if t % 20 < 14 { THEME_ACCENT } else { WHITE },
            BLACK,
        );
        let bob = ((t / 6) % 3) as i32;
        fb.char(x - 14 - bob, y, '>', YELLOW);
        fb.char(x + w + 6 + bob, y, '<', YELLOW);
    } else {
        fb.text_center_sh(y, s, THEME_FG, DGREY);
    }
}

/// Keep only what the 8x8 font can draw.
fn printable(s: &str, max: usize) -> String {
    s.to_ascii_uppercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || " .,:-+/()'%".contains(c) {
                c
            } else {
                ' '
            }
        })
        .take(max)
        .collect()
}

/// A gamepad, drawn in C64 colours, with the fire and special buttons lit.
fn pad_picture(fb: &mut Fb, cx: i32, cy: i32, t: u32) {
    // Body and grips.
    fb.disc(cx - 34, cy + 6, 14, GREY);
    fb.disc(cx + 34, cy + 6, 14, GREY);
    fb.rect(cx - 36, cy - 12, 72, 22, GREY);
    fb.disc(cx - 34, cy - 2, 12, GREY);
    fb.disc(cx + 34, cy - 2, 12, GREY);
    fb.hline(cx - 34, cx + 34, cy - 13, LGREY);
    // D-pad.
    fb.rect(cx - 41, cy - 7, 14, 4, BLACK);
    fb.rect(cx - 36, cy - 12, 4, 14, BLACK);
    // Sticks.
    fb.disc(cx - 16, cy + 6, 5, DGREY);
    fb.disc(cx + 16, cy + 6, 5, DGREY);
    fb.disc(cx - 16, cy + 6, 3, BLACK);
    fb.disc(cx + 16, cy + 6, 3, BLACK);
    // Start and select.
    fb.rect(cx - 9, cy - 8, 6, 2, DGREY);
    fb.rect(cx + 4, cy - 8, 6, 2, DGREY);
    // Face buttons: south fires, east is special.
    let blink = t % 30 < 15;
    fb.disc(cx + 34, cy + 1, 3, if blink { LGREEN } else { GREEN });
    fb.disc(cx + 41, cy - 6, 3, if !blink { LRED } else { RED });
    fb.disc(cx + 27, cy - 6, 3, LBLUE);
    fb.disc(cx + 34, cy - 13, 3, YELLOW);
}

pub fn scores(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    if let Ok(mut s) = stars().lock() {
        s.update(0.0, -0.5);
        s.draw(fb, t);
    }
    raster_bar(fb, 10, &RAMP_FIRE);
    fb.text_big_center(22, "HALL OF FAME", 2, YELLOW, Some(RED));
    fb.text(40, 46, "RANK  NAME   SCORE   WALL", GREY);
    let ramp = [
        WHITE, YELLOW, LGREEN, CYAN, LBLUE, PURPLE, LRED, ORANGE, YELLOW, LGREEN,
    ];
    for (i, s) in g.save.scores.iter().enumerate() {
        let y = 58 + i as i32 * 11;
        let mine = g.last_place == Some(i) && t % 20 < 12;
        let c = if mine {
            WHITE
        } else {
            ramp[(i + t as usize / 8) % ramp.len()]
        };
        let line = format!(
            "{:>2}.   {:<3}  {:07}   {:>2}  {}",
            i + 1,
            s.name,
            s.score,
            s.sector,
            &s.difficulty.name()[..1]
        );
        fb.text_sh(40, y, &line, c, DGREY);
    }
    fb.text_center(176, "E EASY  N NORMAL  H HARD", DGREY);
    if t % 40 < 26 {
        fb.text_center(188, "PRESS FIRE", WHITE);
    }
}

fn entry(g: &Game, fb: &mut Fb) {
    fb.clear(BLACK);
    let t = g.t;
    raster_bar(fb, 18, &RAMP_PURPLE);
    fb.text_big_center(34, "NEW HIGH SCORE", 2, WHITE, Some(PURPLE));
    fb.text_center(62, &format!("{:07}", g.stats.score), YELLOW);
    fb.text_center(80, "ENTER YOUR NAME", LGREY);
    let x0 = W / 2 - 3 * 24 / 2 - 8;
    for i in 0..3 {
        let x = x0 + i as i32 * 32;
        let c = g.entry[i] as char;
        let sel = g.entry_pos == i;
        if sel {
            fb.rect(x - 2, 98, 28, 30, BLUE);
        }
        let col = if sel && t % 16 < 8 { YELLOW } else { WHITE };
        fb.text_big(x + 1, 102, &c.to_string(), 3, col);
        fb.hline(x, x + 23, 128, if sel { CYAN } else { GREY });
    }
    fb.text_center(150, "UP AND DOWN PICK A LETTER", GREY);
    fb.text_center(162, "FIRE NEXT   ENTER DONE", GREY);
}
