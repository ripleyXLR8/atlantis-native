//! *Atlantis Evolution*'s 2004 dialogs (`ATLANTIS4_CD`): the cabin's
//! `DIAL=4,off` (chapi001.con /003, the open trunk clicked) and
//! `DIAL=5,off` (/007) are voice-overs of the narrator: the voice
//! `loc\voix\gbr\AT0004 01.ogg`, the panorama, the line's text, the end at
//! the voice's end or a click, the section going on; `DIAL=16` (a `HERO`
//! line, the player perso `Hewitt`) shows a head film of `binkdial\`
//! letterboxed in the 800 × 600 surface.

use std::sync::Arc;

use atlantis2_data::defnames;
use atlantis3_data::evolution2004::Evolution2004Source;
use atlantis3_data::A3Files;
use atlantis3_engine::game::{Game, Mode};
use atlantis3_engine::px::Surface;

fn game() -> Option<Game> {
    let Some(dir) = std::env::var_os("ATLANTIS4_CD").map(std::path::PathBuf::from) else {
        atlantis3_data::testing::missing("ATLANTIS4_CD not set");
        return None;
    };
    let src = Arc::new(Evolution2004Source::new(Arc::new(
        atlantis_data::StdDir::new(&dir),
    )));
    Some(Game::new(A3Files::evolution_2004(src)).expect("the 2004 program's game"))
}

/// The cabin's view 1 after the intro, at clock `t`.
fn cabin() -> Option<(Game, f64)> {
    let mut g = game()?;
    assert!(g.new_game());
    g.step(0.0);
    g.skip();
    g.step(0.01);
    assert_eq!(g.place(), ("cabine.wam", Some(1)));
    assert_eq!(g.mode(), Mode::Warp);
    Some((g, 0.01))
}

fn object(g: &Game, name: &str) -> i32 {
    g.names()
        .id(defnames::OBJETS, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name}")) as i32
}

/// Steps 25 frames a second until `done` or `secs` passed.
fn run_until(
    g: &mut Game,
    t: &mut f64,
    secs: f64,
    mut done: impl FnMut(&mut Game) -> bool,
) -> bool {
    let end = *t + secs;
    while *t < end {
        *t += 0.04;
        g.step(*t);
        if done(g) {
            return true;
        }
    }
    false
}

#[test]
fn the_trunk_says_dialog_4() {
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    let lang = g.startup.voice_language();
    // /003: `con(clicobjet=MALLE_OUVERTE)&(flag3=1)` — the open trunk
    // clicked (the 2004 objects' clicks are the place animations' part:
    // the click's variables are set here as the click sets them).
    let id = object(&g, "MALLE_OUVERTE");
    let s = g.script_mut().unwrap();
    s.flags[3] = 1;
    assert!(s.set_var("CLICOBJET", id));
    // The click's scan (`CtrlScenarIN`): /003 runs to its `DIAL` and waits.
    g.ctrl_scenar_in();
    assert_eq!(g.dialog_2004(), Some((4, 1, true, false)));
    assert_eq!(g.mode(), Mode::Dialog);
    let m = g.dialog_2004_media().unwrap();
    assert_eq!(m.voice, format!("loc/voix/{lang}/AT000401.ogg"));
    assert!(m.voice_playing, "the voice plays");
    assert_eq!(m.head, None, "a voice-over has no head");
    assert_eq!(
        m.text,
        b"Polishing camera lenses was out of the question.".to_vec()
    );
    // The voice ends the dialog; the section goes on (/003's next lines:
    // the trunk closes, flag3 = 2).
    assert!(
        run_until(&mut g, &mut t, 20.0, |g| g.dialog_2004().is_none()),
        "the dialog did not end"
    );
    assert_eq!(g.mode(), Mode::Warp);
    t += 0.04;
    g.step(t);
    assert_eq!(
        g.script().unwrap().flags[3],
        2,
        "/003 went on after the dialog"
    );
}

