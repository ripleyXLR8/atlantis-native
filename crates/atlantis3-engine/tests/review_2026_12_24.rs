//! Fixes of the 2026-12-24 Atlantis III verification
//! (atlantis3-re `audit/native-a3-verification-2026-12-24/`), each against
//! the original's behaviour as the audit's addresses give it.
//!
//! Needs the game: `ATLANTIS3_DATA` = the installed folder.

use atlantis2_engine::script::a3::LoadData;
use atlantis2_engine::script::{Host, Script, RESUME_NOTHING};
use atlantis3_data::A3Files;

/// A host whose chapter 0 is `chapter`, films always start.
struct Rec {
    chapter: Vec<u8>,
    films: Vec<i32>,
}

impl Host for Rec {
    fn read_chapter(&mut self, _chapter: i32) -> Option<Vec<u8>> {
        Some(self.chapter.clone())
    }
    fn play_cinema(&mut self, n: i32, _fps: i32) -> bool {
        self.films.push(n);
        true
    }
}

fn script(chapter: &str) -> Option<(Script, Rec)> {
    let dir = atlantis3_data::testing::install_dir()?;
    let files = A3Files::open_dir(&dir).unwrap().0;
    let defnames = files.read("scenar/defnames.con").unwrap();
    let mut s = Script::new_a3(&defnames).unwrap();
    let mut h = Rec {
        chapter: chapter.replace('\n', "\r\n").into_bytes(),
        films: Vec::new(),
    };
    assert!(s.boot_a3(&mut h), "{:?}", s.fatal);
    Some((s, h))
}

/// Finding 0: a `/set` key missing from `#VARIABLES#` (chapi666.con's
/// `WaitForAnimO`) does not stop the script. `DefName_GetIdName`
/// (0x00460860) shows its error box and returns 0 (@ 0x00460b1e): the line
/// runs as `PERSOJOUEUR` (key 0) and the section goes on.
#[test]
fn unknown_set_key_carries_on() {
    let Some((mut s, mut h)) = script(
        "#\n/INIT\n/FININIT\n/001\n/con(Flag100=0)\n/set(WaitForAnimO=CMP_TELECOMMANDE,1)\n/set(Flag101=5)\n/000\n",
    ) else {
        return;
    };
    s.run_command(&mut h, b"(WaitForAnimO=CMP_TELECOMMANDE,1)");
    assert_eq!(s.fatal, None);
    s.run_command(&mut h, b"(Flag102=3)");
    assert_eq!(s.flags[102], 3, "the script still runs");
    assert!(s
        .warnings
        .iter()
        .any(|w| w.starts_with("DefName_GetIdName: Nom de %s inconnu")));
}

/// Finding 1: a wait line run by `RunOneCommand` leaves the resume pointer
/// in the command's dead stack copy (CINEMA @ 0x0044835e, 0x00447840
/// esp+0x10): a later `Interp_CloseInterrupt` runs nothing of the chapter
/// (before the fix: the chapter text from the command's offset, its
/// `/INIT` lines again).
#[test]
fn command_cinema_resume_point_is_not_chapter_text() {
    let Some((mut s, mut h)) =
        script("#2345678901234\n/INIT\n/set(Flag100=7)\n/FININIT\n/001\n/con(Flag999=1)\n/000\n")
    else {
        return;
    };
    assert_eq!(s.flags[100], 7);
    s.flags[100] = 0;
    s.run_command(&mut h, b"(Cinema=69,fps=25)");
    assert_eq!(h.films, [69]);
    assert_eq!(s.resume_at, RESUME_NOTHING);
    // Escape during a travel video, then its end (0x0044c620(1) then
    // `Interp_CloseInterrupt`).
    s.interrupt_lock();
    s.close_interrupt(&mut h);
    assert_eq!(s.flags[100], 0, "the chapter's /INIT did not run again");
}

fn load_data(wam: &str, monde: i32, flags: Vec<(i32, i32)>) -> LoadData {
    LoadData {
        current_cd: 1,
        wam: wam.to_string(),
        monde,
        vue: 1,
        chapter: 0,
        flags,
        objects: Vec::new(),
        subjects: Vec::new(),
        camera: None,
    }
}

/// Finding 2: the loader's per-place set-up for `interdim.wam`
/// (@ 0x0045de18..0x0045de5a → 0x0044f9c0) sets flag 897, so the first
/// view entry runs `PuzzleInterdim_Init` again; a save never holds it
/// (the entry clears it).
#[test]
fn load_in_the_interdimension_sets_its_flag() {
    let Some((mut s, mut h)) = script("#\n/INIT\n/FININIT\n") else {
        return;
    };
    assert!(s.load_a3(&mut h, &load_data("Interdim.wam", 5, vec![(26, 1)])));
    assert_eq!(s.flags[897], 1);
    // Elsewhere the file's value stays (no 0x0044b910 in the loader).
    assert!(s.load_a3(&mut h, &load_data("Hoggar.wam", 1, vec![(897, 1)])));
    assert_eq!(s.flags[897], 1);
}

