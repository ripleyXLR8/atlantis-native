//! Widescreen HD: where a dialog line's character stands. The original
//! draws every frame of the line's UBB video at the screen's origin
//! (`FUN_00450b08`), so the character never moves during a line; the HD
//! picture moves a character cut by one edge of the 4:3 picture to the
//! wide picture's edge, and must do so for the whole line.
//!
//! The data tests need the game: set `ATLANTIS_DATA` to the game directory;
//! without it they are skipped.

use std::collections::BTreeSet;
use std::sync::Arc;

use atlantis_codecs::UbbVideo;
use atlantis_data::sprite_blend::ubb_ia_coverage;
use atlantis_data::{Game, StdDir};
use atlantis_engine::dialog::rules::DialInit;
use atlantis_engine::dialog::video_edges;
use atlantis_engine::hd::{dialog_edge_cut, dialog_edge_rows};

fn game(test: &str) -> Option<Game> {
    let Some(dir) = std::env::var_os("ATLANTIS_DATA") else {
        eprintln!("ATLANTIS_DATA not set: {test} skipped");
        return None;
    };
    Some(Game::open(Arc::new(StdDir::new(dir))).expect("cannot open the game directory"))
}

/// Every full-screen dialog video of INITDIAL.TXT: the cut edges of each
/// frame of its loop, and the line's (`video_edges`).
#[test]
fn a_dialog_character_keeps_its_place_for_the_whole_line() {
    let Some(g) = game("a_dialog_character_keeps_its_place_for_the_whole_line") else {
        return;
    };
    let init = DialInit::parse(&g.big.read("DIALOG\\INITDIAL.TXT").expect("INITDIAL.TXT"));
    let names: BTreeSet<String> = init
        .rows
        .values()
        .flat_map(|r| r.cam_ubb.iter())
        .filter(|n| !n.is_empty())
        .map(|n| n.to_ascii_uppercase())
        .collect();
    let (mut videos, mut varying) = (0, Vec::new());
    for name in names {
        let Some(d) = g.big.read(&format!("DIALOG\\PERSO\\{name}.UBB")) else {
            continue;
        };
        let Ok(mut v) = UbbVideo::new(&d[..]) else {
            continue;
        };
        if (v.width(), v.height()) != (640, 480) {
            continue;
        }
        videos += 1;
        let mut per_frame = BTreeSet::new();
        for _ in 0..v.frame_count().max(1) {
            let f = v.next_frame().expect("frame");
            let body = ubb_ia_coverage(f.ia, 640 * 480);
            let (l, r) = dialog_edge_rows(&|i| body[i] != 0);
            per_frame.insert((dialog_edge_cut(l), dialog_edge_cut(r)));
        }
        let line = video_edges(&d).expect("a full-screen video");
        // The line's edges are those of some frame, an edge cutting any
        // frame cuts the line.
        let any = per_frame
            .iter()
            .fold((false, false), |a, e| (a.0 || e.0, a.1 || e.1));
        assert_eq!(line, any, "{name}");
        if per_frame.len() > 1 {
            varying.push(name);
        }
    }
    assert!(videos > 100, "{videos} videos");
    eprintln!("{videos} videos, cut edges varying within the loop: {varying:?}");
    // Creon's camera 5 (his first conversation, CHAPI011 /125 C) was moved
    // back and forth by the whole side every few frames when the edges
    // were decided frame by frame.
    if g.exe.build.name == "atlantis-cd-en-714240" {
        assert_eq!(varying, ["ANAAN1C3", "CONAN1C5", "HECAN1C4"]);
        let d = g
            .big
            .read("DIALOG\\PERSO\\CONAN1C5.UBB")
            .expect("CONAN1C5.UBB");
        assert_eq!(video_edges(&d), Some((true, false)));
    }
}
