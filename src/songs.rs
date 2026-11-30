//! The NIRUX IV soundtrack, composed for this game: driving C64 tunes in
//! minor keys, bouncing arpeggio chords, plucked runs and the hero's call
//! from NIRUX (D, A, up to D, then the fall) on the saw in the title, in
//! "The Call" when the Static falls, and in the ending. Each zone of the
//! siege has its own song. Voice 1 plays bass and drums, voice 2 chords or
//! an echo of the lead, voice 3 the lead.
use crate::music::{Instr, Pitch, Song, SongB, Step};
use crate::synth::Wave;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SongId {
    Title,
    Legend,
    Rim,
    Dunes,
    Crypt,
    Storage,
    Edge,
    Guardian,
    Clear,
    GameOver,
    Call,
    Ending,
}

pub const ALL: &[SongId] = &[
    SongId::Title,
    SongId::Legend,
    SongId::Rim,
    SongId::Dunes,
    SongId::Crypt,
    SongId::Storage,
    SongId::Edge,
    SongId::Guardian,
    SongId::Clear,
    SongId::GameOver,
    SongId::Call,
    SongId::Ending,
];

impl SongId {
    pub fn name(self) -> &'static str {
        match self {
            SongId::Title => "title",
            SongId::Legend => "legend",
            SongId::Rim => "rim",
            SongId::Dunes => "dunes",
            SongId::Crypt => "crypt",
            SongId::Storage => "storage",
            SongId::Edge => "edge",
            SongId::Guardian => "guardian",
            SongId::Clear => "clear",
            SongId::GameOver => "gameover",
            SongId::Call => "call",
            SongId::Ending => "ending",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            SongId::Title => "The Firewall (title theme)",
            SongId::Legend => "Siege (the prologue)",
            SongId::Rim => "Outer Rim (zone 1)",
            SongId::Dunes => "Glass Dunes (zone 2)",
            SongId::Crypt => "Cron Crypt (zone 3)",
            SongId::Storage => "Pipes and Banks (zone 4)",
            SongId::Edge => "The Edge (zone 5)",
            SongId::Guardian => "Guardian (every guardian)",
            SongId::Clear => "Wall Down (a wall cleared)",
            SongId::GameOver => "Signal Lost (game over)",
            SongId::Call => "The Call (the Static falls)",
            SongId::Ending => "The Firewall Holds (the ending)",
        }
    }
    pub fn from_name(s: &str) -> Option<SongId> {
        ALL.iter().copied().find(|i| i.name() == s)
    }
}

// Instrument numbers used by every song.
const BASS: u8 = 0;
const KICK: u8 = 1;
const SNARE: u8 = 2;
const HAT: u8 = 3;
const ARP: u8 = 4;
const LEAD: u8 = 5;
const ECHO: u8 = 6;
const PAD: u8 = 7;
const SAW: u8 = 8;
const PLUCK: u8 = 9;
const DR: [u8; 3] = [KICK, SNARE, HAT];

fn st(wave: Wave, pitch: Pitch, ticks: u8) -> Step {
    Step { wave, pitch, ticks }
}

