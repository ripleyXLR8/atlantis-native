//! The dialogs against the original's own results:
//!
//! - `tests/golden/dialog_script_ti.txt`: every Tibet dialog initialised
//!   (the lines, their speakers, stands, cameras drawn with `rand`, video
//!   and voice files, texts) as `dlg_Dialog::Initialise` does it;
//!   `dialog_script_{ir,yu,ch,sh}.txt` the same for the four other worlds;
//! - `tests/golden/dialog_frames.txt`: the body video stream (its frame
//!   numbers and loop), and the dialog frame composed of the video through
//!   its mask and the head, frame by frame;
//! - `tests/golden/subtitles.txt`: the line breaks and positions of every
//!   subtitle of the five worlds; `subtitles_101_cd.txt` and
//!   `subtitles_101_gog.txt` the same for the 1.01 executable on the CD's
//!   files and on GOG's (`ATLANTIS2_GOG`, the GOG installation's folder);
//! - `tests/golden/music_fade_*.txt`, `sound_volume.txt`: the music fades
//!   (the dialogs duck the music to 16 %), the volume and pan tables and
//!   the default levels;
//! - `tests/golden/lipsync_survey.txt`: the lip-sync weights of every
//!   dialog line of the five worlds, every 1/15 s;
//! - a whole Tibet dialog played by the engine: lines, voices, video,
//!   panorama shots, music.
//!
//! The game-data tests need `ATLANTIS2_DATA` (the installed folder) and
//! `ATLANTIS2_DISCS` (a folder holding the four CD images or copies);
//! without them they are skipped.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use atlantis2_data::defnames;
use atlantis2_data::dialog::{parse_dial, FontTxt, LineKind, World};
use atlantis2_data::exe::Release;
use atlantis2_data::{A2Files, Folder};
use atlantis2_engine::crt::Rand;
use atlantis2_engine::dialog::{compose, load_head, Dialog, DialogScript};
use atlantis2_engine::engine::PASS;
use atlantis2_engine::hnm_stream::HnmStream;
use atlantis2_engine::lipsync::LipSync;
use atlantis2_engine::raster3d::{HEIGHT, WIDTH};
use atlantis2_engine::sound::{
    attenuation_table, pan_table, volume_to_attenuation, MusicVolume, DEFAULT_FX_VOLUME,
    DEFAULT_MASTER, DEFAULT_MUSIC_VOLUME, DEFAULT_VOICE_VOLUME,
};
use atlantis2_engine::subtitle::{layout, SubtitleFont};
use atlantis2_engine::{Engine, Event, Fpu, LoopType, Variant};
use md5::{Digest, Md5};

#[path = "common/dialog_loop.rs"]
mod dialog_loop;

const SCRIPT: &str = include_str!("golden/dialog_script_ti.txt");
const SCRIPT_IR: &str = include_str!("golden/dialog_script_ir.txt");
const SCRIPT_YU: &str = include_str!("golden/dialog_script_yu.txt");
const SCRIPT_CH: &str = include_str!("golden/dialog_script_ch.txt");
const SCRIPT_SH: &str = include_str!("golden/dialog_script_sh.txt");
const FRAMES: &str = include_str!("golden/dialog_frames.txt");
const SUBTITLES: &str = include_str!("golden/subtitles.txt");
const SUBTITLES_101_CD: &str = include_str!("golden/subtitles_101_cd.txt");
const SUBTITLES_101_GOG: &str = include_str!("golden/subtitles_101_gog.txt");
const LIPSYNC: &str = include_str!("golden/lipsync_tibet.txt");
const LIPSYNC_SURVEY: &str = include_str!("golden/lipsync_survey.txt");
const VOLUME: &str = include_str!("golden/sound_volume.txt");
const FADES: [(&str, Fpu); 3] = [
    (include_str!("golden/music_fade_027f.txt"), Fpu::Double),
    (include_str!("golden/music_fade_007f.txt"), Fpu::Single),
    (include_str!("golden/music_fade_0e7f.txt"), Fpu::Chop),
];

