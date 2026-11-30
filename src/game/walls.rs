//! The five zones and their walls: 35 walls of noise and five guardians,
//! read from `assets/walls.txt` (built into the program) and checked.
//!
//! The file is plain text. A stage starts with `wall NAME` or `guardian
//! NAME`, then `echo`, `static` and `reaper` lines (what the voices say
//! before it), an `opt` line, and `map` with the bricks, one character a
//! cell, fifteen cells a row:
//!
//! ```text
//! .  empty          a c d e h i j k  noise in eight colours
//! 2  hardened (2)   3  hardened (3)  #  firewall block (never breaks)
//! s  static seed    f  fork brick    x  explosive packet
//! m  mirror         /  \  deflectors b  bits
//! L  lock (weapons) P p Q q  portal pairs
//! B  cron bell      g  glass pane    l  lamp (lit in the dark)
//! ?  noise carrying a power-up       !  noise carrying a weapon
//! ```
//!
//! Options: `dark`, `wind=STRENGTH`, `descend=SECONDS`, `move=ROW:SPEED`
//! (more than one), `bell=shift` or `bell=tempo`, `regrow=SECONDS` and
//! `boss=breacher|sandglass|bell|forkbomb|static`.
use std::sync::OnceLock;

pub const COLS: usize = 15;
pub const ROWS: usize = 18;
/// Bricks may fill this many rows; below them the signal has room.
pub const MAP_ROWS: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bell {
    None,
    /// Every ring shifts the rows a cell, each row the other way.
    Shift,
    /// Every ring speeds the signal up for a while.
    Tempo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossK {
    Breacher,
    Sandglass,
    BellDaemon,
    Forkbomb,
    Static,
}

impl BossK {
    pub fn name(self) -> &'static str {
        match self {
            BossK::Breacher => "THE BREACHER",
            BossK::Sandglass => "THE SANDGLASS",
            BossK::BellDaemon => "THE BELL DAEMON",
            BossK::Forkbomb => "THE FORKBOMB",
            BossK::Static => "THE STATIC",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WallDef {
    pub name: String,
    pub echo: Vec<String>,
    pub static_says: Vec<String>,
    pub reaper: Vec<String>,
    pub map: Vec<Vec<u8>>,
    pub dark: bool,
    pub wind: f32,
    pub descend: u32,
    pub moves: Vec<(usize, f32)>,
    pub bell: Bell,
    /// Seconds between a seed's regrowths on Normal (0: the default).
    pub regrow: u32,
    pub boss: Option<BossK>,
}

/// A zone of the siege.
pub struct Zone {
    pub name: &'static str,
    /// The border colour.
    pub border: u8,
    /// The field's frame: dark, mid, light.
    pub frame: [u8; 3],
    pub song: crate::songs::SongId,
    /// The briefing before its first wall.
    pub echo: &'static [&'static str],
    pub static_says: &'static [&'static str],
    pub reaper: &'static [&'static str],
}

use crate::palette::*;
use crate::songs::SongId;

