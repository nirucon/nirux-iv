//! NIRUX IV - The Firewall: an original Commodore 64 style paddle and ball
//! game for the NIRUX desktop, the fourth NIRUX game. A 320x200 picture in
//! the 16 C64 colours, scaled by whole numbers to any screen with the C64
//! border around it, a three voice SID-style synthesiser for the music and
//! effects, and a deterministic 60 Hz simulation underneath.
// Synth voices and grid rows are indexed in step with other arrays.
#![allow(clippy::needless_range_loop)]
mod art;
mod audio;
mod config;
mod fb;
mod font;
mod game;
mod hero;
mod input;
mod music;
mod pad;
mod palette;
mod scale;
mod sfx;
mod sink;
mod songs;
mod synth;
mod video;

use std::time::{Duration, Instant};

const HELP: &str = "NIRUX IV - THE FIREWALL: an original C64 style paddle and ball game
for the NIRUX desktop

Usage: nirux-iv [OPTIONS]

  --windowed            start in a window (default: fullscreen, see config)
  --fullscreen          start fullscreen
  --zone N              start a game at zone N (1 to 5)
  --wall N              start a game at wall N (1 to 35)
  --guardian N          start a game at zone N's guardian (1 to 5)
  --demo                start in the attract mode
  --snap SCREEN FRAMES FILE
                        write a picture of a screen after FRAMES frames
                        (title, storyN, briefN, guardianN, wallN, bossN,
                        pause, clear, over, scores, entry, select,
                        controls, options, ending, credits, demo, sprites)
  --selftest            let the autoplay clear every wall and guardian on
                        every difficulty, no window or sound, and check the
                        menus and the music
  --render-wav SONG FILE [SECONDS]
                        render a song to a WAV file (--list-songs names them)
  --list-songs          list the songs
  --version             print the version
  -h, --help            this help

Controls: the mouse steers the shield (the pointer is held by the game
while a wall is played), click or Space lets ECHO go, the right button,
Space or Ctrl fire a weapon; arrows or A and D steer too. Esc or P pause,
Enter confirm, F11 fullscreen, M mute.
Settings: $XDG_CONFIG_HOME/nirux-iv/config.toml
Progress and high scores: $XDG_DATA_HOME/nirux-iv/save.toml";

struct Opts {
    windowed: Option<bool>,
    demo: bool,
    stage: Option<usize>,
    quit_after: Option<f32>,
    show: Option<String>,
}