fn hex(bytes: &[u8]) -> String {
    Md5::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn le(px: &[u16]) -> Vec<u8> {
    px.iter().flat_map(|p| p.to_le_bytes()).collect()
}

fn game() -> Option<A2Files> {
    let (Some(dir), Some(discs)) = (
        std::env::var_os("ATLANTIS2_DATA"),
        std::env::var_os("ATLANTIS2_DISCS"),
    ) else {
        atlantis2_data::testing::missing("ATLANTIS2_DATA or ATLANTIS2_DISCS not set");
        return None;
    };
    let (files, _) =
        A2Files::open_dir(&PathBuf::from(dir), &[PathBuf::from(discs)]).expect("game folder");
    Some(files)
}

/// GOG's installation (`ATLANTIS2_GOG`), opened as a game folder.
fn gog() -> Option<A2Files> {
    let Some(dir) = std::env::var_os("ATLANTIS2_GOG") else {
        atlantis2_data::testing::missing("ATLANTIS2_GOG not set");
        return None;
    };
    let (files, _) = A2Files::open_dir(&PathBuf::from(dir), &[]).expect("GOG folder");
    Some(files)
}

/// The fields of a golden line after its first word.
fn fields(line: &str) -> Vec<&str> {
    line.split_whitespace().filter(|&f| f != "|").collect()
}

/// Review L46: every dialog line of the five worlds (`com*.txt`), its
/// voice decoded and analysed and its lip-sync weights evaluated every
/// 1/15 s from the speaker's `Offset`, under 0x027f, against the
/// original's analyser and evaluator (`lipsync_survey.txt`: 1214 lines,
/// 82807 frames, 996 of them NaN, as the original's are; the voices no
/// disc has and the speakers without a `[Matrice]` the same).
#[test]
fn every_line_s_lip_sync_matches_the_original() {
    let Some(files) = game() else { return };
    let want: BTreeMap<&str, &str> = LIPSYNC_SURVEY
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .collect();
    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut total: BTreeMap<&str, usize> = [
        "lines",
        "nan_lines",
        "nan_frames",
        "frames",
        "noapc",
        "noperso",
        "nomatrix",
    ]
    .into_iter()
    .map(|k| (k, 0))
    .collect();
    for (code, monde) in [("CH", 3), ("IR", 1), ("SH", 4), ("TI", 5), ("YU", 2)] {
        let world = World::of_monde(monde).unwrap();
        assert_eq!(world.code, code);
        let script = DialogScript::load(&files, world, Fpu::Double).unwrap();
        for l in &script.com {
            let k = format!("{code}.{}", l.id);
            *total.entry("lines").or_default() += 1;
            let Some(apc) = files.read(Folder::ApcDial, &format!("{}.apc", l.id)) else {
                got.insert(format!("{k}.apc"), "missing".into());
                *total.entry("noapc").or_default() += 1;
                continue;
            };
            let Some(p) = script.persos.iter().find(|p| p.name == l.speaker) else {
                got.insert(format!("{k}.perso"), "missing".into());
                *total.entry("noperso").or_default() += 1;
                continue;
            };
            got.insert(format!("{k}.speaker"), l.speaker.clone());
            let Some(matrix) = p.matrix else {
                got.insert(format!("{k}.matrix"), "none".into());
                *total.entry("nomatrix").or_default() += 1;
                continue;
            };
            let voice = atlantis_codecs::decode_apc(&apc).expect(&k);
            let n = voice.samples.len() as u32;
            let mut ls = LipSync::new(Fpu::Double, &matrix, &voice.samples, n, p.smooth);
            let frames = (f64::from(n) / 22050.0 * 15.0) as usize + 2;
            let mut md5 = Md5::new();
            let mut nan = Vec::new();
            for f in 0..frames {
                let t = (f as f64 * (1.0 / 15.0) + f64::from(p.offset)) as f32;
                let w = ls.eval(t);
                if w[0].to_bits() == 0xffc0_0000 {
                    nan.push(f);
                }
                for x in w {
                    md5.update(x.to_bits().to_le_bytes());
                }
            }
            let kind = match l.kind {
                LineKind::Head => "head",
                LineKind::VoiceOver => "voixoff",
                LineKind::VoiceOver0 => "voixoff0",
                LineKind::Cinema => "cinema",
            };
            let md5: String = md5.finalize().iter().map(|b| format!("{b:02x}")).collect();
            let first = nan.first().map_or(-1, |&f| f as i64);
            for (field, v) in [
                ("kind", kind.to_string()),
                ("samples", n.to_string()),
                ("frames", frames.to_string()),
                ("nan_frames", nan.len().to_string()),
                ("first_nan", first.to_string()),
                ("weights_md5", md5),
            ] {
                got.insert(format!("{k}.{field}"), v);
            }
            *total.entry("frames").or_default() += frames;
            *total.entry("nan_frames").or_default() += nan.len();
            *total.entry("nan_lines").or_default() += usize::from(!nan.is_empty());
        }
    }
    for (key, v) in total {
        got.insert(format!("total.{key}"), v.to_string());
    }
    let mut bad = Vec::new();
    for (key, v) in &want {
        match got.get(*key) {
            Some(g) if g == v => {}
            g => bad.push(format!("{key}: {g:?}, the original {v}")),
        }
    }
    for key in got.keys().filter(|k| !want.contains_key(k.as_str())) {
        bad.push(format!("{key}: not in the original's"));
    }
    assert!(
        bad.is_empty(),
        "{} differences, first {:?}",
        bad.len(),
        &bad[..bad.len().min(10)]
    );
}

/// Every Tibet dialog, in order, from one `srand(0)`: as the original
/// initialised them.
#[test]
fn tibet_dialogs_initialise_as_the_original() {
    let Some(files) = game() else { return };
    assert_eq!(
        dialogs_initialise_as_the_original(&files, 5, SCRIPT),
        (26, 82)
    );
}

/// Review L46: every dialog of the four other worlds, in order, from one
/// `srand(0)` per world, against the original's `Initialise` run the same
/// way (`dialog_script_{ir,yu,ch,sh}.txt`).
#[test]
fn every_world_s_dialogs_initialise_as_the_original() {
    let Some(files) = game() else { return };
    for (monde, golden, want) in [
        (1, SCRIPT_IR, (94, 383)),
        (2, SCRIPT_YU, (104, 339)),
        (3, SCRIPT_CH, (116, 325)),
        (4, SCRIPT_SH, (18, 85)),
    ] {
        let got = dialogs_initialise_as_the_original(&files, monde, golden);
        assert_eq!(got, want, "monde {monde}");
    }
}

/// Every dialog of world `monde` initialised in the golden's order from
/// one `srand(0)` and compared with the golden: (dialogs, lines) checked.
fn dialogs_initialise_as_the_original(files: &A2Files, monde: i32, golden: &str) -> (usize, usize) {
    let script = DialogScript::load(files, World::of_monde(monde).unwrap(), Fpu::Double).unwrap();
    let mut rand = Rand::new(0);
    let mut dialogs = 0;
    let mut lines_checked = 0;
    let mut current: Option<Dialog> = None;
    for line in golden.lines().filter(|l| !l.starts_with('#')) {
        let f = fields(line);
        match f[0] {
            "dialog" => {
                let n: u32 = f[1].parse().unwrap();
                // The golden's word: 0x027f (and the C heads).
                let d = Dialog::initialise(n, &script, files, &mut rand, Variant::C, Fpu::Double)
                    .unwrap();
                assert_eq!(f[3], "1", "{n} ok");
                assert_eq!(d.lines().len().to_string(), f[5], "{n} lines");
                assert_eq!(d.speakers().len().to_string(), f[7], "{n} speakers");
                current = Some(d);
                dialogs += 1;
            }
            "rep" => {
                let d = current.as_ref().unwrap();
                let (n, k): (u32, usize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
                let l = &d.lines()[k];
                let tag = format!("{n} line {k}");
                let num = |v: Option<usize>| v.map_or(-1, |x| x as i64).to_string();
                assert_eq!(l.perso.to_string(), f[3], "{tag} speaker");
                assert_eq!(num(l.stand), f[4], "{tag} stand");
                assert_eq!(num(l.camera), f[5], "{tag} camera");
                assert_eq!(l.mood.to_string(), f[6], "{tag} mood");
                let kind = match l.kind {
                    atlantis2_data::dialog::LineKind::Head => 0,
                    atlantis2_data::dialog::LineKind::VoiceOver => 1,
                    atlantis2_data::dialog::LineKind::VoiceOver0 => 2,
                    atlantis2_data::dialog::LineKind::Cinema => 3,
                };
                assert_eq!(kind.to_string(), f[7], "{tag} kind");
                assert_eq!(
                    (l.from.to_string(), l.to.to_string()),
                    (f[8].into(), f[9].into())
                );
                // The original's paths start with the CD's root and the
                // folder: `<root>datas_a2\hnm\dial/shs1c1.hnm`.
                let video = f[10].rsplit_once("datas_a2\\hnm\\").map_or("-", |(_, v)| v);
                assert_eq!(l.video.as_deref().unwrap_or("-"), video, "{tag} video");
                let voice = f[11].rsplit('\\').next().unwrap();
                assert_eq!(l.voice, voice, "{tag} voice");
                // The original's text holds the line's CR as a NUL.
                let mut text = l.text.clone();
                text.push(0);
                assert_eq!(
                    (text.len().to_string(), hex(&text)),
                    (f[12].into(), f[13].into()),
                    "{tag} text"
                );
                lines_checked += 1;
            }
            "perso" => {
                let d = current.as_ref().unwrap();
                let k: usize = f[2].parse().unwrap();
                let got: Vec<String> = d.speakers()[k]
                    .1
                    .iter()
                    .map(|(s, c)| format!("{s}:{c}"))
                    .collect();
                assert_eq!(got.join(" "), f[3..].join(" "), "{} speaker {k}", f[1]);
            }
            _ => {}
        }
    }
    (dialogs, lines_checked)
}

/// The harness's background under the dialog frames.
fn background() -> Vec<u16> {
    let (w, h) = (WIDTH, HEIGHT);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (r, g, b) = (x * 31 / (w - 1), y * 63 / (h - 1), (x + y) & 31);
            out.push(((r << 11) | (g << 5) | b) as u16);
        }
    }
    out
}

