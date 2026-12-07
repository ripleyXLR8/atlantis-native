//! *Atlantis Evolution*'s 2004 CD program (`ATLANTIS4_CD`): the
//! spaceport's patrolling guard (`cd3`, `aerogare.wam`, chapter 25), whose
//! captures the scripts time by his animation's frame
//! (`numframeperso<AEROGARDEW2W4,150` and `>…,1040` in view 2, carried
//! from view to view by `ANIM_GARDE8+=numframeperso,…` on departure and
//! `gotoframeperso=AEROGARDEW2W4,ANIM_GARDE8` on arrival). Issue #9: the
//! port caught the player on every arrival in view 2.

use std::sync::Arc;

use atlantis2_data::defnames;
use atlantis3_data::evolution2004::Evolution2004Source;
use atlantis3_data::A3Files;
use atlantis3_engine::game::{Game, Mode};

const DT: f64 = 0.04;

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

fn var(g: &Game, name: &str) -> i32 {
    g.script().and_then(|s| s.var(name)).unwrap_or(0)
}

/// The guard's shown slot's frame.
fn guard_frame(g: &Game, id: i32) -> Option<i32> {
    g.slots()
        .slots
        .iter()
        .find(|s| s.id == id && s.shown)
        .map(|s| s.frame)
}

/// A new game, then the spaceport's view 1 as chapter 26's way back
/// there and a save of the zone set it (`changecd=3`, `aerogare.wam`,
/// view 1, chapter 25).
fn spaceport() -> Option<(Game, f64, i32)> {
    let mut g = game()?;
    assert!(g.new_game());
    let mut t = 0.0;
    g.step(t);
    g.skip();
    t += 0.02;
    g.step(t);
    for c in [
        "(tangagewarp=0,0,0,0,0,0,0)",
        "(changecd=3)",
        "(changewam=aerogare.wam)",
        "(vue=1)",
        "(chapter=25)",
    ] {
        g.run_command(c);
    }
    t += DT;
    g.step(t);
    assert_eq!(g.place(), ("aerogare.wam", Some(1)));
    assert_eq!(var(&g, "TESTTIME2"), 1, "chapter 25's /INIT");
    let id = g
        .names()
        .id(defnames::PERSONNAGES, b"AEROGARDEW2W4")
        .expect("the patrolling guard") as i32;
    Some((g, t, id))
}

/// Runs `secs` of frames; true when a film started (the capture).
fn run(g: &mut Game, t: &mut f64, secs: f64) -> bool {
    let end = *t + secs;
    while *t < end {
        *t += DT;
        g.step(*t);
        if g.mode() == Mode::Video {
            return true;
        }
    }
    false
}

/// The way to view 2 clicked.
fn go_to_2(g: &mut Game, t: &mut f64) {
    *t += DT;
    g.step(*t);
    assert!(g.aim_at_zone_scan(|z: &atlantis2_data::wam::Zone| z.kind == 1 && z.value == 2));
    g.click();
}

/// Arriving in view 2 while the guard is between his frames 150 and
/// 1040 is safe: the arrival's `gotoframeperso` puts view 2's guard at
/// the frame he had in view 1 and his clock goes on from there
/// (atlantis4-cd-en-3022848 @ 0x0044fda5..0x0044fdf4); `/tim2`'s
/// `numframeperso` reads that frame (@ 0x0044bef6..0x0044bf77). He
/// catches the player only past frame 1040.
#[test]
fn spaceport_guard_catches_by_his_frame() {
    let Some((mut g, mut t, id)) = spaceport() else {
        return;
    };
    // 21 s in view 1: the guard near frame 315 (15 frames a second).
    assert!(!run(&mut g, &mut t, 21.0), "no capture in view 1");
    let before = guard_frame(&g, id).expect("the guard shown in view 1");
    assert!((300..=330).contains(&before), "frame {before}");
    go_to_2(&mut g, &mut t);
    // The move, the arrival scan: no capture.
    assert!(!run(&mut g, &mut t, 2.0), "caught on arrival in view 2");
    assert_eq!(g.place().1, Some(2));
    let after = guard_frame(&g, id).expect("the guard shown in view 2");
    assert!(
        (before..before + 40).contains(&after),
        "view 2's guard goes on from view 1's frame: {before} → {after}"
    );
    // He turns round past frame 1040, about 48 s later.
    let caught = run(&mut g, &mut t, 60.0);
    assert!(caught, "the capture past frame 1040");
    let at = guard_frame(&g, id).unwrap_or(-1);
    assert!(at > 1040, "caught at frame {at}");
}

/// Arriving in view 2 before frame 150 (`/tim2(vue=2)&(numframeperso<
/// AEROGARDEW2W4,150)`) is caught at once.
#[test]
fn spaceport_guard_catches_an_early_arrival() {
    let Some((mut g, mut t, id)) = spaceport() else {
        return;
    };
    assert!(!run(&mut g, &mut t, 2.0));
    let before = guard_frame(&g, id).expect("the guard shown in view 1");
    assert!(before < 100, "frame {before}");
    go_to_2(&mut g, &mut t);
    assert!(run(&mut g, &mut t, 3.0), "caught on arrival");
}