/// Finding 6: the loader's last step writes the place's index into
/// flag 1010 + world (@ 0x0045e221..0x0045e24a), whatever the file held.
#[test]
fn load_writes_the_world_place_index() {
    let Some((mut s, mut h)) = script("#\n/INIT\n/FININIT\n") else {
        return;
    };
    assert!(s.load_a3(&mut h, &load_data("Hoggar.wam", 1, vec![(1011, 9)])));
    assert_eq!(s.flags[1011], 4, "hoggar's index in the place table");
}

/// Finding 7: a 3D dialog with a body video makes the warp pass into its
/// surface each tick (0x00440690 @ 0x00467690), which draws the shown
/// place animations and steps them at 15 Hz (0x00439c90): they move on
/// behind the body (before the fix their clocks froze).
#[test]
fn place_animations_move_during_a_3d_dialog() {
    use atlantis3_engine::{Game, Mode};
    let Some(dir) = atlantis3_data::testing::install_dir() else {
        return;
    };
    let mut g = Game::new(A3Files::open_dir(&dir).unwrap().0).unwrap();
    assert!(g.new_game());
    let mut t = 0.0;
    while g.mode() != Mode::Warp || g.video().is_some() {
        t += 1.0 / 30.0;
        g.step(t);
        if g.video().is_some() {
            g.finish_video();
        }
    }
    // hoggar.wam's view 5, whose slots animate (tests/spw_step.rs).
    g.run_command("(Vue=5)");
    t += 1.0 / 15.0;
    g.step(t);
    g.reload_dialogs(1);
    g.voice_model = Some(1000);
    g.start_dialog_now(10, false);
    assert_eq!(g.mode(), Mode::Dialog);
    let frames = |g: &Game| -> Vec<(String, i32)> {
        g.slots()
            .slots
            .iter()
            .filter(|s| s.shown && s.last > 1)
            .map(|s| (s.name.clone(), s.frame))
            .collect()
    };
    let before = frames(&g);
    assert!(!before.is_empty(), "animated slots in the dialog's view");
    for _ in 0..20 {
        t += 1.0 / 15.0;
        g.step(t);
    }
    assert_eq!(g.mode(), Mode::Dialog);
    assert_ne!(frames(&g), before, "the slots stepped during the dialog");
}

/// Finding 8: the dialog's `AnimHide` / `AnimShow` are HIDEPERSO's and
/// SHOWPERSO's functions (0x0045f610 / 0x0045f520), which write the show
/// table (@ 0x0045f688 / 0x0045f5fb): the boss's ids 10 and 13, hidden by
/// dialog 11 and not shown again, stay hidden in the next views.
#[test]
fn dialog_hidden_animations_stay_hidden_in_the_show_table() {
    use atlantis3_engine::{Game, Mode};
    let Some(dir) = atlantis3_data::testing::install_dir() else {
        return;
    };
    let mut g = Game::new(A3Files::open_dir(&dir).unwrap().0).unwrap();
    assert!(g.new_game());
    let mut t = 0.0;
    while g.mode() != Mode::Warp || g.video().is_some() {
        t += 1.0 / 30.0;
        g.step(t);
        if g.video().is_some() {
            g.finish_video();
        }
    }
    g.reload_dialogs(1);
    g.voice_model = Some(3);
    g.dialog_events = Some(Vec::new());
    // The boss's entities shown in the table (as a script leaves them).
    g.run_command("(ShowPerso=HOG_BOSS)");
    g.run_command("(ShowPerso=CMP_BOSS)");
    for id in [10, 13] {
        let row = g
            .script()
            .unwrap()
            .shown
            .iter()
            .find(|r| r.id == id && r.kind == 1)
            .cloned();
        assert_eq!(row.map(|r| r.shown), Some(true), "id {id}");
    }
    g.start_dialog_now(11, false);
    let mut passes = 0;
    while g.dialog_pass(true) {
        passes += 1;
        assert!(passes < 10_000);
    }
    let events = g.dialog_events.take().unwrap();
    for id in [10, 13] {
        assert!(events.contains(&format!("AnimHide({id})")), "{events:?}");
        let row = g
            .script()
            .unwrap()
            .shown
            .iter()
            .find(|r| r.id == id && r.kind == 1)
            .cloned();
        assert_eq!(row.map(|r| r.shown), Some(false), "id {id}");
    }
}
