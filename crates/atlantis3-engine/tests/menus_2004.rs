//! *Atlantis Evolution*'s 2004 program's start-up, menus and saves
//! (`ATLANTIS4_CD`; atlantis4-re `subsystems/cd2004-menus.md`): the logos
//! (FUN_0045e970) then the start page (FUN_00457850); player 1's new game
//! from it (chapter 0, the cabin); Escape's in-game menu (FUN_00459ea0), a
//! save in the cabin (FUN_0045c4b0 → FUN_0045f080) and its load from the
//! load page (FUN_00458b30 → FUN_00460b50) bringing the view, the flags,
//! the variables, the bag and the music back; the options' subtitle toggle
//! and `Atlantis4.cfg`'s writer (FUN_0040c940).
//!
//! With `ATLANTIS4_SHOTS=<folder>` the start page and the save list are
//! written there as PNG.

use std::sync::Arc;

use atlantis3_data::evolution2004::Evolution2004Source;
use atlantis3_data::A3Files;
use atlantis3_engine::game::{Game, Mode};
use atlantis3_engine::menu::{
    PAGE_LOAD, PAGE_MAIN, PAGE_OPTIONS, PAGE_SAVE, PAGE_START, PAGE_VOLUMES,
};
use atlantis3_engine::music2004::Fade;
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

fn shot(g: &Game, name: &str) {
    let Some(dir) = std::env::var_os("ATLANTIS4_SHOTS") else {
        return;
    };
    let (w, h) = (g.width(), g.height());
    let png = match g.surface() {
        Surface::Rgb565(s) => atlantis2_engine::png::encode_rgb565(s, w, h),
        Surface::Xrgb8888(s) => atlantis2_engine::png::encode_xrgb8888(s, w, h),
    };
    let path = std::path::Path::new(&dir).join(name);
    std::fs::write(&path, png).expect("the screenshot");
    eprintln!("screenshot {}", path.display());
}

/// A point of the screen where a click on page `page` hits `name`.
fn point_of(g: &Game, page: u8, name: &[u8]) -> (i32, i32) {
    let p = g.menus().get(page).expect("the page");
    for y in (0..g.height() as i32).step_by(3) {
        for x in (0..g.width() as i32).step_by(3) {
            if p.clicked((x, y)) == Some(name) && p.hit((x, y)).is_some() {
                return (x, y);
            }
        }
    }
    panic!("{} not on the page", String::from_utf8_lossy(name));
}

/// A click (press, then release) on `name` of the page shown, with the
/// frames around it.
fn click_on(g: &mut Game, t: &mut f64, name: &[u8]) {
    let page = g.menu_page().expect("a menu page").0;
    let (x, y) = point_of(g, page, name);
    g.set_pointer(x, y);
    *t += 0.02;
    g.step(*t);
    g.click();
    *t += 0.02;
    g.step(*t);
    g.release();
    *t += 0.02;
    g.step(*t);
}

fn frames(g: &mut Game, t: &mut f64, n: usize) {
    for _ in 0..n {
        *t += 0.02;
        g.step(*t);
    }
}

/// The logos (`logos.txt`: `logoTAC.bik`, `logoAIE.bik`, `logo.bik` from
/// `loc\bink\gbr\`), each ended by a skip, then the start page in loop
/// mode 7 with the player 0.
fn to_start_page(g: &mut Game, t: &mut f64) {
    g.start_logos_2004();
    g.step(*t);
    for want in ["logoTAC.bik", "logoAIE.bik", "logo.bik"] {
        assert_eq!(g.film_2004().map(|f| f.0), Some(want));
        assert_eq!(g.mode(), Mode::Video);
        frames(g, t, 3);
        g.skip();
        *t += 0.02;
        g.step(*t);
    }
    assert!(!g.logos_running_2004());
    assert_eq!(g.menu_page(), Some((PAGE_START, 0)));
}