#[test]
fn a_click_ends_dialog_5() {
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    let lang = g.startup.voice_language();
    g.startup.config.subtitle_on = true;
    g.run_command("(DIAL=5,off)");
    assert_eq!(g.dialog_2004(), Some((5, 1, true, false)));
    let m = g.dialog_2004_media().unwrap();
    assert_eq!(m.voice, format!("loc/voix/{lang}/AT000501.ogg"));
    assert!(m.voice_playing);
    assert!(m
        .text
        .starts_with(b"I didn't really need to pull the trunk"));
    t += 0.04;
    g.step(t);
    assert_eq!(g.mode(), Mode::Dialog);
    // The text is drawn at the flip: the screen's bottom has white pixels.
    let (w, h) = (g.width(), g.height());
    let white = |g: &Game| match g.surface() {
        Surface::Rgb565(p) => p[h * 3 / 4 * w..].iter().filter(|&&c| c == 0xffff).count(),
        Surface::Xrgb8888(p) => p[h * 3 / 4 * w..]
            .iter()
            .filter(|&&c| c & 0x00ff_ffff == 0x00ff_ffff)
            .count(),
    };
    if let Ok(dir) = std::env::var("DIALOG_2004_PNG") {
        write_ppm(&g, &std::path::Path::new(&dir).join("dialog5.ppm"));
    }
    assert!(white(&g) > 100, "the subtitle is drawn");
    // A click: past the last line, the dialog closes.
    g.click();
    t += 0.04;
    g.step(t);
    assert_eq!(g.dialog_2004(), None);
    assert_eq!(g.mode(), Mode::Warp);
}

#[test]
fn a_hero_line_shows_his_head() {
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    assert_eq!(g.player_2004(), "Hewitt");
    g.run_command("(DIAL=16)");
    assert_eq!(g.dialog_2004(), Some((16, 1, false, false)));
    assert_eq!(g.mode(), Mode::Dialog);
    let m = g.dialog_2004_media().unwrap();
    assert_eq!(m.text, b"Aw shoot! Ouch!".to_vec());
    let (head, first) = m.head.expect("Hewitt's head film");
    assert!(
        [
            "binkdial/hh0000.bik",
            "binkdial/hh0001.bik",
            "binkdial/hh0002.bik"
        ]
        .contains(&head.as_str()),
        "{head}"
    );
    // The head plays at 15 frames a second.
    t += 0.5;
    g.step(t);
    let (_, later) = g.dialog_2004_media().unwrap().head.unwrap();
    assert_ne!(later, first);
    // Letterboxed: the top rows black, the head's rows not all black.
    let (w, h) = (g.width(), g.height());
    let row_black = |g: &Game, y: usize| match g.surface() {
        Surface::Rgb565(p) => p[y * w..(y + 1) * w].iter().all(|&c| c == 0),
        Surface::Xrgb8888(p) => p[y * w..(y + 1) * w].iter().all(|&c| c & 0xffffff == 0),
    };
    assert!(row_black(&g, 2));
    assert!(
        (h / 4..h / 2).any(|y| !row_black(&g, y)),
        "the head is drawn"
    );
    if let Ok(dir) = std::env::var("DIALOG_2004_PNG") {
        let path = std::path::Path::new(&dir).join("dialog16.ppm");
        write_ppm(&g, &path);
    }
    // Clicks end it.
    for _ in 0..3 {
        g.click();
        t += 0.04;
        g.step(t);
    }
    assert_eq!(g.dialog_2004(), None);
    assert_eq!(g.mode(), Mode::Warp);
}

/// The screen as a PPM (tests' screenshots).
fn write_ppm(g: &Game, path: &std::path::Path) {
    let (w, h) = (g.width(), g.height());
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    match g.surface() {
        Surface::Rgb565(p) => {
            for &c in p {
                let c = u32::from(c);
                out.extend([
                    ((c >> 11) << 3) as u8,
                    (((c >> 5) & 63) << 2) as u8,
                    ((c & 31) << 3) as u8,
                ]);
            }
        }
        Surface::Xrgb8888(p) => {
            for &c in p {
                out.extend(rgb(c));
            }
        }
    }
    std::fs::write(path, out).unwrap();
}

