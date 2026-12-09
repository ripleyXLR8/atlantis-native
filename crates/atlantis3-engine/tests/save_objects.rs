//! A save's bag comes back by whole names (atlantis3-gog-fr-3473408,
//! loader @ 0x0045b750): each object line goes to the sprite lookup
//! 0x004615a0, the `#OBJETS#` lookup 0x00460860 and the bag add 0x00429720
//! (@ 0x0045d585..0x0045d5ef); the letters-only copy 0x00445d00 makes of the
//! line @ 0x0045d558 is freed unused. Names that differ only by digits or
//! `_` must not come back as the first object with the same letters (the
//! sibling of the 2004 program's issue #11).
//!
//! Needs the game: `ATLANTIS3_DATA`.

use atlantis2_data::defnames;
use atlantis3_data::A3Files;
use atlantis3_engine::Game;

fn game(dir: &std::path::Path) -> Game {
    Game::new(A3Files::open_dir(dir).unwrap().0).expect("the game starts")
}

fn object(g: &Game, name: &str) -> i32 {
    g.names()
        .id(defnames::OBJETS, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name}")) as i32
}

fn bag(g: &Game) -> Vec<i32> {
    g.script().unwrap().bag.iter().map(|e| e.id).collect()
}

#[test]
fn a_load_keeps_the_objects_whose_names_differ_by_digits() {
    let Some(dir) = atlantis3_data::testing::install_dir() else {
        return;
    };
    let mut g = game(&dir);
    assert!(g.new_game());
    // Each pair shares its letters with an object listed before it in
    // `#OBJETS#` (LDM_PLUME0, CMP_CLEF1, PAL_SOUCHE2).
    let names = ["LDM_PLUME3", "LDM_PLUME7", "CMP_CLEF2", "PAL_SOUCHE"];
    for n in names {
        g.run_command(&format!("(sacados={n})"));
    }
    let want: Vec<i32> = names.iter().map(|n| object(&g, n)).collect();
    let got = bag(&g);
    assert!(got.ends_with(&want), "the bag before the save: {got:?}");
    let name = g.save_game().unwrap();
    let text = g.saved(&name).unwrap().to_vec();
    let mut g2 = game(&dir);
    assert!(g2.load_save_text("game1_9.sav", text));
    assert_eq!(bag(&g2), got, "the bag after the load");
}
