//! Fixes of the 2026-12-24 Atlantis III verification
//! (atlantis3-re `audit/native-a3-verification-2026-12-24/`), each against
//! the original's behaviour as the audit's addresses give it.
//!
//! Needs the game: `ATLANTIS3_DATA` = the installed folder.

use atlantis2_engine::script::{Host, Script};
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