/// Every `DIAL=` of the CD's scripts names dialogs of `dial.txt` whose
/// speakers load, and each of their lines has its voice; `PLAYERNAME` is a
/// variable and every name it is set to is a player perso.
#[test]
fn every_dial_of_the_scripts() {
    use atlantis3_data::evolution2004_dialog::{
        is_player, parse_com_2004, parse_info_2004, voice_name, DialOptions, Dialogs2004,
    };
    let Some(g) = game() else { return };
    assert!(g.script().unwrap().var("PLAYERNAME").is_some());
    let dir = std::path::PathBuf::from(std::env::var_os("ATLANTIS4_CD").unwrap());
    let scenar = dir.join("cd0/datas/Scenar");
    let read = |p: &std::path::Path| std::fs::read(p).unwrap();
    let info = parse_info_2004(&read(&scenar.join("info.txt")));
    let dial = atlantis3_data::dialog::parse_dial_2004(&read(
        &dir.join("cd0/datas/loc/text/gbr/Dial.txt"),
    ));
    let com = parse_com_2004(&read(&scenar.join("com.txt")));
    let d = Dialogs2004::build(info, &dial, &com);
    assert_eq!(d.issues, vec![], "every dial.txt and com.txt line loads");
    let voices: std::collections::HashSet<String> =
        std::fs::read_dir(dir.join("cd0/datas/loc/voix/gbr"))
            .unwrap()
            .map(|e| {
                e.unwrap()
                    .file_name()
                    .to_string_lossy()
                    .to_ascii_lowercase()
            })
            .collect();
    let (mut dials, mut lines, mut missing) = (0, 0, Vec::new());
    let mut names = std::collections::BTreeSet::new();
    for e in std::fs::read_dir(&scenar).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| !x.eq_ignore_ascii_case("con")) {
            continue;
        }
        let text = read(&p);
        for line in text.split(|&c| c == b'\n') {
            let l = line.to_ascii_lowercase();
            if let Some(i) = l.windows(11).position(|w| w == b"playername=") {
                let name: Vec<u8> = line[i + 11..]
                    .iter()
                    .copied()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect();
                names.insert(String::from_utf8(name).unwrap());
            }
            let Some(i) = l.windows(5).position(|w| w == b"dial=") else {
                continue;
            };
            let o = DialOptions::parse(&line[i + 5..]);
            assert!(!o.numbers.is_empty(), "{}", String::from_utf8_lossy(line));
            for n in o.numbers {
                dials += 1;
                assert!(d.count(n) > 0, "dialog {n} of {p:?} is not in dial.txt");
                for l in 1..=d.count(n) {
                    lines += 1;
                    assert!(d.entry(n, l).is_some(), "dialog {n} line {l}");
                    if !voices.contains(&voice_name(n, l).to_ascii_lowercase()) {
                        missing.push((n, l));
                    }
                }
            }
        }
    }
    assert!(dials > 500, "{dials}");
    assert!(
        missing.is_empty(),
        "{} of {lines} voices missing: {missing:?}",
        missing.len()
    );
    for n in &names {
        assert!(is_player(n), "PLAYERNAME={n}");
    }
}

/// `DIAL=161` (chapi012 /001, the lizard clicked at `grottex.wam`): line 2's
/// speaker `Batracien` has `[Spw]`, `[IdText] LEZARD`, `[Neutre] 3`
/// (info.txt): no head film; FUN_0046d3f0 shows the `LEZARD` slot playing
/// animation 3 (the others of `LEZARD` hidden) and `Perform` draws the
/// panorama in rows 76 .. h − 77 of the back buffer, black above and
/// below (FUN_00444870 with 0x4c).
#[test]
fn a_spw_speaker_shows_its_place_animation() {
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    for c in ["(changecd=2)", "(changewam=grottex.wam)", "(chapter=12)"] {
        g.run_command(c);
    }
    let lezard = g
        .names()
        .id(defnames::PERSONNAGES, b"LEZARD")
        .expect("LEZARD") as i32;
    // The view with the lizard's slot of animation 3.
    let mut view = None;
    for v in 1..40 {
        if g.wam().view(v).is_none() {
            continue;
        }
        g.run_command(&format!("(vue={v})"));
        t += 0.04;
        g.step(t);
        if g.mode() != Mode::Warp {
            continue;
        }
        if g.slots()
            .slots
            .iter()
            .any(|s| s.kind == 1 && s.id == lezard && s.state.anim == 3)
        {
            view = Some(v);
            break;
        }
    }
    let Some(view) = view else {
        panic!("no grottex view with LEZARD's animation 3");
    };
    g.run_command("(DIAL=161)");
    assert_eq!(g.dialog_2004(), Some((161, 1, false, false)));
    assert!(!g.dialog_2004_spw(), "line 1 is HERO's");
    g.click();
    t += 0.04;
    g.step(t);
    assert_eq!(g.dialog_2004().map(|d| d.1), Some(2), "view {view}");
    assert!(g.dialog_2004_spw());
    assert!(g.dialog_2004_media().unwrap().head.is_none());
    let shown: Vec<u32> = g
        .slots()
        .slots
        .iter()
        .filter(|s| s.kind == 1 && s.id == lezard && s.shown)
        .map(|s| s.state.anim)
        .collect();
    assert_eq!(shown, vec![3]);
    t += 0.04;
    g.step(t);
    let (w, h) = (g.width(), g.height());
    let black = |g: &Game, y: usize| match g.surface() {
        Surface::Rgb565(p) => p[y * w..(y + 1) * w].iter().all(|&c| c == 0),
        Surface::Xrgb8888(p) => p[y * w..(y + 1) * w].iter().all(|&c| c & 0xff_ffff == 0),
    };
    assert!(black(&g, 0) && black(&g, 75) && black(&g, h - 76));
    assert!(!black(&g, h / 2));
}