#[test]
fn the_start_up_reaches_the_start_page() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    to_start_page(&mut g, &mut t);
    let p = g.menus().get(PAGE_START).unwrap();
    let names: Vec<&[u8]> = p.items.iter().map(|it| &it.el.nomref[..]).collect();
    assert_eq!(
        names,
        [
            &b"FOND"[..],
            b"BT_LOAD1",
            b"BT_LOAD2",
            b"BT_LOAD3",
            b"BT_LOAD4",
            b"BT_LOAD5",
            b"BT_QUIT"
        ]
    );
    assert!(p.items.iter().all(|it| it.bank.is_some()));
    // The pointer away from the buttons: everything at rest.
    g.set_pointer(5, 5);
    frames(&mut g, &mut t, 2);
    let d = &g.menus().draws;
    assert_eq!(d.len(), 7);
    assert_eq!(
        (d[1].bank.as_str(), d[1].frame, d[1].pos),
        ("ng_btna_", 0, Some((310, 257)))
    );
    shot(&g, "a4cd_start_page.png");
    // Hovered: a `BT_ANIME3` plays its frames from 2.
    let (x, y) = point_of(&g, PAGE_START, b"BT_LOAD1");
    g.set_pointer(x, y);
    frames(&mut g, &mut t, 2);
    assert!(g.menus().draws[1].frame >= 2, "{:?}", g.menus().draws[1]);
}