/// The instrument set; `bright` opens the bass filter envelope wider.
fn kit(bright: f32) -> Vec<Instr> {
    use Wave::*;
    vec![
        // 0 bass: pulse through the low-pass filter, a snappy envelope.
        Instr {
            wave: Pulse,
            adsr: [0, 8, 9, 4],
            pw: 0.28,
            pwm: 0.012,
            filter: true,
            fenv: Some((3.2 * bright, 1.0, 9)),
            vol: 1.0,
            ..Default::default()
        },
        // 1 kick: a noise click, then a falling triangle.
        Instr {
            wave: Tri,
            adsr: [0, 6, 0, 2],
            prog: vec![st(Noise, Pitch::Abs(96.0), 1), st(Tri, Pitch::Abs(57.0), 1)],
            slide: -3.2,
            vol: 1.25,
            ..Default::default()
        },
        // 2 snare: noise, a pulse body, then darker noise.
        Instr {
            wave: Noise,
            adsr: [0, 7, 0, 3],
            prog: vec![
                st(Noise, Pitch::Abs(104.0), 1),
                st(Pulse, Pitch::Abs(57.0), 1),
                st(Noise, Pitch::Abs(94.0), 1),
            ],
            slide: -0.35,
            pw: 0.4,
            vol: 1.0,
            ..Default::default()
        },
        // 3 hi-hat.
        Instr {
            wave: Noise,
            adsr: [0, 3, 0, 1],
            prog: vec![st(Noise, Pitch::Abs(124.0), 1)],
            vol: 0.5,
            gate: 1,
            ..Default::default()
        },
        // 4 arpeggio chord: the shimmering SID chord.
        Instr {
            wave: Pulse,
            adsr: [0, 9, 7, 7],
            pw: 0.22,
            pwm: 0.006,
            vol: 0.62,
            ..Default::default()
        },
        // 5 lead: pulse with a slowly turning width and delayed vibrato.
        Instr {
            wave: Pulse,
            adsr: [1, 9, 10, 8],
            pw: 0.42,
            pwm: 0.004,
            vib: (14, 0.3, 8.0),
            vol: 1.1,
            ..Default::default()
        },
        // 6 echo of the lead, softer.
        Instr {
            wave: Pulse,
            adsr: [1, 9, 8, 8],
            pw: 0.3,
            pwm: 0.004,
            vib: (14, 0.3, 8.0),
            vol: 0.42,
            ..Default::default()
        },
        // 7 pad: a slow triangle.
        Instr {
            wave: Tri,
            adsr: [9, 10, 12, 10],
            vib: (30, 0.15, 10.0),
            vol: 1.1,
            ..Default::default()
        },
        // 8 saw lead for the big moments.
        Instr {
            wave: Saw,
            adsr: [1, 9, 11, 8],
            vib: (12, 0.32, 8.0),
            vol: 0.85,
            ..Default::default()
        },
        // 9 pluck: short bright pulse for runs.
        Instr {
            wave: Pulse,
            adsr: [0, 6, 4, 5],
            pw: 0.5,
            pwm: 0.01,
            vol: 0.8,
            ..Default::default()
        },
    ]
}

pub fn build(id: SongId) -> Song {
    match id {
        SongId::Title => title(),
        SongId::Legend => legend(),
        SongId::Rim => rim(),
        SongId::Dunes => dunes(),
        SongId::Crypt => crypt(),
        SongId::Storage => storage(),
        SongId::Edge => edge(),
        SongId::Guardian => guardian(),
        SongId::Clear => clear(),
        SongId::GameOver => game_over(),
        SongId::Call => call(),
        SongId::Ending => ending(),
    }
}