/// The frames of dialog `n` line `l`'s voice (the last page's granule).
fn voice_frames(g: &Game, n: i32, l: i32) -> u64 {
    let dir = std::path::PathBuf::from(std::env::var_os("ATLANTIS4_CD").unwrap());
    let lang = g.startup.voice_language();
    let path = dir.join(format!("cd0/datas/loc/voix/{lang}/AT{n:04}{l:02}.ogg"));
    atlantis3_engine::music2004::ogg_frames(&std::fs::read(path).unwrap())
}

/// Issue #10: `Perform` (FUN_0046dfa0 @ 0x0046e417) ends a line when
/// `FSOUND_IsPlaying(7)` is false, that is once the voice's last frame has
/// played, however late it started. Here the sound output starts the
/// voice 0.3 s after the line (a slow frame, the output's buffer): the line
/// lasts until every frame of the voice has played. (The port ended it at
/// the voice's length on the game's clock, and stopped the channel with
/// 0.3 s of it unplayed.)
#[test]
fn a_late_output_plays_the_whole_voice() {
    use atlantis3_engine::audio::CHANNEL_VOICE;
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    g.run_command("(DIAL=5,off)");
    assert_eq!(g.dialog_2004(), Some((5, 1, true, false)));
    let frames = voice_frames(&g, 5, 1);
    let start = t;
    let mut late = 0.3f64;
    let mut played = 0;
    while g.dialog_2004().is_some() {
        assert!(t < start + 30.0, "the dialog did not end");
        played = g.audio.played(CHANNEL_VOICE).unwrap_or(played);
        t += 0.04;
        g.step(t);
        // The output: 0.04 s a step, less what is still late.
        let skip = late.min(0.04);
        late -= skip;
        let n = ((0.04 - skip) * 44100.0).round() as usize;
        if n > 0 {
            g.audio.play_silently(n, 44100);
        }
    }
    assert_eq!(
        played, frames,
        "the whole voice played before the line ended"
    );
    assert!(t - start >= 0.3 + frames as f64 / 44100.0);
}

/// Without a sound output nothing moves the channel on: the line ends when
/// the voice's length has passed on the game's clock.
#[test]
fn without_an_output_a_line_lasts_its_voice() {
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    g.run_command("(DIAL=5,off)");
    let secs = voice_frames(&g, 5, 1) as f64 / 44100.0;
    let start = t;
    assert!(run_until(&mut g, &mut t, 30.0, |g| g
        .dialog_2004()
        .is_none()));
    assert!(
        t - start >= secs && t - start < secs + 0.1,
        "{} for {secs}",
        t - start
    );
}

/// A light dialog's voice is one whole sample in the original (channel 7,
/// `FSOUND_Sample_Load` @ 0x0046def3) that plays on while the light pass
/// FUN_00476320 is skipped during a turn: the stream is fed every frame,
/// so the voice does not run dry 0.5 s into a turn.
#[test]
fn a_light_voice_plays_on_during_a_turn() {
    use atlantis3_engine::audio::CHANNEL_VOICE;
    let Some((mut g, mut t)) = cabin() else {
        return;
    };
    g.run_command("(dial=153,light)");
    let (n, line, _, light) = g.dialog_2004().expect("the light dialog");
    assert!(light);
    let frames = voice_frames(&g, n, line);
    let (yaw, _) = g.angles_deg();
    g.run_command(&format!("(anglewarpx={})", (yaw as i32 + 180) % 360));
    g.run_command("(INITRECALAGE=1)");
    assert!(g.turning());
    let secs = (frames as f64 / 44100.0 - 0.2).min(1.5);
    assert!(secs > 0.8, "a voice of {frames} frames");
    let start = t;
    while t < start + secs {
        t += 0.04;
        g.step(t);
        g.audio.play_silently(1764, 44100);
        assert!(g.turning(), "the turn ended at {}", t - start);
    }
    let played = g.audio.played(CHANNEL_VOICE).expect("the voice's channel");
    assert!(
        played as f64 >= (secs - 0.1) * 44100.0,
        "{played} frames played in {secs} s"
    );
}