fn number(args: &[String], i: usize, lo: usize, hi: usize, what: &str) -> usize {
    args.get(i)
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| (lo..=hi).contains(n))
        .unwrap_or_else(|| {
            eprintln!("{what} needs a number from {lo} to {hi}");
            std::process::exit(2)
        })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut o = Opts {
        windowed: None,
        demo: false,
        stage: None,
        quit_after: None,
        show: None,
    };
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-h" | "--help" => {
                println!("{HELP}");
                return;
            }
            "--version" | "-V" => {
                println!("NIRUX IV {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--list-songs" => {
                for s in songs::ALL {
                    let song = songs::build(*s);
                    println!("{:<9} {:>5.1} s  {}", s.name(), song.seconds(), s.title());
                }
                return;
            }
            "--render-wav" => {
                let (Some(name), Some(file)) = (args.get(i + 1), args.get(i + 2)) else {
                    eprintln!("usage: --render-wav SONG FILE [SECONDS]");
                    std::process::exit(2);
                };
                let Some(id) = songs::SongId::from_name(name) else {
                    eprintln!("unknown song {name} (try --list-songs)");
                    std::process::exit(2);
                };
                let secs = args.get(i + 3).and_then(|s| s.parse::<f32>().ok());
                match audio::render_wav(id, file, secs) {
                    Ok((peak, rms, s)) => {
                        let db = |x: f32| 20.0 * x.max(1e-9).log10();
                        println!(
                            "{file}: {s:.1} s, peak {:.1} dBFS, rms {:.1} dBFS",
                            db(peak),
                            db(rms)
                        );
                    }
                    Err(e) => {
                        eprintln!("{file}: {e}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--snap" => {
                let (Some(scr), Some(n), Some(file)) =
                    (args.get(i + 1), args.get(i + 2), args.get(i + 3))
                else {
                    eprintln!("usage: --snap SCREEN FRAMES FILE.ppm");
                    std::process::exit(2);
                };
                let n: u32 = n.parse().unwrap_or(60);
                std::process::exit(match snap(scr, n, file) {
                    Ok(()) => 0,
                    Err(e) => {
                        eprintln!("{e}");
                        1
                    }
                });
            }
            "--icon-svg" => {
                let rows = art::icon_rows();
                let mut out = String::from(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\" width=\"256\" height=\"256\" shape-rendering=\"crispEdges\">\n<rect width=\"32\" height=\"32\" rx=\"3\" fill=\"#000000\"/>\n",
                );
                // The shield's beam under the helmet.
                for x in 4..28 {
                    for (y, c) in [(27, 0x9ad284u32), (28, 0xffffff), (29, 0x588d43)] {
                        out += &format!(
                            "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" fill=\"#{c:06x}\"/>\n"
                        );
                    }
                }
                for (y, r) in rows.iter().enumerate() {
                    for (x, c) in r.bytes().enumerate() {
                        if let Some(d) = (c as char).to_digit(16) {
                            out += &format!(
                                "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" fill=\"#{:06x}\"/>\n",
                                palette::C64[d as usize]
                            );
                        }
                    }
                }
                out += "</svg>\n";
                print!("{out}");
                return;
            }
            "--selftest" => {
                std::process::exit(if selftest(true, None) { 0 } else { 1 });
            }
            "--selftest-stage" => {
                // A development tool: one stage on every difficulty.
                let n = number(&args, i + 1, 1, game::STAGES, "--selftest-stage");
                std::process::exit(if selftest(true, Some(n - 1)) { 0 } else { 1 });
            }
            "--windowed" => o.windowed = Some(true),
            "--fullscreen" => o.windowed = Some(false),
            "--demo" => o.demo = true,
            "--zone" => {
                i += 1;
                o.stage = Some((number(&args, i, 1, game::ZONES, "--zone") - 1) * 8);
            }
            "--wall" => {
                i += 1;
                let n = number(&args, i, 1, 35, "--wall") - 1;
                o.stage = Some(n / 7 * 8 + n % 7);
            }
            "--guardian" => {
                i += 1;
                o.stage = Some((number(&args, i, 1, game::ZONES, "--guardian") - 1) * 8 + 7);
            }
            "--show" => {
                i += 1;
                o.show = args.get(i).cloned();
            }
            "--quit-after" => {
                i += 1;
                o.quit_after = args.get(i).and_then(|s| s.parse().ok());
            }
            _ => {
                eprintln!("unknown option {a} (try --help)");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    if let Err(e) = run(o) {
        eprintln!("nirux-iv: {e}");
        std::process::exit(1);
    }
}

fn run(o: Opts) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = config::Config::load();
    if let Some(w) = o.windowed {
        cfg.fullscreen = !w;
    }
    let save = config::Save::load();
    let mut vid = video::Video::open(cfg.fullscreen)?;
    let theme = config::theme_colors(vid.root_theme().as_deref());
    let lut = palette::Lut::new(theme);
    let snd = audio::Audio::start(&cfg.audio);
    snd.send(audio::Cmd::Volume {
        music: cfg.music as f32 / 10.0,
        sfx: cfg.sfx as f32 / 10.0,
    });
    snd.send(audio::Cmd::Echo(cfg.echo));
    let mut g = game::Game::new(cfg.clone(), save, true);
    g.veteran = config::earlier_game_cleared();
    if o.demo {
        g.start_attract_demo();
    } else if let Some(s) = o.stage {
        g.start_run(s);
    }
    match o.show.as_deref() {
        Some("controls") => g.go(game::Scr::Controls),
        Some("ending") => g.go(game::Scr::Victory),
        Some("select") => g.go(game::Scr::Select),
        Some("options") => g.go(game::Scr::Options),
        _ => {}
    }
    let mut ctl = input::Controls::new();
    let mut fb = fb::Fb::new();
    let frame = Duration::from_nanos(1_000_000_000 / 60);
    let start = Instant::now();
    let mut next = Instant::now();
    let mut muted = false;
    let mut visible = true;
    let mut focused = true;
    let debug = std::env::var_os("NIRUX_DEBUG").is_some();
    let trace = std::env::var_os("NIRUX_TRACE").is_some();
    let mut last_scr = g.scr;
    let mut prof = [Duration::ZERO; 3];
    let mut prof_n = 0u32;
    let mut mouse = game::Mouse::default();
    loop {
        let p0 = Instant::now();
        mouse.pressed = [false; 3];
        mouse.wheel = 0;
        mouse.dx = 0.0;
        let sens = g.cfg.mouse as f32 / 5.0;
        let lay = scale::layout(vid.w, vid.h);
        for ev in vid.poll()? {
            match ev {
                video::Ev::Key { sym, down } => {
                    if down && sym == input::K_F11 {
                        let fs = !vid.fullscreen;
                        vid.set_fullscreen(fs)?;
                        g.cfg.fullscreen = fs;
                        g.cfg_dirty = true;
                    } else if down && sym == input::K_M {
                        muted = !muted;
                        snd.send(audio::Cmd::Mute(muted));
                    } else if let Some(k) = input::map_key(sym) {
                        ctl.key(k, down);
                    }
                }
                video::Ev::Rel { dx, .. } => {
                    // Screen pixels to picture pixels, times the setting.
                    mouse.dx += dx / lay.scale.max(1) as f32 * sens;
                }
                video::Ev::Motion { .. } => {}
                video::Ev::Button { b, down, .. } => match b {
                    1..=3 => {
                        let i = (b - 1) as usize;
                        if down && !mouse.held[i] {
                            mouse.pressed[i] = true;
                        }
                        mouse.held[i] = down;
                    }
                    4 if down => mouse.wheel -= 1,
                    5 if down => mouse.wheel += 1,
                    _ => {}
                },
                video::Ev::Close => g.quit = true,
                video::Ev::Focus(f) => {
                    focused = f;
                    if !f {
                        ctl.release_all();
                        mouse.held = [false; 3];
                        if g.scr == game::Scr::Play {
                            g.scr = game::Scr::Pause;
                            g.sel = 0;
                        }
                    }
                }
                video::Ev::Visible(v) => {
                    visible = v;
                    if !v && g.scr == game::Scr::Play {
                        g.scr = game::Scr::Pause;
                        g.sel = 0;
                    }
                }
            }
        }
        let inp = ctl.frame();
        if g.pad != ctl.pads.status {
            g.pad = ctl.pads.status.clone();
        }
        g.mouse = mouse;
        g.update(inp);
        vid.set_grab(g.wants_grab() && focused && visible)?;
        for c in g.take_cmds() {
            snd.send(c);
        }
        if let Some(fs) = g.fullscreen_req.take() {
            vid.set_fullscreen(fs)?;
        }
        if trace && (g.scr != last_scr || g.frames % 30 == 0) {
            let (sx, balls, broken, held) = g
                .play
                .as_ref()
                .map(|p| {
                    (
                        p.w.shield_x,
                        p.w.balls.len(),
                        p.w.broken,
                        p.w.balls.iter().filter(|b| b.held.is_some()).count(),
                    )
                })
                .unwrap_or((0.0, 0, 0, 0));
            eprintln!(
                "trace frame={} scr={:?} stage={} shield={:.1} balls={} held={} broken={} grabbed={} raw={} lives={}",
                g.frames,
                g.scr,
                g.stage,
                sx,
                balls,
                held,
                broken,
                vid.grabbed,
                vid.raw_motion(),
                g.stats.lives
            );
            last_scr = g.scr;
        }
        if g.quit
            || o.quit_after
                .is_some_and(|s| start.elapsed().as_secs_f32() > s)
        {
            break;
        }
        let p1 = Instant::now();
        if visible {
            g.draw(&mut fb);
        }
        let p2 = Instant::now();
        if visible {
            vid.present(&fb, &lut, g.border(), g.cfg.crt)?;
        }
        if debug {
            prof[0] += p1 - p0;
            prof[1] += p2 - p1;
            prof[2] += p2.elapsed();
            prof_n += 1;
            if prof_n == 300 {
                let ms = |d: Duration| d.as_secs_f64() * 1000.0 / prof_n as f64;
                eprintln!(
                    "frame: events+update {:.3} ms, draw {:.3} ms, present {:.3} ms (window {}x{})",
                    ms(prof[0]),
                    ms(prof[1]),
                    ms(prof[2]),
                    vid.w,
                    vid.h
                );
                prof = [Duration::ZERO; 3];
                prof_n = 0;
            }
        }
        // A fixed 60 Hz step; sleep until the next frame is due.
        next += frame;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else if now - next > Duration::from_millis(100) {
            next = now;
        }
        if !visible {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    vid.set_grab(false)?;
    if g.cfg_dirty {
        g.cfg.save();
    }
    Ok(())
}

/// The screens `--snap` knows.
pub const SNAP_SCREENS: &[&str] = &[
    "title",
    "story1",
    "story2",
    "story3",
    "story4",
    "story5",
    "brief1",
    "brief2",
    "brief3",
    "brief4",
    "brief5",
    "guardian1",
    "guardian5",
    "wall1",
    "wall3",
    "wall6",
    "wall9",
    "wall12",
    "wall15",
    "wall18",
    "wall22",
    "wall26",
    "wall30",
    "wall35",
    "boss1",
    "boss2",
    "boss3",
    "boss4",
    "boss5",
    "pause",
    "clear",
    "over",
    "scores",
    "entry",
    "select",
    "controls",
    "options",
    "ending",
    "credits",
    "demo",
    "sprites",
];

/// Set up a screen for a picture and step it `frames` times.
fn snap_game(scr: &str, frames: u32) -> Result<game::Game, String> {
    use game::{Game, Scr};
    let save = config::Save {
        reached: [3, 4, 2],
        ..Default::default()
    };
    let mut g = Game::new(config::Config::default(), save, false);
    let num = |p: &str, max: usize| {
        scr.strip_prefix(p)
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|n| (1..=max).contains(n))
    };
    let mut bot = false;
    match scr {
        "title" => {}
        "controls" => g.go(Scr::Controls),
        "options" => g.go(Scr::Options),
        "scores" => g.go(Scr::Scores),
        "select" => g.go(Scr::Select),
        "demo" => g.start_attract_demo(),
        "entry" => {
            g.stats.score = 41250;
            g.go(Scr::Entry);
        }
        "ending" => {
            g.stats.score = 387_350;
            g.go(Scr::Victory);
        }
        "credits" => {
            g.go(Scr::Victory);
            for _ in 0..1500 {
                g.update(input::Input::default());
            }
        }
        "over" => {
            g.start_run(11);
            g.stats.score = 23_450;
            g.go(Scr::Over);
        }
        "clear" => {
            g.start_run(3);
            g.stats.score = 14_200;
            g.tally = [1000, 2000, 450];
            g.last_combo = 18;
            g.go(Scr::Clear);
        }
        "pause" => {
            g.start_run(5);
            bot = true;
        }
        _ => {
            if let Some(p) = num("story", game::screens::STORY_PAGES) {
                g.go(Scr::Story);
                g.page = p - 1;
            } else if let Some(z) = num("brief", game::ZONES) {
                g.start_run((z - 1) * 8);
            } else if let Some(z) = num("guardian", game::ZONES) {
                g.start_run((z - 1) * 8 + 7);
            } else if let Some(w) = num("wall", 35) {
                let s = (w - 1) / 7 * 8 + (w - 1) % 7;
                g.start_run(s);
                if g.scr == Scr::Brief {
                    g.start_wall();
                }
                bot = true;
            } else if let Some(z) = num("boss", game::ZONES) {
                g.start_run((z - 1) * 8 + 7);
                g.start_wall();
                bot = true;
            } else {
                return Err(format!("unknown screen {scr}"));
            }
        }
    }
    if bot {
        if let Some(p) = g.play.as_mut() {
            p.bot = Some(game::bot::Bot::new(11));
        }
    }
    for _ in 0..frames {
        if g.scr == Scr::Story {
            g.page_t += 1;
            g.t += 1;
        } else {
            g.update(input::Input::default());
        }
        let _ = g.take_cmds();
        if bot && g.scr != Scr::Play {
            break;
        }
    }
    if scr == "pause" {
        g.scr = Scr::Pause;
        g.sel = 1;
    }
    Ok(g)
}

/// Writes a picture of a screen as a PPM, 2x scaled.
fn snap(scr: &str, frames: u32, file: &str) -> std::io::Result<()> {
    let mut fb = fb::Fb::new();
    if scr == "sprites" {
        sprite_sheet(&mut fb, frames);
    } else {
        let g = snap_game(scr, frames).map_err(std::io::Error::other)?;
        g.draw(&mut fb);
    }
    let lut = palette::Lut::new([0xc0c0c0, 0x9ad284, 0x6c6c6c]);
    let (w, h) = (fb::W as usize * 2, fb::H as usize * 2);
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let c = lut.rgb(fb.px[(y / 2) * fb::W as usize + x / 2]);
            out.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    std::fs::write(file, out)
}

/// Every brick, power-up icon and pose of the hero on one sheet, for
/// checking the art (`--snap sprites`).
fn sprite_sheet(fb: &mut fb::Fb, t: u32) {
    use game::sim::{cell_of, Cell, ALL_PW, K};
    use hero::Tiny;
    fb.clear(palette::BLACK);
    for (i, ph) in [0.0f32, 0.25, 0.5, 0.75].iter().enumerate() {
        let x = 20 + i as i32 * 26;
        hero::tiny(fb, x, 24, Tiny::Hold(*ph), 1, t, 3);
        hero::tiny(fb, x + 120, 24, Tiny::Hold(*ph), -1, t, (i % 4) as u8);
    }
    let chars = b"acdehijk23#sfxm/\\bLPQBgl?!";
    for (i, &ch) in chars.iter().enumerate() {
        let (x, y) = (8 + (i as i32 % 13) * 24, 36 + (i as i32 / 13) * 12);
        let c = cell_of(ch, config::Difficulty::Normal);
        game::draw::brick(fb, &c, x, y, t, 0, i);
    }
    let mut half = Cell::of(K::Half, 1, 0);
    half.halves = 2;
    game::draw::brick(fb, &half, 8, 64, t, 0, 0);
    let mut hard = Cell::of(K::Hard, 1, 0);
    hard.flash = 0;
    game::draw::brick(fb, &hard, 32, 64, t, 0, 0);
    let mut stat = Cell::of(K::Noise, 1, 8);
    stat.grow = 255;
    game::draw::brick(fb, &stat, 56, 64, t, 0, 0);
    for (i, pw) in ALL_PW.iter().enumerate() {
        let (x, y) = (16 + (i as i32 % 9) * 32, 96 + (i as i32 / 9) * 22);
        game::draw::icon(fb, x, y, *pw, t);
    }
}

/// Let the bot clear every stage on every difficulty through the real
/// play layer, then run the menus with scripted keys and render the songs.
fn selftest(verbose: bool, only: Option<usize>) -> bool {
    use config::Difficulty;
    use game::common::{Out, Stats};
    use game::play::{MouseIn, Outcome, Play};
    let mut ok = true;
    let mut fb = fb::Fb::new();
    let t_all = Instant::now();
    let stages: Vec<usize> = match only {
        Some(s) => vec![s],
        None => (0..game::STAGES).collect(),
    };
    // Every stage is well made before it is played.
    for n in 0..game::STAGES {
        let p = game::walls::validate(game::walls::get(n));
        if !p.is_empty() {
            println!("{}: {}", game::walls::label(n), p.join(", "));
            ok = false;
        }
    }
    let limit = 60 * 60 * 8;
    for &n in &stages {
        for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let extra: u32 = std::env::var("NIRUX_SEED")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let seed = 1000 + n as u32 * 7 + d as u32 + extra * 7919;
            let mut p = Play::new(n, d, seed).with_bot(seed ^ 77);
            p.pretty = false;
            let mut st = Stats::new(d.lives());
            let t0 = Instant::now();
            let mut worst = Duration::ZERO;
            let mut frames = 0u32;
            let mut outcome = Outcome::Playing;
            let mut hist: Vec<String> = Vec::new();
            while frames < limit && outcome == Outcome::Playing {
                let f0 = Instant::now();
                let mut out = Out::default();
                let before = (
                    p.w.lost,
                    only.is_some().then(|| {
                        format!(
                            "frame {frames} shield {:.1} hw {:.1} stun {} balls {:?} bolts {:?}",
                            p.w.shield_x,
                            p.w.half_w(),
                            p.w.stun,
                            p.w.balls
                                .iter()
                                .map(|b| (
                                    b.x as i32,
                                    b.y as i32,
                                    (b.dx * 100.0) as i32,
                                    (b.dy * 100.0) as i32
                                ))
                                .collect::<Vec<_>>(),
                            p.w.bolts
                                .iter()
                                .map(|b| (b.x as i32, b.y as i32))
                                .collect::<Vec<_>>()
                        )
                    }),
                );
                outcome = p.update(
                    &input::Input::default(),
                    &MouseIn::default(),
                    &mut st,
                    &mut out,
                );
                if only.is_some() {
                    hist.push(before.1.clone().unwrap_or_default());
                    if hist.len() > 40 {
                        hist.remove(0);
                    }
                }
                if p.w.lost > before.0 {
                    if let Some(s) = before.1 {
                        println!("  lost: {s}");
                        if std::env::var_os("NIRUX_HIST").is_some() {
                            for h in &hist {
                                println!("    {h}");
                            }
                        }
                    }
                }
                if frames % 16 == 0 {
                    p.draw(&mut fb, &st, 0);
                }
                worst = worst.max(f0.elapsed());
                frames += 1;
            }
            let per = t0.elapsed().as_secs_f64() * 1000.0 / frames.max(1) as f64;
            if verbose {
                println!(
                    "{:<11} {:<20} {:<6} {:>6} frames ({:>4} s)  {:?}  lost {}  score {:>6}  {:.3} ms/frame (worst {:.2} ms)",
                    game::walls::label(n),
                    game::walls::get(n).name,
                    d.name(),
                    frames,
                    frames / 60,
                    outcome,
                    p.w.lost,
                    p.w.score,
                    per,
                    worst.as_secs_f64() * 1000.0
                );
            }
            if outcome != Outcome::Cleared {
                println!("  {} {} was not cleared", game::walls::label(n), d.name());
                if only.is_some() {
                    print!("{}", p.w.picture());
                    if std::env::var_os("NIRUX_HIST").is_some() {
                        for h in &hist {
                            println!("    {h}");
                        }
                    }
                }
                ok = false;
            }
            if per > 2.0 && !cfg!(debug_assertions) {
                println!("  too slow");
                ok = false;
            }
        }
    }
    if verbose {
        println!("all stages in {:.1} s", t_all.elapsed().as_secs_f64());
    }
    if only.is_some() {
        return ok;
    }
    // The menus: options, the zone select, a game, pause, quit.
    let mut g = game::Game::new(config::Config::default(), config::Save::default(), false);
    let script: &[(u32, input::Key)] = &[
        (20, input::Key::Down),
        (24, input::Key::Down),
        (28, input::Key::Down),
        (36, input::Key::Fire),
        (60, input::Key::Back),
        (80, input::Key::Down),
        (95, input::Key::Fire),
        (110, input::Key::Back),
        (130, input::Key::Up),
        (135, input::Key::Up),
        (140, input::Key::Up),
        (150, input::Key::Fire),
        (165, input::Key::Fire),
        (230, input::Key::Fire),
        (300, input::Key::Back),
        (330, input::Key::Fire),
        (400, input::Key::Back),
        (420, input::Key::Down),
        (425, input::Key::Down),
        (430, input::Key::Down),
        (435, input::Key::Down),
        (445, input::Key::Fire),
        (480, input::Key::Fire),
    ];

    let mut ctl = input::Controls::keyboard_only();
    let mut seen = std::collections::HashSet::new();
    for f in 0..600u32 {
        for (at, k) in script {
            if *at == f {
                ctl.key(*k, true);
            }
            if *at + 2 == f {
                ctl.key(*k, false);
            }
        }
        let inp = ctl.frame();
        g.update(inp);
        g.draw(&mut fb);
        let _ = g.take_cmds();
        seen.insert(format!("{:?}", g.scr));
    }
    if verbose {
        let mut v: Vec<_> = seen.iter().cloned().collect();
        v.sort();
        println!("screens visited: {}", v.join(" "));
    }
    for s in [
        "Controls", "Options", "Story", "Brief", "Play", "Pause", "Title",
    ] {
        if !seen.contains(s) {
            println!("menu script never reached {s}");
            ok = false;
        }
    }
    // Every sound effect makes a sound.
    for &x in sfx::ALL {
        let mut eng = audio::Engine::new();
        eng.handle(audio::Cmd::Sfx(x));
        let mut buf = vec![0f32; 4410 * 2];
        eng.render(&mut buf);
        let peak = buf.iter().fold(0f32, |p, v| p.max(v.abs()));
        if !(0.01..0.99).contains(&peak) {
            println!("sound {x:?} peak {peak:.2}");
            ok = false;
        }
    }
    for &id in songs::ALL {
        let mut eng = audio::Engine::new();
        eng.handle(audio::Cmd::Music(Some(id)));
        let mut buf = vec![0f32; 44100 * 2];
        let mut peak = 0f32;
        for _ in 0..4 {
            eng.render(&mut buf);
            peak = buf.iter().fold(peak, |p, x| p.max(x.abs()));
        }
        if verbose {
            println!("song {:<9} peak {:.2}", id.name(), peak);
        }
        if !(0.05..0.97).contains(&peak) {
            ok = false;
        }
    }
    println!("{}", if ok { "selftest OK" } else { "selftest FAILED" });
    ok
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_screen_snaps_to_a_real_picture() {
        let dir = std::env::temp_dir().join(format!("nirux-iv-snap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for s in super::SNAP_SCREENS {
            let frames = if s.starts_with("story") { 400 } else { 150 };
            if *s != "sprites" {
                let g = super::snap_game(s, frames).unwrap_or_else(|e| panic!("{s}: {e}"));
                let mut fb = crate::fb::Fb::new();
                g.draw(&mut fb);
                let colours: std::collections::HashSet<u8> = fb.px.iter().copied().collect();
                assert!(colours.len() >= 5, "{s}: only {} colours", colours.len());
            }
            let f = dir.join(format!("{s}.ppm"));
            super::snap(s, 2, f.to_str().unwrap()).unwrap();
            assert!(std::fs::metadata(&f).unwrap().len() > 300_000, "{s}");
        }
        assert!(super::snap_game("nonsense", 1).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_selftest_passes() {
        assert!(super::selftest(false, None));
    }
}
