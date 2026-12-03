//! Widescreen HD: where a dialog line's character stands. The original
//! draws every frame of the line's body video at the screen's origin
//! (@ 0x0046b790), so the character never moves during a line; the HD
//! picture moves a character cut by one edge of the 4:3 picture to the
//! wide picture's edge (the first game's rule), and must do so for the
//! whole line ([`video_edges`]).
//!
//! Needs the discs (`ATLANTIS2_DISCS`); skipped without.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use atlantis2_data::files::disc_candidates;
use atlantis2_engine::crt::Rand;
use atlantis2_engine::dialog::compose_with;
use atlantis2_engine::hd::DialogHd;
use atlantis2_engine::hnm_stream::{video_edges, HnmStream};
use atlantis_codecs::HnmVideo;
use atlantis_engine::hd::{dialog_edge_cut, dialog_edge_rows, dialog_plan, HdLayer};

/// Every 640x480 video of `datas_a2\hnm\dial\` on the discs: the cut
/// edges of each frame its loop shows, and the line's.
#[test]
fn a_dialog_character_keeps_its_place_for_the_whole_line() {
    let Some(discs) = std::env::var_os("ATLANTIS2_DISCS") else {
        atlantis2_data::testing::missing("ATLANTIS2_DISCS not set");
        return;
    };
    let mut seen = BTreeSet::new();
    let (mut videos, mut varying, mut moved) = (0, Vec::new(), Vec::new());
    for (_, src) in disc_candidates(&PathBuf::from(discs)) {
        for name in src.list("datas_a2/hnm/dial") {
            let lower = name.to_ascii_lowercase();
            if !lower.ends_with(".hnm") || !seen.insert(lower.clone()) {
                continue;
            }
            let Some(data) = src.read(&format!("datas_a2/hnm/dial/{name}")) else {
                continue;
            };
            let data: Arc<[u8]> = Arc::from(data);
            let Ok(v) = HnmVideo::<Arc<[u8]>>::new(data.clone()) else {
                continue;
            };
            if (v.width(), v.height()) != (640, 480) {
                continue;
            }
            videos += 1;
            // The frames the stream shows: 1 to the last, in a loop.
            let mut st = HnmStream::open(&lower, data.clone()).expect("stream");
            let mut body = vec![0u8; 640 * 480];
            let mut per_frame = BTreeSet::new();
            for _ in 1..v.frame_count().max(2) {
                st.coverage(&mut body, 640);
                let (l, r) = dialog_edge_rows(&|i| body[i] != 0);
                per_frame.insert((dialog_edge_cut(l), dialog_edge_cut(r)));
                st.next_frame().expect("frame");
            }
            let line = video_edges(data.clone()).expect("a full-screen video");
            assert_eq!(st.edges(), Some(line), "{lower}");
            // An edge cutting any frame cuts the line.
            let any = per_frame
                .iter()
                .fold((false, false), |a, e| (a.0 || e.0, a.1 || e.1));
            assert_eq!(line, any, "{lower}");
            if per_frame.len() > 1 {
                varying.push(lower.clone());
            }
            if line.0 != line.1 {
                moved.push(lower);
            }
        }
    }
    eprintln!(
        "{videos} videos; moved for the line: {moved:?}; cut edges varying within the loop: {varying:?}"
    );
    assert!(videos > 50, "{videos} videos");
    // The French discs' 99 videos: seven reach an edge in some frames of
    // their loop only.
    if videos == 99 {
        let mut v = varying.clone();
        v.sort();
        assert_eq!(
            v,
            [
                "als1c1.hnm",
                "gps1c2.hnm",
                "h1s1c4.hnm",
                "m2s1c3.hnm",
                "mds1c1.hnm",
                "mds1c2.hnm",
                "rfs1c2.hnm"
            ]
        );
    }
}

/// A line of `als1c1.hnm` (dialog 300's first line) composed frame by
/// frame as the dialog frame does it, its HD picture planned for a
/// widescreen layer: the character's shift is the same in every frame;
/// decided frame by frame (the rule before) it changed within the loop.
#[test]
fn widescreen_dialog_character_does_not_jump() {
    let Some(discs) = std::env::var_os("ATLANTIS2_DISCS") else {
        atlantis2_data::testing::missing("ATLANTIS2_DISCS not set");
        return;
    };
    let data = disc_candidates(&PathBuf::from(discs))
        .into_iter()
        .find_map(|(_, src)| src.read("datas_a2/hnm/dial/als1c1.hnm"))
        .expect("als1c1.hnm");
    let mut st = HnmStream::open("dial/als1c1.hnm", Arc::from(data)).expect("stream");
    let (tile, side_tiles) = (24, 7);
    let mut hd = DialogHd {
        tile,
        ..DialogHd::default()
    };
    let mut rand = Rand::new(0);
    let (mut line, mut per_frame) = (BTreeSet::new(), BTreeSet::new());
    for _ in 0..80 {
        let mut out = vec![0x1234u16; 640 * 480];
        let mut zbuf = vec![0u32; 640 * 480];
        compose_with(
            &mut out,
            &mut zbuf,
            640,
            Some(&st),
            None,
            &mut rand,
            Some(&mut hd),
        );
        assert!(hd.ready);
        let plan = |edges| {
            let mut layer = HdLayer::default();
            dialog_plan(
                &mut layer,
                tile,
                side_tiles,
                &hd.pano,
                &hd.pre_head,
                &hd.composite,
                &hd.composite,
                &hd.body,
                None,
                false,
                edges,
            )
            .shift
        };
        line.insert(plan(hd.edges));
        per_frame.insert(plan(None));
        st.next_frame().expect("frame");
    }
    assert_eq!(line.len(), 1, "{line:?}");
    assert!(per_frame.len() > 1, "{per_frame:?}");
}