pub const ZONES: [Zone; 5] = [
    Zone {
        name: "THE OUTER RIM",
        border: BLUE,
        frame: [BLUE, LBLUE, CYAN],
        song: SongId::Rim,
        echo: &[
            "NIRUX. I CAN SPEAK TO YOU NOW.",
            "THE STATIC IS BUILDING WALLS OF",
            "NOISE ALONG THE FIREWALL.",
            "I WILL BE YOUR SIGNAL. BE MY SHIELD.",
        ],
        static_says: &["WE FILL WHAT IS EMPTY."],
        reaper: &[],
    },
    Zone {
        name: "GLASS DUNES",
        border: BROWN,
        frame: [BROWN, ORANGE, YELLOW],
        song: SongId::Dunes,
        echo: &[
            "THE WIND OFF THE DUNES BENDS ME.",
            "GLASS BENDS ME TOO. READ THE AIR.",
        ],
        static_says: &["THE SAND IS EMPTY. WE FILL IT."],
        reaper: &[],
    },
    Zone {
        name: "THE UNDERCROFT",
        border: PURPLE,
        frame: [DGREY, PURPLE, LGREY],
        song: SongId::Crypt,
        echo: &[
            "THE NOISE HAS SEEPED BELOW THE CORE.",
            "IT IS DARK. LET YOUR VISOR SEE.",
        ],
        static_says: &["THE DEAD ARE EMPTY. WE FILL THEM."],
        reaper: &[
            "THESE BELLS ARE OLD FRIENDS.",
            "TAKE MY EDGE WHEN IT FALLS.",
        ],
    },
    Zone {
        name: "DEEP STORAGE",
        border: GREEN,
        frame: [BROWN, GREEN, LGREEN],
        song: SongId::Storage,
        echo: &[
            "DEEP STORAGE. I WAS SHARDS HERE.",
            "THE PIPES STILL RUN. USE THEM.",
        ],
        static_says: &["YOU TOOK HER FROM US ONCE."],
        reaper: &[],
    },
    Zone {
        name: "THE EDGE",
        border: RED,
        frame: [BROWN, RED, LRED],
        song: SongId::Edge,
        echo: &[
            "BEYOND THE FIREWALL IS ONLY NOISE.",
            "STAY CLOSE. I WILL NOT BREAK AGAIN.",
        ],
        static_says: &[
            "COME OUT, LITTLE GUARDIAN.",
            "THERE IS NOTHING HERE BUT US.",
        ],
        reaper: &[],
    },
];

/// Walls in a zone, then its guardian.
pub const WALLS_PER_ZONE: usize = 7;
pub const STAGES_PER_ZONE: usize = WALLS_PER_ZONE + 1;
pub const STAGES: usize = ZONES.len() * STAGES_PER_ZONE;

pub fn zone_of(stage: usize) -> usize {
    (stage / STAGES_PER_ZONE).min(ZONES.len() - 1)
}

pub fn is_guardian(stage: usize) -> bool {
    stage % STAGES_PER_ZONE == WALLS_PER_ZONE
}

/// "WALL 12" or "GUARDIAN 2".
pub fn label(stage: usize) -> String {
    if is_guardian(stage) {
        format!("GUARDIAN {}", zone_of(stage) + 1)
    } else {
        format!(
            "WALL {}",
            zone_of(stage) * WALLS_PER_ZONE + stage % STAGES_PER_ZONE + 1
        )
    }
}

const SOURCE: &str = include_str!("../../assets/walls.txt");

pub fn all() -> &'static [WallDef] {
    static W: OnceLock<Vec<WallDef>> = OnceLock::new();
    W.get_or_init(|| parse(SOURCE).unwrap_or_else(|e| panic!("assets/walls.txt: {e}")))
}

pub fn get(stage: usize) -> &'static WallDef {
    &all()[stage.min(STAGES - 1)]
}

pub fn parse(text: &str) -> Result<Vec<WallDef>, String> {
    let mut out: Vec<WallDef> = Vec::new();
    let mut in_map = false;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim_end();
        let err = |m: &str| format!("line {}: {m}", n + 1);
        if line.starts_with('#') && !in_map {
            continue;
        }
        if line.is_empty() {
            in_map = false;
            continue;
        }
        let (head, rest) = line.split_once(' ').unwrap_or((line, ""));
        if in_map {
            let Some(w) = out.last_mut() else {
                return Err(err("a map without a wall"));
            };
            w.map.push(line.as_bytes().to_vec());
            continue;
        }
        match head {
            "wall" | "guardian" => out.push(WallDef {
                name: rest.trim().to_string(),
                echo: Vec::new(),
                static_says: Vec::new(),
                reaper: Vec::new(),
                map: Vec::new(),
                dark: false,
                wind: 0.0,
                descend: 0,
                moves: Vec::new(),
                bell: Bell::None,
                regrow: 0,
                boss: None,
            }),
            "map" => {
                if out.is_empty() {
                    return Err(err("a map without a wall"));
                }
                in_map = true;
            }
            "echo" | "static" | "reaper" | "opt" => {
                let Some(w) = out.last_mut() else {
                    return Err(err("a line before the first wall"));
                };
                let rest = rest.trim().to_string();
                match head {
                    "echo" => w.echo.push(rest),
                    "static" => w.static_says.push(rest),
                    "reaper" => w.reaper.push(rest),
                    _ => {
                        for o in rest.split_whitespace() {
                            let (k, v) = o.split_once('=').unwrap_or((o, ""));
                            let num = |v: &str| v.parse::<f32>().map_err(|_| err(o));
                            match k {
                                "dark" => w.dark = true,
                                "wind" => w.wind = num(v)?,
                                "descend" => w.descend = num(v)? as u32,
                                "regrow" => w.regrow = num(v)? as u32,
                                "move" => {
                                    let (r, s) = v.split_once(':').ok_or_else(|| err(o))?;
                                    w.moves.push((num(r)? as usize, num(s)?));
                                }
                                "bell" => {
                                    w.bell = match v {
                                        "shift" => Bell::Shift,
                                        "tempo" => Bell::Tempo,
                                        _ => return Err(err(o)),
                                    }
                                }
                                "boss" => {
                                    w.boss = Some(match v {
                                        "breacher" => BossK::Breacher,
                                        "sandglass" => BossK::Sandglass,
                                        "bell" => BossK::BellDaemon,
                                        "forkbomb" => BossK::Forkbomb,
                                        "static" => BossK::Static,
                                        _ => return Err(err(o)),
                                    })
                                }
                                _ => return Err(err(&format!("unknown option {o}"))),
                            }
                        }
                    }
                }
            }
            _ => return Err(err(&format!("unknown line {line}"))),
        }
    }
    Ok(out)
}