#[test]
fn new_game_save_and_load_from_the_menus() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    to_start_page(&mut g, &mut t);
    // Escape on the start page with no player: the in-game menu with
    // `BT_LOAD`, `BT_SAVE` and `BT_BACK` off (FUN_0042c560).
    g.escape();
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_MAIN));
    let p = g.menus().get(PAGE_MAIN).unwrap();
    let k = p.find(b"BT_SAVE").unwrap();
    assert!(!p.items[k].el.clickable);
    click_on(&mut g, &mut t, b"BT_QUIT");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_START));

    // Player 1, no save: chapter 0 (`cinema=INTRO`, skipped), the cabin.
    click_on(&mut g, &mut t, b"BT_LOAD1");
    assert_eq!(g.player(), 1);
    assert_eq!(g.film_2004().map(|f| f.0), Some("intro.bik"));
    g.skip();
    frames(&mut g, &mut t, 2);
    assert_eq!(g.mode(), Mode::Warp);
    assert_eq!(g.place(), ("cabine.wam", Some(1)));
    let couches: Vec<String> = g.music2004.slots.iter().map(|s| s.name.clone()).collect();
    assert!(couches[0].ends_with("muzik20.mls"), "{couches:?}");

    // A state to save: a flag, a variable, an object in the bag.
    let obj = 3;
    {
        let s = g.script_mut().unwrap();
        s.flags[1234] = 77;
        s.vars[250] = -5;
        let world = s.a3.world;
        s.bag.push(atlantis2_engine::script::BagEntry {
            sprite: 0,
            id: obj,
            world,
        });
    }
    let bag: Vec<i32> = g.script().unwrap().bag.iter().map(|e| e.id).collect();
    assert!(bag.contains(&obj));
    // chapi001's `/INIT`: the show / hide rows (the hide table) and
    // `disablezone=POSE_MALLE` (one zone table row, state 0).
    let rows = g.script().unwrap().shown.len();
    assert!(rows >= 4, "{rows}");
    assert_eq!(g.zone_table_2004().len(), 1);
    assert_eq!(g.zone_table_2004()[0].etat, 0);
    // Escape: the in-game menu (the screen captured), `BT_SAVE`, `BT_YES`.
    g.escape();
    assert_eq!(g.menu_page(), Some((PAGE_MAIN, 0)));
    click_on(&mut g, &mut t, b"BT_SAVE");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_SAVE));
    frames(&mut g, &mut t, 2);
    shot(&g, "a4cd_save_page.png");
    click_on(&mut g, &mut t, b"BT_YES");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_MAIN));
    let saved = g.take_written_saves();
    let names: Vec<&str> = saved.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["game1_1.sav", "spr_1024/game1_1.sav.spr"]);
    let text = String::from_utf8_lossy(&saved[0].1).into_owned();
    assert!(text.starts_with("CurrentCD = 1\nDateAndTime = "), "{text}");
    assert!(text.contains("\nWam = cabine.wam\n"), "{text}");
    assert!(text.contains("\n1234 = 77\n"));
    assert!(
        text.contains(&format!("\nNBObjet = {}\n", bag.len())),
        "{text}"
    );
    assert!(
        text.contains(&format!("\nNBSpwHideTable = {rows}\nId = ")),
        "{text}"
    );
    assert!(text.contains("\nNBZoneTable = 1\nId = "), "{text}");
    assert!(text.contains("\nEtat = 0\nSprPleinEcran = \n"), "{text}");
    assert!(saved[1].1.starts_with(b"SPRCRYO1"));

    // Back to the game; the state changed.
    click_on(&mut g, &mut t, b"BT_BACK");
    assert_eq!(g.mode(), Mode::Warp);
    {
        let s = g.script_mut().unwrap();
        s.flags[1234] = 0;
        s.vars[250] = 0;
        s.bag.clear();
    }
    let malle = g
        .names()
        .id(atlantis2_data::defnames::OBJETS, b"MALLE_FERME")
        .unwrap() as i32;
    let malle_shown = |g: &Game| {
        g.script()
            .unwrap()
            .shown
            .iter()
            .find(|r| r.id == malle && r.kind == 2)
            .map(|r| r.shown)
    };
    assert_eq!(malle_shown(&g), Some(true));
    g.run_command("(enablezone=POSE_MALLE)");
    g.run_command("(hideobjet=MALLE_FERME)");
    assert_eq!(malle_shown(&g), Some(false));
    assert_eq!(g.zone_table_2004()[0].etat, 1);
    // Escape, `BT_LOAD`, the list (one save), `SAVE1`.
    g.escape();
    click_on(&mut g, &mut t, b"BT_LOAD");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_LOAD));
    frames(&mut g, &mut t, 3);
    let list: Vec<&str> = g.menus().list().map(|(n, _)| n).collect();
    assert_eq!(list, ["game1_1.sav"]);
    shot(&g, "a4cd_load_page.png");
    let opened = g.music2004_opened.len();
    click_on(&mut g, &mut t, b"SAVE1");
    frames(&mut g, &mut t, 2);
    assert_eq!(g.mode(), Mode::Warp);
    assert_eq!(g.place(), ("cabine.wam", Some(1)));
    // The hide table and the zone table from the file (FUN_00460b50
    // @ 0x00463037.., @ 0x00463873..): MALLE_FERME's row shown again,
    // POSE_MALLE disabled again.
    assert_eq!(malle_shown(&g), Some(true));
    assert_eq!(g.script().unwrap().shown.len(), rows);
    assert_eq!(g.zone_table_2004().len(), 1);
    assert_eq!(g.zone_table_2004()[0].etat, 0);
    let pose = g
        .wam()
        .places
        .iter()
        .flat_map(|p| p.views.iter())
        .flat_map(|v| v.zones.iter())
        .find(|z| z.name.as_deref() == Some("POSE_MALLE"))
        .unwrap()
        .kind;
    assert!(pose >= 88888, "{pose}");
    let s = g.script().unwrap();
    assert_eq!((s.flags[1234], s.vars[250]), (77, -5));
    assert_eq!(s.bag.iter().map(|e| e.id).collect::<Vec<_>>(), bag);
    let couches: Vec<String> = g.music2004.slots.iter().map(|s| s.name.clone()).collect();
    assert!(couches[0].ends_with("muzik20.mls"), "{couches:?}");
    // The loader cut every couche (FUN_00431d10(0) @ 0x00460cdd) before
    // the `/INIT` ran: its three lists start again from their first
    // track, muzik20 with its 3 s fade-in from 0.
    assert_eq!(
        g.music2004_opened[opened..],
        [
            "music/muzik20.ogg",
            "music/muzik21.ogg",
            "music/muzik24.ogg"
        ]
    );
    assert_eq!(g.music2004.slots[0].fade, Fade::Up);
    assert!(
        g.music2004.slots[0].cur < 10.0,
        "{}",
        g.music2004.slots[0].cur
    );
    // The in-game menu's `BT_QUIT`: the start page cuts the music on its
    // first pass (@ 0x004578a0).
    g.escape();
    // The button hovered first (the menu's first frames after the
    // Escape).
    let (x, y) = point_of(&g, PAGE_MAIN, b"BT_QUIT");
    g.set_pointer(x, y);
    frames(&mut g, &mut t, 2);
    click_on(&mut g, &mut t, b"BT_QUIT");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_START));
    frames(&mut g, &mut t, 1);
    assert!(g
        .music2004
        .slots
        .iter()
        .all(|s| !s.stream && s.volume == 0.0));
}

/// Drags `slider` of the volumes page until it shows `frame`.
fn drag_to(g: &mut Game, t: &mut f64, slider: &[u8], frame: i32) {
    let (x0, y) = point_of(g, PAGE_VOLUMES, slider);
    let w = g.width() as i32;
    for x in (0..w).map(|d| (x0 + d) % w) {
        let on = g.menus().get(PAGE_VOLUMES).unwrap().clicked((x, y)) == Some(slider);
        if !on {
            continue;
        }
        g.set_pointer(x, y);
        g.click();
        *t += 0.02;
        g.step(*t);
        g.release();
        *t += 0.02;
        g.step(*t);
        let p = g.menus().get(PAGE_VOLUMES).unwrap();
        if p.items[p.find(slider).unwrap()].frame == frame {
            return;
        }
    }
    panic!("{} never at frame {frame}", String::from_utf8_lossy(slider));
}