/// The body video stream and the dialog frame, tick by tick: frame
/// numbers 1..40 then 1 again, the video through its mask, the head over
/// it.
#[test]
fn dialog_frames_match_the_original() {
    let Some(files) = game() else { return };
    let bg = background();
    let mut cases: Vec<(String, String)> = Vec::new();
    for line in FRAMES.lines().filter(|l| l.starts_with("open ")) {
        let f = fields(line);
        cases.push((f[1].into(), f[2].into()));
        let _ = (&f[3], &f[4]);
    }
    assert_eq!(cases.len(), 4);
    let mut ticks = 0;
    for (db, video) in cases {
        let open = FRAMES
            .lines()
            .find(|l| l.starts_with(&format!("open {db} {video} ")))
            .map(fields)
            .unwrap();
        let mesh = db.strip_suffix("s1.db").unwrap();
        // The golden's heads: the C routines under 0x027f.
        let mut head = load_head(&files, mesh, 0, Variant::C, Fpu::Double).expect(&db);
        let data = files
            .read(Folder::Hnm, &format!("dial/{video}"))
            .expect(&video);
        let mut stream = HnmStream::open(&video, Arc::from(data)).unwrap();
        assert_eq!(
            stream.number().to_string(),
            open[3],
            "{video} after the open"
        );
        assert_eq!(
            u8::from(stream.has_alpha()).to_string(),
            open[4],
            "{video} AL"
        );
        let mut rand = Rand::new(0);
        for line in FRAMES
            .lines()
            .filter(|l| l.starts_with(&format!("tick {db} {video} ")))
        {
            let f = fields(line);
            let (cam, t): (usize, usize) = (f[3].parse().unwrap(), f[4].parse().unwrap());
            if t > 0 {
                stream.next_frame().unwrap();
            }
            let n = stream.number();
            assert_eq!(n.to_string(), f[5], "{video} tick {t} frame number");
            head.pose(n);
            head.mouth(1, &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
            let mut px = bg.clone();
            let mut z = vec![0u32; WIDTH * HEIGHT];
            compose(
                &mut px,
                &mut z,
                WIDTH,
                Some(&stream),
                Some((&mut head, cam)),
                &mut rand,
            );
            let zb: Vec<u8> = z.iter().flat_map(|v| v.to_le_bytes()).collect();
            assert_eq!(
                (hex(&le(&px)), hex(&zb)),
                (f[6].to_string(), f[7].to_string()),
                "{video} camera {cam} tick {t}"
            );
            let mut plain = bg.clone();
            compose(&mut plain, &mut z, WIDTH, Some(&stream), None, &mut rand);
            assert_eq!(hex(&le(&plain)), f[8], "{video} tick {t} without the head");
            ticks += 1;
        }
    }
    assert_eq!(ticks, 44 + 3 + 3 + 3);
}

/// The synthetic texts of the golden (not game content).
fn synthetic() -> Vec<Vec<u8>> {
    let mut t = vec![b"Court.".to_vec()];
    let mut s = b"Un mot ".to_vec();
    s.extend(b"tr\xe8s".repeat(40));
    s.extend(b" fin.");
    t.push(s);
    t.push(
        b"Caf\xe9 au lait, th\xe9 au citron, \xe9t\xe9 \xe0 la plage, d\xe9j\xe0 vu, ".repeat(3),
    );
    t.push(b"Une phrase qui finit sur une lettre accentu\xe9e : caf\xe9".to_vec());
    t.push(b"x ".repeat(400));
    t.push(b"MMMMMMMMM ".repeat(100));
    t.push(Vec::new());
    t
}

/// The texts of a golden: every line of the five worlds' `Dial*.txt` of
/// `files`, and the synthetic ones.
fn subtitle_texts(files: &A2Files) -> BTreeMap<String, Vec<u8>> {
    let mut texts: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for w in ["CH", "IR", "SH", "TI", "YU"] {
        let data = files.read(Folder::Loc, &format!("Dial{w}.txt")).unwrap();
        for d in parse_dial(&data) {
            texts.insert(format!("{w}.{}", d.id), d.text);
        }
    }
    for (k, t) in synthetic().into_iter().enumerate() {
        texts.insert(format!("synthetic.{k}"), t);
    }
    texts
}

/// Every text of `golden` laid out by `layout` as the golden's calls say:
/// `count` texts, the breaks of `font_txt`.
fn check_subtitles(
    golden: &str,
    texts: &BTreeMap<String, Vec<u8>>,
    font_txt: &FontTxt,
    layout: impl Fn(&[u8]) -> Vec<atlantis2_engine::subtitle::TextOut>,
) {
    let breaks: Vec<String> = font_txt.breaks.iter().map(|b| format!("{b:04x}")).collect();
    let want_breaks = golden.lines().find(|l| l.starts_with("breaks ")).unwrap();
    assert_eq!(fields(want_breaks)[1..].join(" "), breaks.join(" "));
    let mut calls: BTreeMap<&str, Vec<Vec<&str>>> = BTreeMap::new();
    let mut count = 0;
    for line in golden.lines() {
        let f = fields(line);
        match f.first() {
            Some(&"text") => {
                let text = &texts[f[1]];
                assert_eq!(
                    (text.len().to_string(), hex(text)),
                    (f[2].into(), f[3].into()),
                    "{}",
                    f[1]
                );
                calls.entry(f[1]).or_default();
                count += 1;
            }
            Some(&"call") => calls.entry(f[1]).or_default().push(f),
            _ => {}
        }
    }
    assert_eq!(count, texts.len());
    let mut bad = Vec::new();
    for (key, want) in &calls {
        let text = &texts[*key];
        let got: Vec<String> = layout(text)
            .iter()
            .map(|c| {
                let off = if c.bytes.is_empty() {
                    0
                } else {
                    text.windows(c.bytes.len())
                        .position(|w| w == c.bytes.as_slice())
                        .map_or(-1, |p| p as i64)
                };
                format!(
                    "{} {} {:06x} {} {} {off}",
                    c.x,
                    c.y,
                    c.colour,
                    c.bytes.len(),
                    hex(&c.bytes)
                )
            })
            .collect();
        let want: Vec<String> = want.iter().map(|f| f[3..].join(" ")).collect();
        if got != want {
            bad.push(format!("{key}: got {got:?}, want {want:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} texts differ, first: {:#?}",
        bad.len(),
        &bad[..bad.len().min(3)]
    );
}

/// Every subtitle of the five worlds (and synthetic texts): the breaks,
/// the lines, their positions and colours, with the font's own widths.
#[test]
fn subtitles_match_the_original() {
    let Some(files) = game() else { return };
    let font_txt = FontTxt::parse(&files.read(Folder::Loc, "Font.txt").unwrap());
    let ttf = files.read(Folder::Loc, "Atl_Font.ttf").unwrap();
    let font = SubtitleFont::new(ttf, &font_txt).unwrap();
    let texts = subtitle_texts(&files);
    assert_eq!(texts.len(), 1221);
    check_subtitles(SUBTITLES, &texts, &font_txt, |t| {
        layout(t, |b| font.extent(b), 12, &font_txt.breaks, true, 640, 480)
    });
    // The font as the engine loads it for this build (1.00).
    let loaded = SubtitleFont::load(&files, &font_txt, "AtlFT_Dialog").unwrap();
    assert_eq!((loaded.metrics(), loaded.line_step()), ((16, 18, 23), 12));
}

/// The font line of a 1.01 golden for `height` (CreateFontA's): ppem,
/// ascent, cell.
fn golden_font(golden: &str, height: i32) -> (u16, i32, i32) {
    let l = golden
        .lines()
        .find(|l| l.starts_with("font ") && fields(l)[3] == height.to_string())
        .unwrap();
    let f = fields(l);
    (
        f[4].parse().unwrap(),
        f[5].parse().unwrap(),
        f[6].parse().unwrap(),
    )
}

/// What Windows 11's GDI makes of `CreateFontA(+height)` on `Atl_Font.ttf`
/// (the French CD's and GOG's files give the same), with the arguments of
/// 1.01 (`atlantis2-gog-fr-2183168` @ 0x0046f140): height, pixels per em
/// (tmHeight − tmInternalLeading), tmAscent, tmHeight. Measured on Windows
/// with `GetTextMetricsA`, every height from 2 to 40.
const WINDOWS_CELL_HEIGHTS: [(i32, u16, i32, i32); 39] = [
    (2, 2, 2, 2),
    (3, 3, 2, 3),
    (4, 3, 3, 4),
    (5, 4, 4, 5),
    (6, 5, 5, 6),
    (7, 6, 6, 7),
    (8, 7, 6, 8),
    (9, 7, 7, 9),
    (10, 7, 8, 10),
    (11, 7, 9, 11),
    (12, 7, 10, 12),
    (13, 7, 10, 13),
    (14, 8, 10, 14),
    (15, 10, 11, 15),
    (16, 11, 12, 16),
    (17, 11, 12, 16),
    (18, 12, 14, 18),
    (19, 13, 14, 18),
    (20, 13, 14, 18),
    (21, 14, 16, 21),
    (22, 15, 16, 21),
    (23, 16, 18, 23),
    (24, 16, 18, 23),
    (25, 17, 19, 25),
    (26, 17, 19, 25),
    (27, 18, 20, 27),
    (28, 19, 20, 27),
    (29, 20, 22, 29),
    (30, 21, 23, 30),
    (31, 22, 23, 31),
    (32, 22, 23, 31),
    (33, 23, 25, 33),
    (34, 24, 26, 34),
    (35, 26, 27, 35),
    (36, 26, 27, 35),
    (37, 26, 27, 35),
    (38, 27, 29, 38),
    (39, 28, 30, 39),
    (40, 29, 31, 40),
];

/// 1.01's font of every cell height is the one Windows makes.
#[test]
fn fonts_of_1_01_have_the_sizes_windows_gives() {
    let Some(files) = game() else { return };
    let mut font_txt = FontTxt::parse(&files.read(Folder::Loc, "Font.txt").unwrap());
    let ttf = files.read(Folder::Loc, "Atl_Font.ttf").unwrap();
    for &(height, ppem, ascent, cell) in &WINDOWS_CELL_HEIGHTS {
        let entry = font_txt
            .fonts
            .iter_mut()
            .find(|f| f.id == "AtlFT_Dialog")
            .unwrap();
        entry.height = height;
        let font =
            SubtitleFont::named_for(ttf.clone(), &font_txt, "AtlFT_Dialog", Release::V101).unwrap();
        assert_eq!(font.metrics(), (ppem, ascent, cell), "height {height}");
        assert_eq!(font.line_step(), cell + 1, "height {height}");
    }
}

/// The 1.01 executable's subtitles on the French CD's files (a CD
/// installation patched to 1.01): `Height` 12 as a cell height (7 pixels
/// per em, a 12-pixel cell, lines 13 apart) and every byte a character
/// of its own.
#[test]
fn subtitles_of_1_01_on_the_cd_files_match_the_original() {
    let Some(files) = game() else { return };
    let font_txt = FontTxt::parse(&files.read(Folder::Loc, "Font.txt").unwrap());
    let ttf = files.read(Folder::Loc, "Atl_Font.ttf").unwrap();
    let font =
        SubtitleFont::named_for(ttf.clone(), &font_txt, "AtlFT_Dialog", Release::V101).unwrap();
    assert_eq!(font.metrics(), golden_font(SUBTITLES_101_CD, 12));
    assert_eq!(font.line_step(), 13);
    let popup = SubtitleFont::named_for(ttf, &font_txt, "AtlFT_POPUP", Release::V101).unwrap();
    assert_eq!(popup.metrics(), golden_font(SUBTITLES_101_CD, 10));
    assert!(SUBTITLES_101_CD.contains("\nmbcs 0\n"));
    let texts = subtitle_texts(&files);
    check_subtitles(SUBTITLES_101_CD, &texts, &font_txt, |t| {
        font.layout(t, 640, 480)
    });
}

/// GOG's installation (`ATLANTIS2_GOG`), its `Game.exe` (1.01): the
/// corrected texts, `Font.txt`'s heights 22 and 16 as cell heights (lines
/// 22 apart), accented letters single characters; the font as the engine
/// loads it.
#[test]
fn subtitles_of_gog_match_the_original() {
    let Some(files) = gog() else { return };
    assert_eq!(files.build().release, Release::V101);
    let font_txt = FontTxt::parse(&files.read(Folder::Loc, "Font.txt").unwrap());
    assert_eq!(font_txt.mbcs, None);
    let font = SubtitleFont::load(&files, &font_txt, "AtlFT_Dialog").unwrap();
    assert_eq!(font.metrics(), golden_font(SUBTITLES_101_GOG, 22));
    assert_eq!(font.line_step(), 22);
    let popup = SubtitleFont::load(&files, &font_txt, "AtlFT_POPUP").unwrap();
    assert_eq!(popup.metrics(), golden_font(SUBTITLES_101_GOG, 16));
    let texts = subtitle_texts(&files);
    assert_eq!(texts.len(), 1221);
    check_subtitles(SUBTITLES_101_GOG, &texts, &font_txt, |t| {
        font.layout(t, 640, 480)
    });
}

/// The volume and pan tables, the default levels and the music fades,
/// under the three control words. Every row is compared but the name and
/// handle of the `after` rows and the `idle_start` row: they are the music
/// player's (the file opened, a start while stopped), which Native does
/// not have yet.
#[test]
fn music_fades_and_volumes_match_the_original() {
    let att = attenuation_table();
    let pan = pan_table();
    let mut n = 0;
    for line in VOLUME.lines().filter(|l| !l.starts_with('#')) {
        let (key, v) = line.split_once(' ').unwrap();
        let v: i32 = v.parse().unwrap();
        if let Some(i) = key.strip_prefix("voltab.") {
            assert_eq!(att[i.parse::<usize>().unwrap()], v, "{key}");
        } else if let Some(i) = key.strip_prefix("pantab.") {
            assert_eq!(pan[i.parse::<usize>().unwrap()], v, "{key}");
        } else if let Some(rest) = key.strip_prefix("vol2att.m") {
            let (m, vol) = rest.split_once(".v").unwrap();
            assert_eq!(
                volume_to_attenuation(&att, m.parse().unwrap(), vol.parse().unwrap()),
                v,
                "{key}"
            );
        } else {
            let want = match key {
                "defaults.master" => DEFAULT_MASTER,
                "defaults.fx" => DEFAULT_FX_VOLUME,
                "defaults.music" => DEFAULT_MUSIC_VOLUME,
                "defaults.voice" => DEFAULT_VOICE_VOLUME,
                _ => panic!("{key}"),
            };
            assert_eq!(want, v, "{key}");
        }
        n += 1;
    }
    assert_eq!(n, 2 * 128 + 9 * 139 + 4);
    for (golden, fpu) in FADES {
        let mut m: Option<MusicVolume> = None;
        let mut rows = 0;
        let mut fatal = None;
        for line in golden.lines().filter(|l| !l.starts_with('#')) {
            let (key, rest) = line.split_once(' ').unwrap();
            let kv: BTreeMap<&str, &str> = rest
                .split_whitespace()
                .filter_map(|w| w.split_once('='))
                .collect();
            let tag = format!("{:04x} {key}", fpu.control_word());
            if key == "fatal" {
                fatal = Some(rest.to_string());
            } else if key.ends_with(".do") {
                let w: Vec<&str> = rest.split_whitespace().collect();
                match w[0] {
                    "init" => {
                        // The harness sets these three and keeps the
                        // other fade globals.
                        let g = |k: &str| kv[k].parse::<i32>().unwrap();
                        match m.as_mut() {
                            None => {
                                m = Some(MusicVolume::new(fpu, g("maxvol"), g("vol"), g("state")))
                            }
                            Some(m) => {
                                m.max = g("maxvol");
                                m.volume = g("vol");
                                m.state = g("state");
                            }
                        }
                    }
                    "setpct" => m.as_mut().unwrap().set_percent(w[1].parse().unwrap()),
                    "stop" => m.as_mut().unwrap().stop(),
                    "start" => {
                        let mark: i32 = w[1].parse().unwrap();
                        m.as_mut().unwrap().switch(if mark != 0 { 2 } else { 1 });
                    }
                    other => panic!("{tag}: {other}"),
                }
            } else if key.ends_with(".armed") {
                let m = m.as_ref().unwrap();
                assert_eq!(m.start_volume.to_string(), kv["startvol"], "{tag}");
                assert_eq!(m.fade_target.to_string(), kv["target"], "{tag}");
                assert_eq!(
                    format!("{:08x}", m.duration.to_bits()),
                    kv["duration"],
                    "{tag}"
                );
                assert_eq!(
                    format!("{:08x}", m.start_time.to_bits()),
                    kv["start_time"],
                    "{tag}"
                );
                rows += 1;
            } else if key.ends_with(".step") {
                let m = m.as_mut().unwrap();
                let clock = f64::from_bits(u64::from_str_radix(kv["clock"], 16).unwrap());
                let set = m.step(clock).map_or("-".to_string(), |a| a.to_string());
                let got = (m.volume, m.state, m.next, m.target, set);
                let want = (
                    kv["vol"].parse().unwrap(),
                    kv["state"].parse().unwrap(),
                    kv["next"].parse().unwrap(),
                    kv["target"].parse().unwrap(),
                    kv["set"].to_string(),
                );
                assert_eq!(got, want, "{tag}");
                rows += 1;
            } else if key.ends_with(".after") {
                // A music switch's end: the target is the music volume.
                assert_eq!(
                    m.as_ref().unwrap().target.to_string(),
                    kv["target"],
                    "{tag}"
                );
                rows += 1;
            } else if key.ends_with(".idle_pct") {
                // FUN_004770c0(20) while no music plays: refused, the
                // previous target kept.
                let m = m.as_mut().unwrap();
                m.set_percent(20);
                let got = (m.state, m.target);
                let want = (kv["state"].parse().unwrap(), kv["target"].parse().unwrap());
                assert_eq!(got, want, "{tag}");
                rows += 1;
            } else {
                assert!(key.ends_with(".idle_start"), "{tag}");
            }
        }
        assert!(rows > 400, "{rows}");
        assert_eq!(fatal.as_deref(), Some("0"));
    }
}

/// The dialog loop as the original's (`dialog_loop.txt`) on Tibet's first
/// dialog (360, head lines) in view 7: the panorama drawn under the
/// frame and its place animations stepped on the 15 Hz ticks, no turn;
/// the panorama back at 76° after the end.
#[test]
fn the_dialog_loop_in_tibet_matches_the_original() {
    let Some(files) = game() else { return };
    let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    let (kinds, stepped) = dialog_loop::check_dialog_loop(&mut e, 360);
    assert_eq!(kinds.into_iter().collect::<Vec<_>>(), [0]);
    assert!(stepped);
}

/// Tibet's first dialog (360) played by the engine at 59.94 frames a second
/// from the arrival in view 7: the three lines follow their voices, the
/// first voice is the one the lip-sync golden analysed, the video loops
/// frames 1..40, the hero's line is a reverse shot with its own field of
/// view, the music ducks to 16 % and comes back. Native has no music
/// player yet, so no music plays and the duck is refused, as the original
/// refuses it (the fade golden's `idle_pct`); the test then sets the
/// player's state to "playing" (4) at the default volume, as the fade
/// golden's `init` does, to see the duck.
#[test]
fn dialog_360_plays_end_to_end() {
    let Some(files) = game() else { return };
    let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    // The cut from view 6 (zone 0's aim).
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    e.start_dialog(360).unwrap();
    assert_eq!((e.music.state, e.music.volume), (0, 0));
    e.end_dialog();
    assert_eq!((e.music.state, e.music.volume), (0, 0));
    e.music.state = 4;
    e.music.volume = DEFAULT_MUSIC_VOLUME;
    e.start_dialog(360).unwrap();
    let want: BTreeMap<&str, &str> = LIPSYNC
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .collect();
    let mut screen = vec![0u16; 640 * 480];
    let mut seen: Vec<(String, f64)> = Vec::new();
    let mut numbers = Vec::new();
    let mut yaws = Vec::new();
    let mut min_music = 100;
    let mut frame = 0u64;
    // The passes from `PASS` on: the 15 Hz task's first run is the first
    // pass after the start (the scheduler's strict test).
    while e.dialog().is_some() && frame < 60 * 30 {
        let t = (frame + 1) as f64 * PASS;
        e.set_clock(t);
        e.frame();
        e.render(&mut screen);
        min_music = min_music.min(e.music.volume);
        if let Some(d) = e.dialog() {
            // The heads follow the panorama's CPU: the Pentium II's
            // routines, under the 0x0e7f warpPII and the II set-up leave
            // (from the first line on: the dialog's first frame comes
            // before its first tick, under the process's word).
            assert_eq!(d.variant(), Variant::PII);
            if let Some(l) = d.current_line() {
                assert_eq!((d.fpu(), e.fpu()), (Fpu::Chop, Fpu::Chop));
                if seen.last().is_none_or(|(id, _)| *id != l.id) {
                    seen.push((l.id.clone(), t));
                    yaws.push((e.angles_deg().0, e.camera.fx));
                    let ls = d.lipsync().expect("voice analysed");
                    let k = |s: &str| want[format!("line.{}.{s}", l.id).as_str()];
                    assert_eq!(ls.blocks().to_string(), k("blocks"), "{}", l.id);
                    assert_eq!(ls.max_energy().to_string(), k("energy_max"), "{}", l.id);
                    let pcm: Vec<u8> = d
                        .voice()
                        .unwrap()
                        .0
                        .iter()
                        .flat_map(|s| s.to_le_bytes())
                        .collect();
                    assert_eq!(hex(&pcm), k("pcm_md5"), "{} voice", l.id);
                }
                numbers.push((l.id.clone(), d.stream().unwrap().number()));
            }
        }
        frame += 1;
    }
    let ids: Vec<&str> = seen.iter().map(|(i, _)| i.as_str()).collect();
    assert_eq!(ids, ["360_01", "360_02", "360_03"]);
    // Each line lasts its voice, rounded up to the ticks: 360_01 has
    // 60193 samples (2.730 s).
    let first = seen[1].1 - seen[0].1;
    assert!((2.73..2.73 + 3.0 / 15.0).contains(&first), "{first}");
    // Each line's video starts at its frame 1 and moves one frame a tick,
    // looping frames 1..40 (360_01 lasts 41 ticks).
    assert!(numbers
        .windows(2)
        .any(|w| w[0].0 == "360_01" && w[0].1 == 40 && w[1] == (w[0].0.clone(), 1)));
    assert!(numbers.windows(2).all(|w| if w[0].0 == w[1].0 {
        w[1].1 == w[0].1 || w[1].1 == w[0].1 % 40 + 1
    } else {
        w[1].1 == 1
    }));
    assert_eq!(numbers[0].1, 1);
    // The hero's line turns the view around; the shaman's turns it back.
    let turn = |a: f32, b: f32| ((a - b).rem_euclid(360.0) - 180.0).abs() < 0.01;
    assert!(
        turn(yaws[0].0, yaws[1].0) && turn(yaws[1].0, yaws[2].0),
        "{yaws:?}"
    );
    assert_eq!(min_music, 16);
    assert!(e.dialog().is_none());
    // The last line is the shaman's (50°): the end puts the panorama back
    // at 76° with the screen's centre (FUN_00402960).
    dialog_loop::assert_camera_after_dialog(&e, "dialog 360");
    // Back up to 100 % in 84 / 127 s.
    for k in 1..=60 {
        e.set_clock((frame + k) as f64 * PASS);
    }
    assert_eq!(e.music.volume, 100);
}

/// L20: a voiced line ends when DirectSound reports its voice played
/// out (FUN_0047a9c0(1) @ 0x0046101b), not when the clock has run the
/// voice's length: with a sound output that starts mixing 0.4 s late (a
/// device that stalls), line 360_01 lasts its 2.730 s voice plus the
/// stall, and none of its voice is cut. Without an output (the other
/// tests) the clock decides, as `dialog_360_plays_end_to_end` checks.
#[test]
fn a_voiced_line_ends_when_the_output_has_played_its_voice() {
    let Some(files) = game() else { return };
    let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    e.voices().attach_output();
    e.start_dialog(360).unwrap();
    let stall = 0.4;
    let mut first: Option<f64> = None;
    let mut mixed = 0.0f64;
    let mut out = Vec::new();
    let mut lines: Vec<(String, f64)> = Vec::new();
    let mut frame = 0u64;
    while e.dialog().is_some() && frame < 60 * 30 {
        let t = (frame + 1) as f64 * PASS;
        e.set_clock(t);
        e.frame();
        if let Some(l) = e.dialog().and_then(|d| d.current_line()) {
            if lines.last().is_none_or(|(id, _)| *id != l.id) {
                lines.push((l.id.clone(), t));
            }
            first.get_or_insert(t);
        }
        // The output mixes in step with the clock once the stall is over.
        if let Some(t0) = first {
            let want = ((t - t0 - stall).max(0.0) * 22050.0).floor();
            let n = (want - mixed) as usize;
            if n > 0 {
                out.resize(2 * n, 0.0);
                e.voices().fill(&mut out, 22050, 2);
                mixed += n as f64;
            }
        }
        frame += 1;
    }
    let ids: Vec<&str> = lines.iter().map(|(i, _)| i.as_str()).collect();
    assert_eq!(ids, ["360_01", "360_02", "360_03"]);
    let len = lines[1].1 - lines[0].1;
    assert!(
        (2.73 + stall..2.73 + stall + 3.0 / 15.0 + PASS).contains(&len),
        "{len}"
    );
}

/// Review 2026-12-23 #5: with a sound output, a line lasts while the
/// output moves voice 1 on, with no time test (FUN_0047a9c0(1)
/// @ 0x0046101b, the next line @ 0x00461029): an output that stops for
/// 1.5 s in the middle of line 360_01 and goes on again does not lose
/// the end of the voice (the old guard ended it 1 s after its length on
/// the clock).
#[test]
fn a_voiced_line_outlasts_a_stall_of_the_output() {
    let Some(files) = game() else { return };
    let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    e.voices().attach_output();
    e.start_dialog(360).unwrap();
    let (from, stall) = (1.0, 1.5);
    let mut first: Option<f64> = None;
    let mut mixed = 0.0f64;
    let mut out = Vec::new();
    let mut lines: Vec<(String, f64)> = Vec::new();
    let mut frame = 0u64;
    while e.dialog().is_some() && frame < 60 * 30 {
        let t = (frame + 1) as f64 * PASS;
        e.set_clock(t);
        e.frame();
        if let Some(l) = e.dialog().and_then(|d| d.current_line()) {
            if lines.last().is_none_or(|(id, _)| *id != l.id) {
                lines.push((l.id.clone(), t));
            }
            first.get_or_insert(t);
        }
        // The output mixes in step with the clock but for `stall` seconds
        // from `from` on.
        if let Some(t0) = first {
            let d = t - t0;
            let played = if d < from { d } else { (d - stall).max(from) };
            let want = (played * 22050.0).floor();
            let n = (want - mixed) as usize;
            if n > 0 {
                out.resize(2 * n, 0.0);
                e.voices().fill(&mut out, 22050, 2);
                mixed += n as f64;
            }
        }
        frame += 1;
    }
    let ids: Vec<&str> = lines.iter().map(|(i, _)| i.as_str()).collect();
    assert_eq!(ids, ["360_01", "360_02", "360_03"]);
    let len = lines[1].1 - lines[0].1;
    assert!(
        (2.73 + stall..2.73 + stall + 3.0 / 15.0 + PASS).contains(&len),
        "{len}"
    );
}

/// Review 2026-12-23 #4: a line's start time is read after its body
/// video's read, its voice's decode and its play (`call 0x004c3440`
/// @ 0x00460fa5, a real-time clock), not at the tick's start: with a
/// clock that runs 0.6 s within each tick (a slow disc), each line of
/// dialog 360 starts 0.6 s later than without one.
#[test]
fn a_line_starts_after_its_video_and_voice_are_loaded() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let Some(files) = game() else { return };
    let starts = |files: A2Files, slow: bool| {
        let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
        e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
            .unwrap();
        if slow {
            // Every reading 0.6 s after the one before.
            let calls = AtomicU64::new(0);
            e.set_time_source(Some(Box::new(move || {
                calls.fetch_add(1, Ordering::Relaxed) as f64 * 0.6
            })));
        }
        e.start_dialog(360).unwrap();
        let mut starts: Vec<(String, f64)> = Vec::new();
        let mut frame = 0u64;
        while e.dialog().is_some() && frame < 60 * 30 {
            e.set_clock((frame + 1) as f64 * PASS);
            e.frame();
            if let Some(d) = e.dialog() {
                if let (Some(l), Some((_, start))) = (d.current_line(), d.voice()) {
                    if starts.last().is_none_or(|(id, _)| *id != l.id) {
                        starts.push((l.id.clone(), start));
                    }
                }
            }
            frame += 1;
        }
        starts
    };
    let fixed = starts(files, false);
    let slow = starts(game().unwrap(), true);
    let ids: Vec<&str> = slow.iter().map(|(i, _)| i.as_str()).collect();
    assert_eq!(ids, ["360_01", "360_02", "360_03"]);
    assert_eq!(fixed[0].0, slow[0].0);
    // The first line opens at the same tick; later ones follow their
    // voices, so later by the delay too.
    assert!(
        (slow[0].1 - fixed[0].1 - 0.6).abs() < 1e-9,
        "{fixed:?} {slow:?}"
    );
}

/// Every Tibet dialog (the 26 of `dialog_script_ti.txt`) started in view
/// 7 and played to its end with its heads and bodies drawn, a click every
/// 20 passes: the panorama back at 76° with the screen's centre after
/// each, whatever field of view its last line had (FUN_004808a0 →
/// FUN_0049da90 → FUN_00402960), as the original's camera after the end
/// (`dialog_loop.txt`).
#[test]
fn every_tibet_dialog_ends_at_76_degrees() {
    let Some(files) = game() else { return };
    let numbers: Vec<u32> = SCRIPT
        .lines()
        .filter_map(|l| l.strip_prefix("dialog "))
        .map(|l| l.split(' ').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(numbers.len(), 26);
    let mut e = Engine::new_game(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    let mut screen = vec![0u16; 640 * 480];
    for n in numbers {
        e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
            .unwrap();
        e.start_dialog(n)
            .unwrap_or_else(|err| panic!("dialog {n}: {err}"));
        let mut ended = false;
        for pass in 0..20_000 {
            if pass % 20 == 19 {
                e.click(f64::from(pass) * 10.0 + f64::from(n) * 1e6);
            }
            e.tick();
            e.pass(Some(&mut screen));
            if e.dialog().is_none() {
                ended = true;
                break;
            }
        }
        assert!(ended, "dialog {n} does not end");
        dialog_loop::assert_camera_after_dialog(&e, &format!("dialog {n}"));
    }
}

/// The speaker's place animation hidden while it speaks (FUN_00461870,
/// atlantis2-cd-fr-2199552 @ 0x0046191d..0x0046195e): its `[IdText]`
/// names in order (the shaman's `SHAMAN`, then `SHAMANW10`), and for the
/// first name with an active slot, the lowest such slot; not the lowest
/// slot of any of the names.
#[test]
fn the_hidden_speaker_slot_follows_the_idtext_order() {
    let Some(files) = game() else { return };
    let mut e = Engine::boot(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.start_new_game().unwrap();
    e.end_video();
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    let id = |e: &Engine, n: &[u8]| {
        e.script_state()
            .unwrap()
            .names
            .id(defnames::PERSONNAGES, n)
            .unwrap() as i32
    };
    let (shaman, w10) = (id(&e, b"SHAMAN"), id(&e, b"SHAMANW10"));
    assert!(!e.anim.slots.is_empty());
    while e.anim.slots.len() < 2 {
        let s = e.anim.slots[0].clone();
        e.anim.slots.push(s);
    }
    for s in e.anim.slots.iter_mut() {
        s.id = -99;
    }
    e.anim.slots[0].id = w10;
    e.anim.slots[1].id = shaman;
    e.anim.slots[0].active = true;
    e.anim.slots[1].active = true;
    e.start_dialog(360).unwrap();
    for _ in 0..200 {
        e.tick();
        e.pass(None);
        if e.dialog()
            .and_then(|d| d.current_line())
            .is_some_and(|l| l.speaker == "Chamane")
        {
            break;
        }
    }
    assert!(e
        .dialog()
        .and_then(|d| d.current_line())
        .is_some_and(|l| l.speaker == "Chamane"));
    assert!(e.anim.slots[0].active, "the SHAMANW10 slot is hidden");
    assert!(!e.anim.slots[1].active, "the SHAMAN slot is shown");
}

/// A new game in Tibet's view 7 (the shaman's), the scripts running, the
/// opening film over.
fn in_view_7(files: A2Files) -> Engine {
    let mut e = Engine::boot(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.start_new_game().unwrap();
    e.end_video();
    for _ in 0..30 {
        e.tick();
        e.pass(None);
    }
    assert_eq!(e.loop_type, LoopType::Warp);
    e.enter_view(7, (-164.394f32).to_radians(), 14.96f32.to_radians())
        .unwrap();
    e.trace = true;
    e
}

/// The place animations' frames.
fn slot_frames(e: &Engine) -> Vec<i32> {
    e.anim.slots.iter().map(|s| s.frame).collect()
}

/// L14, L49: a dialog over its film (`cinema=N,M`) as the video loop runs
/// it (FUN_0040c060 → FUN_00480830, FUN_00480840:
/// `tests/golden/dialog_loop.txt`, `film kind` rows). Its head lines (kind 0) draw the
/// panorama over the film's frame, whose place animations step; its
/// lines play, and the film's end ends it. The shipped film dialogs (71,
/// 168) have `cinema` lines only: dialog 360's head lines stand for a
/// head line over a film.
#[test]
fn a_film_dialog_s_head_lines_draw_the_panorama_over_the_film() {
    const GOLDEN: &str = include_str!("golden/dialog_loop.txt");
    let row = |k: i32| {
        GOLDEN
            .lines()
            .find_map(|l| l.strip_prefix(&format!("film kind {k}: ")))
            .unwrap()
            .to_string()
    };
    assert!(row(0).contains("panorama(0x0045a930)"));
    assert!(row(1).contains("turn(0x0040c6a0) panorama(0x0045a930)"));
    assert!(!row(2).contains("panorama") && !row(3).contains("panorama"));
    assert!(row(3).contains("dialog_frame(0x00461430)"));
    let Some(files) = game() else { return };
    let mut screen = vec![0u16; 640 * 480];
    // Without a dialog, the film does not step the place animations.
    let mut e = in_view_7(files);
    let before = slot_frames(&e);
    assert!(!before.is_empty());
    e.run_command(b"(cinema=8)");
    assert_eq!(e.loop_type, LoopType::Video);
    for _ in 0..40 {
        e.tick();
        e.pass(Some(&mut screen));
    }
    assert_eq!(slot_frames(&e), before);
    // With dialog 360 over it: its head lines step them (the panorama's
    // draw), and its lines play over the film.
    let mut e = in_view_7(game().unwrap());
    let before = slot_frames(&e);
    e.events.clear();
    e.run_command(b"(cinema=8,360)");
    assert_eq!(e.loop_type, LoopType::Video);
    let mut head_ticks = 0;
    for _ in 0..40 {
        e.tick();
        e.pass(Some(&mut screen));
        if e.film_dialog().is_some_and(|d| d.kind() == 0) {
            head_ticks += 1;
        }
    }
    assert!(head_ticks > 0);
    assert_ne!(slot_frames(&e), before);
    e.end_video();
    assert!(e.film_dialog().is_none());
}

/// L14: the film dialog is set up whatever the film's start answered
/// (FUN_0040c030 @ 0x0040c030..0x0040c054, `dialog_loop.txt`'s `film start
/// 0` row): a film that does not start leaves it to the next video, which
/// plays it and ends it.
#[test]
fn a_film_that_does_not_start_leaves_its_dialog_to_the_next_video() {
    const GOLDEN: &str = include_str!("golden/dialog_loop.txt");
    assert!(GOLDEN
        .lines()
        .any(|l| l == "film start 0: hnm_start(0x0040bf60) film_dialog_setup(0x004801a0) flag 1"));
    let Some(files) = game() else { return };
    let mut e = in_view_7(files);
    e.run_command(b"(cinema=250,360)");
    assert_eq!(e.loop_type, LoopType::Warp);
    assert_eq!(e.film_dialog().map(|d| d.number()), Some(360));
    e.run_command(b"(cinema=8)");
    assert_eq!(e.loop_type, LoopType::Video);
    let mut screen = vec![0u16; 640 * 480];
    let mut played = false;
    for _ in 0..40 {
        e.tick();
        e.pass(Some(&mut screen));
        played |= e.film_dialog().is_some_and(|d| d.current().is_some());
    }
    assert!(played, "dialog 360 does not play over film 8");
    e.end_video();
    assert!(e.film_dialog().is_none());
}

/// A click no dialog tick has taken yet when Escape ends the dialog (the
/// key callback ends it at once, @ 0x0047635c → 0x004808a0) stays in the
/// click flag @ 0x006569c9, which neither the end nor the loop type's
/// change clears: the next warp frame takes it as a click on the world
/// (the zone click FUN_0049ca80, the click scan @ 0x0045a870). A click
/// the tick took goes to the dialog only.
#[test]
fn a_click_just_before_escape_reaches_the_world() {
    let Some(files) = game() else { return };
    let mut e = Engine::boot(files, Variant::default(), Fpu::default(), 640, 480).unwrap();
    e.start_new_game().unwrap();
    e.end_video();
    for _ in 0..30 {
        e.tick();
        e.pass(None);
    }
    assert_eq!(e.loop_type, LoopType::Warp);
    e.run_command(b"(monde=1)");
    let script = DialogScript::load(e.files(), World::of_monde(1).unwrap(), Fpu::Double).unwrap();
    let numbers: std::collections::BTreeSet<u32> = script
        .com
        .iter()
        .filter_map(|l| l.id.split_once('_')?.0.trim().parse().ok())
        .collect();
    // The first that starts, ended again.
    let n = numbers
        .into_iter()
        .find(|&n| {
            let ok = e.start_dialog(n).is_ok();
            e.end_dialog();
            ok
        })
        .unwrap();
    let world_click = |e: &Engine| {
        e.events.iter().any(|x| {
            matches!(
                x,
                Event::ClickScan(_) | Event::ZoneClick { .. } | Event::DepartScan(_)
            )
        })
    };
    e.trace = true;
    for taken in [false, true] {
        e.start_dialog(n).unwrap();
        e.pass(None);
        e.click(if taken { 100.0 } else { 200.0 });
        if taken {
            e.tick();
        }
        e.events.clear();
        e.escape();
        assert_eq!(e.loop_type, LoopType::Warp);
        e.pass(None);
        assert_eq!(world_click(&e), !taken, "taken by a tick: {taken}");
        for _ in 0..30 {
            e.tick();
            e.pass(None);
        }
    }
}