/// "The Firewall": D minor. Arpeggios climbing like a wall going up,
/// then the hero's call on the saw with its echo, a driving middle, a
/// plucked run along the wall and the call an octave up.
fn title() -> Song {
    let mut b = SongB::new("title", 5, kit(1.0));
    b.song.res = 0.55;
    let intro = "Dm:16 C:16 Bb:16 A:16";
    b.cutoff(0, 300.0).cutoff(63, 2300.0);
    b.groove(0, intro, "b.o.b.o.b.o.b.bo", 2, BASS, DR);
    b.groove(1, intro, "c.c.C.c.c.c.C.c.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("call");
    let call = "Dm:16 Bb:16 C:16 F:16 Dm:16 Bb:16 Gm:16 A:16";
    b.cutoff(at, 1900.0).cutoff(at + 127, 2800.0);
    b.groove(0, call, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | c6:4 e6:4 g6:8 | f6:6 e6:2 c6:8 |
         d5:4 a5:4 d6:8 | f6:4 a6:4 bb6:8 | g6:4 f6:4 d6:4 bb5:4 | a5:12 c#6:4",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    let at = b.sync("drive");
    let drive = "Bb:16 C:16 Dm:16 Dm:16 Bb:16 C:16 A:16 A7:16";
    b.cutoff(at, 2400.0);
    b.groove(0, drive, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, drive, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "f6:2 d6:2 bb5:4 f6:4 g6:4 | e6:2 c6:2 g5:4 e6:4 g6:4 | a6:6 f6:2 d6:8 | a5:4 d6:4 f6:4 a6:4 |
         bb6:4 a6:4 g6:4 f6:4 | e6:4 g6:4 c7:8 | a6:6 g6:2 e6:4 c#6:4 | e6:12 a5:4",
    );
    let at = b.sync("run");
    let run = "Dm:16 C:16 Bb:16 A:16";
    b.cutoff(at, 1200.0).cutoff(at + 63, 3000.0);
    b.groove(0, run, "K...b...S...b..o", 2, BASS, DR);
    b.groove(1, run, "c...............", 4, ARP, DR);
    b.mel(
        2,
        PLUCK,
        "d5 f5 a5 d6 f5 a5 d6 f6 a5 d6 f6 a6 d6 f6 a6 d7 |
         c5 e5 g5 c6 e5 g5 c6 e6 g5 c6 e6 g6 c6 e6 g6 c7 |
         bb4 d5 f5 bb5 d5 f5 bb5 d6 f5 bb5 d6 f6 bb5 d6 f6 bb6 |
         a6 e6 c#6 a5 e6 c#6 a5 e5 c#6 a5 e5 c#5 a5 e5 c#5 a4",
    );
    let at = b.sync("high");
    let high = "Dm:16 Bb:16 C:16 A:16";
    b.cutoff(at, 2600.0);
    b.groove(0, high, "KobobSobKobobSoS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d6:4 a6:4 d7:8 | f7:4 d7:4 bb6:8 | c7:4 e7:4 g7:8 | e7:12 c#7:4",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    b.finish()
}

/// "Siege": the prologue. A minor, slow: a pad that never settles and a
/// far-off lead, the walls creeping in.
fn legend() -> Song {
    let mut b = SongB::new("legend", 8, kit(0.7));
    b.song.res = 0.65;
    let dark = "Am:16 G:16 F:16 E:16";
    b.cutoff(0, 200.0).cutoff(64, 1200.0);
    b.groove(0, dark, "b...............", 2, BASS, DR);
    b.groove(1, dark, "c...............", 4, ARP, DR);
    b.mel(2, PAD, "e5:16 | d5:16 | c5:16 | b4:16");
    b.mark_loop();
    let at = b.sync("siege");
    let siege = "Am:16 F:16 C:16 G:16 Am:16 F:16 Dm:16 E:16";
    b.cutoff(at, 1000.0).cutoff(at + 127, 1900.0);
    b.groove(0, siege, "K.......S.......", 2, BASS, DR);
    b.mel(
        2,
        LEAD,
        "a4:4 c5:4 e5:8 | f5:4 e5:4 c5:4 r:4 | g5:4 e5:4 c5:8 | d5:6 b4:2 r:8 |
         a4:4 c5:4 e5:8 | a5:4 r:4 f5:8 | d5:4 f5:4 a5:8 | g#5:12 e5:4",
    );
    b.echo(2, 1, at, 128, 4, ECHO);
    b.finish()
}

/// "Outer Rim": E minor, zone 1. Bright and pumping, a lead that keeps
/// bouncing back like the signal off the shield.
fn rim() -> Song {
    let mut b = SongB::new("rim", 5, kit(1.1));
    b.song.res = 0.5;
    let intro = "Em:16 C:16 D:16 B:16";
    b.cutoff(0, 600.0).cutoff(63, 2400.0);
    b.groove(0, intro, "K.bbS.bbK.bbS.bb", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Em:16 C:16 D:16 Bm:16 Em:16 C:16 Am:16 B7:16";
    b.cutoff(at, 2000.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.groove(1, a, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "e5:2 r:2 e5:2 g5:2 b5:4 e6:4 | c6:4 b5:2 g5:2 e5:8 |
         f#5:2 r:2 f#5:2 a5:2 d6:4 f#6:4 | d6:4 b5:4 f#5:8 |
         e5:2 r:2 e5:2 g5:2 b5:4 e6:4 | g6:4 e6:4 c6:4 g5:4 |
         a5:4 c6:4 e6:4 a6:4 | f#6:12 d#6:4",
    );
    let at = b.sync("b");
    let bb = "C:16 D:16 Em:16 Em:16 C:16 D:16 B:16 B7:16";
    b.cutoff(at, 2700.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, bb, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        SAW,
        "g6:4 e6:4 c6:8 | a6:4 f#6:4 d6:8 | b6:6 a6:2 g6:4 e6:4 | b5:12 r:4 |
         c6:4 e6:4 g6:8 | d6:4 f#6:4 a6:8 | f#6:6 e6:2 d#6:4 b5:4 | b5:16",
    );
    b.finish()
}

/// "Glass Dunes": A with the flat second, zone 2. Swaying in three
/// against four, a dry heat and wind in the filter.
fn dunes() -> Song {
    let mut b = SongB::new("dunes", 6, kit(0.9));
    b.song.res = 0.7;
    let intro = "Am:16 Bb:16 Am:16 Bb:16";
    b.cutoff(0, 500.0).cutoff(31, 1800.0).cutoff(63, 700.0);
    b.groove(0, intro, "b..b..o.b..b..o.", 2, BASS, DR);
    b.groove(1, intro, "c.....c.....c...", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Am:16 Bb:16 Gm:16 Am:16 Dm:16 Bb:16 E:16 Am:16";
    b.cutoff(at, 1400.0)
        .cutoff(at + 63, 2600.0)
        .cutoff(at + 127, 1200.0);
    b.groove(0, a, "K..bS.obK..bS.ob", 2, BASS, DR);
    b.groove(1, a, "c..c..c.c..c..c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "a5:6 bb5:2 c6:4 e6:4 | d6:6 c6:2 bb5:8 | g5:4 bb5:4 d6:4 g6:4 | e6:12 r:4 |
         f6:6 e6:2 d6:4 a5:4 | bb5:4 d6:4 f6:8 | g#6:6 f6:2 e6:4 d6:4 | c6:4 b5:4 a5:8",
    );
    let at = b.sync("b");
    let bb = "F:16 E:16 Dm:16 E7:16";
    b.cutoff(at, 2200.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.mel(
        2,
        PLUCK,
        "a5 c6 f6 a6 f6 c6 a5 c6 f6 a6 c7 a6 f6 c6 a5 f5 |
         g#5 b5 e6 g#6 e6 b5 g#5 b5 e6 g#6 b6 g#6 e6 b5 g#5 e5 |
         a5 d6 f6 a6 f6 d6 a5 d6 f6 a6 d7 a6 f6 d6 a5 f5 |
         g#5 b5 d6 e6 g#6 b6 d7 e7 d7 b6 g#6 e6 d6 b5 g#5 e5",
    );
    b.echo(2, 1, at, 64, 2, ECHO);
    b.finish()
}

/// "Cron Crypt": C minor, zone 3. Slow bells on the pluck, a heavy step
/// in the bass, and a lead that sounds like it is lost in the dark.
fn crypt() -> Song {
    let mut b = SongB::new("crypt", 6, kit(0.75));
    b.song.res = 0.6;
    let intro = "Cm:16 Ab:16 Fm:16 G:16";
    b.cutoff(0, 300.0).cutoff(63, 1300.0);
    b.groove(0, intro, "b.......b.......", 2, BASS, DR);
    b.mel(
        1,
        PLUCK,
        "c6:4 g5:4 eb5:4 c5:4 | c6:4 ab5:4 eb5:4 c5:4 | c6:4 ab5:4 f5:4 c5:4 | b5:4 g5:4 d5:4 b4:4",
    );
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Cm:16 Ab:16 Eb:16 Bb:16 Cm:16 Ab:16 Fm:16 G7:16";
    b.cutoff(at, 1100.0).cutoff(at + 127, 1900.0);
    b.groove(0, a, "K...b.b.S...b.b.", 2, BASS, DR);
    b.groove(1, a, "c...c...c...c...", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "g5:8 c6:4 eb6:4 | ab5:8 eb6:4 c6:4 | bb5:4 g5:4 eb6:8 | d6:12 r:4 |
         g5:8 c6:4 eb6:4 | f6:4 eb6:4 c6:8 | ab5:4 c6:4 f6:8 | b5:12 d6:4",
    );
    let at = b.sync("b");
    let bb = "Fm:16 Cm:16 Ab:16 G:16";
    b.cutoff(at, 1700.0);
    b.groove(0, bb, "K.b.S.b.K.b.S.bS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "f6:4 ab6:4 c7:8 | g6:4 eb6:4 c6:8 | eb6:4 ab6:4 c7:4 eb7:4 | d7:12 b6:4",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    b.finish()
}

/// "Pipes and Banks": F sharp minor, zone 4. Busy arpeggios running
/// through the memory banks, a lead that climbs and slides.
fn storage() -> Song {
    let mut b = SongB::new("storage", 5, kit(1.0));
    b.song.res = 0.5;
    let intro = "F#m:16 D:16 E:16 C#:16";
    b.cutoff(0, 400.0).cutoff(63, 2200.0);
    b.groove(0, intro, "b.ob.ob.b.ob.obo", 2, BASS, DR);
    b.groove(1, intro, "cCcCcCcCcCcCcCcC", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "F#m:16 D:16 A:16 E:16 F#m:16 D:16 Bm:16 C#7:16";
    b.cutoff(at, 2100.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.groove(1, a, "c.C.c.C.c.C.c.C.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "f#5:2 a5:2 c#6:4 ~f#6:4 e6:4 | d6:4 a5:4 f#5:8 | e5:2 a5:2 c#6:4 ~e6:4 c#6:4 | b5:12 g#5:4 |
         f#5:2 a5:2 c#6:4 ~a6:4 g#6:4 | f#6:4 d6:4 a5:8 | b5:4 d6:4 f#6:4 b6:4 | g#6:12 e#6:4",
    );
    let at = b.sync("b");
    let bb = "D:16 E:16 F#m:16 F#m:16 D:16 E:16 C#:16 C#7:16";
    b.cutoff(at, 2600.0);
    b.groove(0, bb, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "a6:4 f#6:4 d6:8 | b6:4 g#6:4 e6:8 | c#7:6 b6:2 a6:4 f#6:4 | c#6:12 r:4 |
         d6:4 f#6:4 a6:8 | e6:4 g#6:4 b6:8 | g#6:6 f#6:2 e#6:4 c#6:4 | c#6:16",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    b.finish()
}

/// "The Edge": D minor, zone 5. Fast and fierce, the call broken up in
/// the noise and then whole again.
fn edge() -> Song {
    let mut b = SongB::new("edge", 4, kit(1.2));
    b.song.res = 0.6;
    let intro = "Dm:16 Eb:16 Dm:16 Eb:16";
    b.cutoff(0, 500.0).cutoff(63, 2600.0);
    b.groove(0, intro, "K.bbS.bbK.bbS.bS", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.C.C.C.C.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Dm:16 Eb:16 Bb:16 A:16 Dm:16 Eb:16 Gm:16 A7:16";
    b.cutoff(at, 2300.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.groove(1, a, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "d5:2 r:2 a5:2 r:2 d6:8 | eb6:4 d6:4 bb5:8 | f6:4 d6:4 bb5:4 f5:4 | e5:4 a5:4 c#6:8 |
         d6:2 r:2 a6:2 r:2 d7:8 | eb7:4 d7:4 bb6:8 | g6:4 bb6:4 d7:4 g6:4 | a6:12 c#6:4",
    );
    let at = b.sync("call");
    let call = "Dm:16 Bb:16 C:16 A:16";
    b.cutoff(at, 2800.0);
    b.groove(0, call, "KobobSobKobobSoS", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | c6:4 e6:4 g6:8 | a6:12 c#6:4",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    b.finish()
}

/// "Guardian": B minor, every guardian. Hammering bass, a chromatic
/// threat in the lead and stabbing chords.
fn guardian() -> Song {
    let mut b = SongB::new("guardian", 4, kit(1.2));
    b.song.res = 0.65;
    let intro = "Bm:16 C:16 Bm:16 C:16";
    b.cutoff(0, 700.0).cutoff(63, 2500.0);
    b.groove(0, intro, "KbbbSbbbKbbbSbSb", 2, BASS, DR);
    b.groove(1, intro, "c...c...c...c.c.", 4, ARP, DR);
    b.rest(2, 64);
    b.mark_loop();
    let at = b.sync("a");
    let a = "Bm:16 G:16 C:16 F#:16 Bm:16 G:16 Em:16 F#7:16";
    b.cutoff(at, 2300.0);
    b.groove(0, a, "KbobSbobKbobSbob", 2, BASS, DR);
    b.groove(1, a, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "b5:2 r:2 b5:2 c6:2 d6:4 f#6:4 | g6:4 f#6:4 d6:8 | e6:2 r:2 e6:2 f6:2 g6:4 c7:4 | a#6:12 f#6:4 |
         b6:2 r:2 b6:2 a6:2 f#6:4 d6:4 | g6:4 b6:4 d7:8 | e7:4 d7:4 b6:4 g6:4 | f#6:12 a#5:4",
    );
    let at = b.sync("b");
    let bb = "G:16 F#:16 Em:16 F#:16";
    b.cutoff(at, 2900.0);
    b.groove(0, bb, "KoKoSoKoKoKoSoSo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "g6:4 b6:4 d7:8 | f#6:4 a#6:4 c#7:8 | e6:4 g6:4 b6:4 e7:4 | f#7:12 c#7:4",
    );
    b.echo(2, 1, at, 64, 2, ECHO);
    b.finish()
}

/// "Wall Down": a short fanfare when a wall falls.
fn clear() -> Song {
    let mut b = SongB::new("clear", 5, kit(1.0));
    let ch = "D:16 G:8 A:8 D:16";
    b.cutoff(0, 1600.0).cutoff(47, 2600.0);
    b.groove(0, ch, "K.b.S.b.K.b.S.b.", 2, BASS, DR);
    b.groove(1, ch, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "d6:2 f#6:2 a6:4 d7:8 | b6:4 d7:4 | c#7:4 e7:4 | d7:16",
    );
    b.finish()
}

/// "Signal Lost": game over, the call falling apart.
fn game_over() -> Song {
    let mut b = SongB::new("gameover", 8, kit(0.6));
    b.song.res = 0.7;
    let ch = "Dm:16 Bb:16 Gm:16 A:16";
    b.cutoff(0, 1400.0).cutoff(63, 300.0);
    b.groove(0, ch, "b.......b.......", 2, BASS, DR);
    b.groove(1, ch, "c...............", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "d6:4 a5:4 r:8 | f5:4 d5:4 r:8 | bb4:8 a4:8 | a4:16",
    );
    b.finish()
}

/// "The Call": the moment the Static falls. The hero's call alone, then
/// with ECHO's echo, rising.
fn call() -> Song {
    let mut b = SongB::new("call", 6, kit(1.0));
    b.song.res = 0.5;
    let a = "Dm:16 Bb:16 F:16 C:16 Dm:16 Bb:16 Gm:16 A:16";
    b.cutoff(0, 900.0).cutoff(127, 2600.0);
    b.groove(0, a, "b.......o.......", 2, BASS, DR);
    b.groove(1, a, "c.......c.......", 4, ARP, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | a5:4 c6:4 f6:8 | e6:12 r:4 |
         d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | g5:4 bb5:4 d6:8 | c#6:16",
    );
    b.mark_loop();
    let at = b.sync("whole");
    let w = "D:16 G:16 A:16 D:16";
    b.cutoff(at, 2600.0);
    b.groove(0, w, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d6:4 a6:4 d7:8 | f#7:4 d7:4 b6:8 | a6:4 c#7:4 e7:8 | d7:16",
    );
    b.echo(2, 1, at, 64, 3, ECHO);
    b.finish()
}

/// "The Firewall Holds": the ending. D major at last, the call whole,
/// then a march for the credits.
fn ending() -> Song {
    let mut b = SongB::new("ending", 6, kit(1.0));
    b.song.res = 0.45;
    let intro = "D:16 Bm:16 G:16 A:16";
    b.cutoff(0, 800.0).cutoff(63, 2000.0);
    b.groove(0, intro, "b.......o.......", 2, BASS, DR);
    b.groove(1, intro, "c.c.c.c.c.c.c.c.", 4, ARP, DR);
    b.mel(2, PAD, "f#5:16 | d5:16 | b4:16 | c#5:16");
    b.mark_loop();
    let at = b.sync("a");
    let a = "Dm:16 Bb:16 F:16 C:16 D:16 G:16 A:16 D:16";
    b.cutoff(at, 1900.0).cutoff(at + 127, 2600.0);
    b.groove(0, a, "K.boS.boK.boS.bo", 2, BASS, DR);
    b.mel(
        2,
        SAW,
        "d5:4 a5:4 d6:8 | f6:4 d6:4 bb5:8 | a5:4 c6:4 f6:8 | e6:6 d6:2 c6:8 |
         d6:4 a6:4 d7:8 | b6:4 g6:4 d6:8 | e6:4 a6:4 c#7:8 | d7:16",
    );
    b.echo(2, 1, at, 128, 3, ECHO);
    let at = b.sync("march");
    let m = "G:16 A:16 F#m:16 Bm:16 G:16 A:16 D:16 D:16";
    b.cutoff(at, 2400.0);
    b.groove(0, m, "K.obS.obK.obS.oS", 2, BASS, DR);
    b.groove(1, m, "C.c.C.c.C.c.C.c.", 4, ARP, DR);
    b.mel(
        2,
        LEAD,
        "b5:4 d6:4 g6:8 | c#6:4 e6:4 a6:8 | a6:4 f#6:4 c#6:8 | d6:4 f#6:4 b6:8 |
         b6:6 a6:2 g6:4 d6:4 | c#7:6 b6:2 a6:4 e6:4 | f#6:4 a6:4 d7:8 | d7:16",
    );
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn songs_are_well_formed() {
        for &id in ALL {
            let s = build(id);
            assert!(s.problems.is_empty(), "{id:?}: {:?}", s.problems);
            assert!(s.rows() >= 32, "{id:?}");
            assert!(s.seconds() > 4.0, "{id:?}");
            assert_eq!(SongId::from_name(id.name()), Some(id));
        }
        assert!(build(SongId::Title).seconds() > 40.0);
        assert!(build(SongId::Title).loop_row.is_some());
        assert!(build(SongId::GameOver).loop_row.is_none());
        assert!(build(SongId::Clear).loop_row.is_none());
        // The call opens the title's loop, "The Call" and the ending.
        for id in [SongId::Title, SongId::Call, SongId::Ending, SongId::Edge] {
            let s = build(id);
            let notes: Vec<u8> = s.v[2]
                .iter()
                .filter_map(|c| match c {
                    crate::music::Cell::Note { note, .. } => Some(*note),
                    _ => None,
                })
                .collect();
            let call = [74u8, 81, 86, 89, 86, 82];
            assert!(notes.windows(6).any(|w| w == call), "{id:?} lacks the call");
        }
    }
}