/// The volumes page's sliders (FUN_0045a230): voices and effects take the
/// exact x87 product `frame × 6.6666665` truncated (19 at frame 3), music
/// and master keep it as a float, rounded toward zero once a warp frame
/// left the control word 0x0e7f (19.999998 at frame 3), the cfg its `ftol`.
#[test]
fn the_volume_sliders_store_the_x87_products() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    assert!(g.new_game());
    g.skip();
    frames(&mut g, &mut t, 2);
    assert_eq!(g.mode(), Mode::Warp);
    g.escape();
    let (x, y) = point_of(&g, PAGE_MAIN, b"BT_OUTIL");
    g.set_pointer(x, y);
    frames(&mut g, &mut t, 2);
    click_on(&mut g, &mut t, b"BT_OUTIL");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_VOLUMES));
    frames(&mut g, &mut t, 1);
    drag_to(&mut g, &mut t, b"SL_VOICE", 3);
    assert_eq!(g.startup.config.voices_volume, 19);
    drag_to(&mut g, &mut t, b"SL_SFX", 6);
    assert_eq!(g.startup.config.sfx_volume, 39);
    drag_to(&mut g, &mut t, b"SL_MUSIC", 3);
    assert_eq!(g.music2004.music, 19.999_998);
    assert_eq!(g.startup.config.music_volume, 19);
    drag_to(&mut g, &mut t, b"SL_MASTER", 1);
    assert_eq!(g.music2004.global, 6.666_666_5);
    assert_eq!(g.music2004.music, 19.999_998);
    assert_eq!(g.startup.config.global_volume, 6);
}

#[test]
fn the_options_toggle_the_subtitles_and_write_the_cfg() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    assert!(g.new_game());
    g.skip();
    frames(&mut g, &mut t, 2);
    let on = g.startup.config.subtitle_on;
    g.escape();
    click_on(&mut g, &mut t, b"BT_OPTION");
    assert_eq!(g.menu_page(), Some((PAGE_OPTIONS, 0)));
    // The options are set up in sub-state 0: `BT_TITRE` at 2 when on.
    frames(&mut g, &mut t, 1);
    let p = g.menus().get(PAGE_OPTIONS).unwrap();
    let k = p.find(b"BT_TITRE").unwrap();
    assert_eq!(p.items[k].frame, if on { 2 } else { 0 });
    click_on(&mut g, &mut t, b"BT_TITRE");
    assert_eq!(g.startup.config.subtitle_on, !on);
    click_on(&mut g, &mut t, b"BT_BACK");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_MAIN));
    // Every click of the in-game menu writes `Atlantis4.cfg`.
    click_on(&mut g, &mut t, b"BT_OPTION");
    let cfg = g
        .menus()
        .cfg_written
        .clone()
        .expect("Atlantis4.cfg written");
    let text = String::from_utf8_lossy(&cfg);
    assert_eq!(text.contains("SubTitleOn\t\t= false\r\n"), on, "{text}");
    let back = atlantis3_data::evolution2004_cfg::Config::parse(&cfg);
    assert_eq!(back.subtitle_on, !on);
}

/// The cabin after player 1's new game from the start page.
fn cabin_from_the_start_page(g: &mut Game, t: &mut f64) {
    to_start_page(g, t);
    click_on(g, t, b"BT_LOAD1");
    assert_eq!(g.film_2004().map(|f| f.0), Some("intro.bik"));
    g.skip();
    frames(g, t, 2);
    assert_eq!(g.place(), ("cabine.wam", Some(1)));
}