pub const VALID: &[u8] = b".acdehijk23#sfxm/\\bLPpQqBgl?!";

/// Whether the ball can never break this map character.
fn blocks(c: u8) -> bool {
    matches!(c, b'#' | b'/' | b'\\' | b'L')
}

fn required(c: u8) -> bool {
    !matches!(
        c,
        b'.' | b'#' | b'/' | b'\\' | b'L' | b'P' | b'p' | b'Q' | b'q'
    )
}

/// Everything wrong with a wall, in words.
pub fn validate(w: &WallDef) -> Vec<String> {
    let mut p = Vec::new();
    if w.name.is_empty() || w.name.len() > 24 {
        p.push(format!("the name {:?} is empty or too long", w.name));
    }
    if w.map.is_empty() || w.map.len() > MAP_ROWS {
        p.push(format!("{} map rows (1 to {MAP_ROWS})", w.map.len()));
    }
    for (r, row) in w.map.iter().enumerate() {
        if row.len() != COLS {
            p.push(format!("row {} is {} cells wide", r + 1, row.len()));
        }
        for &c in row {
            if !VALID.contains(&c) {
                p.push(format!("row {} has an unknown cell {:?}", r + 1, c as char));
            }
        }
    }
    for l in w.echo.iter().chain(&w.static_says).chain(&w.reaper) {
        if l.len() > 36 {
            p.push(format!("the line {l:?} is longer than 36"));
        }
    }
    for pair in [(b'P', b'p'), (b'Q', b'q')] {
        let count = |ch: u8| w.map.iter().flatten().filter(|&&c| c == ch).count();
        if count(pair.0) != count(pair.1) || count(pair.0) > 1 {
            p.push(format!(
                "portal {} needs exactly one partner",
                pair.0 as char
            ));
        }
    }
    for &(r, s) in &w.moves {
        if r >= w.map.len() || s <= 0.0 || s > 1.5 {
            p.push(format!("move={r}:{s} is not a row of the map"));
        }
    }
    let req = w.map.iter().flatten().filter(|&&c| required(c)).count();
    if w.boss.is_none() && req == 0 {
        p.push("nothing to break".into());
    }
    if w.boss.is_none() && w.static_says.is_empty() && w.echo.is_empty() {
        p.push("no one speaks before it".into());
    }
    // Every brick to break can be reached: flood from below through
    // everything the ball can break or pass, and through the portals.
    let h = w.map.len();
    let at = |r: usize, c: usize| w.map.get(r).and_then(|x| x.get(c)).copied().unwrap_or(b'.');
    let mut seen = vec![[false; COLS]; h];
    let mut todo: Vec<(usize, usize)> = Vec::new();
    for c in 0..COLS {
        if h > 0 && !blocks(at(h - 1, c)) {
            todo.push((h - 1, c));
        }
    }
    while let Some((r, c)) = todo.pop() {
        if seen[r][c] || blocks(at(r, c)) {
            continue;
        }
        seen[r][c] = true;
        let ch = at(r, c);
        if matches!(ch, b'P' | b'p' | b'Q' | b'q') {
            let other = ch ^ 0x20;
            for (rr, row) in w.map.iter().enumerate() {
                for (cc, &x) in row.iter().enumerate() {
                    if x == other {
                        todo.push((rr, cc));
                    }
                }
            }
        }
        if r > 0 {
            todo.push((r - 1, c));
        }
        if r + 1 < h {
            todo.push((r + 1, c));
        }
        if c > 0 {
            todo.push((r, c - 1));
        }
        if c + 1 < COLS {
            todo.push((r, c + 1));
        }
    }
    for r in 0..h {
        for c in 0..COLS {
            if required(at(r, c)) && !seen[r][c] {
                p.push(format!("row {} cell {} cannot be reached", r + 1, c + 1));
            }
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_is_valid_and_in_place() {
        let w = all();
        assert_eq!(w.len(), STAGES, "35 walls and 5 guardians");
        let mut names = std::collections::HashSet::new();
        for (i, d) in w.iter().enumerate() {
            let p = validate(d);
            assert!(p.is_empty(), "{} {}: {p:?}", label(i), d.name);
            assert!(names.insert(d.name.clone()), "{} is named twice", d.name);
            assert_eq!(d.boss.is_some(), is_guardian(i), "{}", d.name);
        }
        // Each zone's guardian is the right one.
        let bosses: Vec<_> = (0..5)
            .map(|z| w[z * STAGES_PER_ZONE + WALLS_PER_ZONE].boss.unwrap())
            .collect();
        assert_eq!(
            bosses,
            [
                BossK::Breacher,
                BossK::Sandglass,
                BossK::BellDaemon,
                BossK::Forkbomb,
                BossK::Static
            ]
        );
    }

    #[test]
    fn every_wall_differs_from_every_other() {
        let w = all();
        for i in 0..w.len() {
            for j in 0..i {
                assert_ne!(w[i].map, w[j].map, "{} and {}", w[i].name, w[j].name);
            }
        }
    }

    #[test]
    fn the_gimmicks_arrive_one_by_one() {
        // Where each brick or gimmick first shows up: early walls are
        // plain, later ones bring in something new.
        let w = all();
        let first = |f: &dyn Fn(&WallDef) -> bool| w.iter().position(f).unwrap_or(99);
        let has = |ch: u8| move |d: &WallDef| d.map.iter().flatten().any(|&c| c == ch);
        assert!(first(&has(b'#')) >= 2);
        assert!(first(&has(b's')) >= 5);
        assert!(first(&|d| d.wind > 0.0) >= 8);
        assert!(first(&has(b'g')) >= 8);
        assert!(first(&|d| d.dark) >= 16);
        assert!(first(&has(b'P')) >= 24);
        assert!(first(&|d| d.descend > 0) >= 24);
        for &ch in b"23#sfxm/\\bLPBgl?!" {
            assert!(first(&has(ch)) < 99, "{} is never used", ch as char);
        }
    }

    #[test]
    fn the_checker_finds_problems() {
        let open =
            parse("wall X\necho HI\nmap\n#######.#######\n...a...........\n####.###.######\n")
                .unwrap();
        assert!(validate(&open[0]).is_empty(), "{:?}", validate(&open[0]));
        let sealed = parse("wall X\necho HI\nmap\n#####a#########\n###############\n").unwrap();
        assert!(validate(&sealed[0])
            .iter()
            .any(|p| p.contains("cannot be reached")));
        let wide = parse("wall X\necho HI\nmap\naaaa\n").unwrap();
        assert!(!validate(&wide[0]).is_empty());
        assert!(parse("wall X\nopt nonsense\n").is_err());
        let portal =
            parse("wall X\necho HI\nmap\n##P############\n##a############\n####.....p.....\n")
                .unwrap();
        // The brick under the portal is reached through its partner.
        assert!(
            validate(&portal[0])
                .iter()
                .all(|p| !p.contains("cannot be reached")),
            "{:?}",
            validate(&portal[0])
        );
    }
}