/// The load page's save (atlantis4-cd-en-3022848 @ 0x0045924e..0x00459265)
/// resets the flags, `GAMEOVER`, the bag and the dialog table before the
/// loader FUN_00460b50, which runs the chapter's `/INIT` before it sets
/// the file's flags: chapi019's `/con(flag107=0)` starts `chel.mls` even
/// when the game left had flag 107 set.
#[test]
fn the_load_page_resets_the_flags_before_the_loader() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    cabin_from_the_start_page(&mut g, &mut t);
    // A save of chapter 19 at chel.wam view 1 (disc 3), flag 107 = 0.
    let name = g.quick_save_now(1);
    let text = String::from_utf8_lossy(g.saved(&name).unwrap()).into_owned();
    let text = text
        .replace("CurrentCD = 1\n", "CurrentCD = 3\n")
        .replace("\nWam = cabine.wam\n", "\nWam = chel.wam\n")
        .replace("\nChapitre = 1\n", "\nChapitre = 19\n");
    assert!(text.contains("\nWam = chel.wam\n") && text.contains("\nChapitre = 19\n"));
    g.insert_save("game1_1.sav", text.into_bytes());
    // The game left: night (flag 107 = 1).
    g.script_mut().unwrap().flags[107] = 1;
    g.escape();
    click_on(&mut g, &mut t, b"BT_LOAD");
    frames(&mut g, &mut t, 3);
    click_on(&mut g, &mut t, b"SAVE1");
    frames(&mut g, &mut t, 2);
    assert_eq!(g.place().0, "chel.wam");
    let couche = g.music2004.slots[0].name.clone();
    assert!(couche.ends_with("chel.mls"), "{couche}");
    assert_eq!(g.script().unwrap().flags[107], 0);
}

/// A player of the start page (FUN_00457850 @ 0x004579d2..0x004579e6, the
/// same in every player's branch) resets the flags, `GAMEOVER`, the bag,
/// the dialog table and empties the followers' list (FUN_0043d710) before
/// the load or the new game: Miranda does not follow into a new game.
#[test]
fn a_new_game_from_the_start_page_has_no_followers() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    cabin_from_the_start_page(&mut g, &mut t);
    g.run_command("(ADDSUIVEUR=MIRANDA)");
    assert_eq!(g.followers_2004().len(), 1);
    g.escape();
    click_on(&mut g, &mut t, b"BT_QUIT");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_START));
    // Player 2, no save: the new game at chapter 999.
    click_on(&mut g, &mut t, b"BT_LOAD2");
    assert_eq!(g.player(), 2);
    assert!(g.followers_2004().is_empty());
}

/// A start page's new game clears the variables and the flags
/// (@ 0x00457ae0..0x00457b51) before it goes back to the game
/// (FUN_00456ad0 @ 0x00457b57, `Interp_CloseInterrupt(1)`): a section that
/// waited when the player quit goes on on the cleared state, and what it
/// writes stays in the new game.
#[test]
fn a_new_game_resumes_the_waiting_section_after_its_resets() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    cabin_from_the_start_page(&mut g, &mut t);
    let text = b"/INIT\r\n/FININIT\r\n\r\n/001\r\n/con(flag5=0)\r\n/set(flag7=3)\r\n\
                 /set(waitforflag=1000)\r\n/set(flag6=1)\r\n/000\r\n";
    assert!(g.script_mut().unwrap().set_chapter_text(text));
    g.ctrl_scenar_in();
    assert!(g.script().unwrap().resume_pending, "the section waits");
    g.escape();
    click_on(&mut g, &mut t, b"BT_QUIT");
    assert_eq!(g.menu_page().map(|p| p.0), Some(PAGE_START));
    click_on(&mut g, &mut t, b"BT_LOAD2");
    let s = g.script().unwrap();
    assert_eq!(s.flags[6], 1, "the tail's write kept");
    assert_eq!(s.flags[7], 0, "the old game's flag cleared");
}

/// The 2004 click sound is played directly (FUN_00426e40 @ 0x004272f4..
/// 0x004273e7), not through `RunOneCommand`: nothing is queued behind a
/// section that waits while the menu is open (@ 0x00447a38), so the
/// in-game menu's `BT_BACK` (`Interp_CloseInterrupt(1)`) runs its tail.
#[test]
fn a_menu_click_does_not_replace_the_waiting_section() {
    let Some(mut g) = game() else { return };
    let mut t = 0.0;
    cabin_from_the_start_page(&mut g, &mut t);
    let text = b"/INIT\r\n/FININIT\r\n\r\n/001\r\n/con(flag5=0)\r\n\
                 /set(waitforflag=1000)\r\n/set(flag6=1)\r\n/000\r\n";
    assert!(g.script_mut().unwrap().set_chapter_text(text));
    g.ctrl_scenar_in();
    assert!(g.script().unwrap().resume_pending, "the section waits");
    g.escape();
    click_on(&mut g, &mut t, b"BT_BACK");
    assert_eq!(g.mode(), Mode::Warp);
    assert!(g.script().unwrap().a3.queue.is_empty());
    assert_eq!(g.script().unwrap().flags[6], 1, "the tail ran");
}
