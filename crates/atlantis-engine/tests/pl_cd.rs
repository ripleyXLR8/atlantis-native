//! The Polish CD (IPS Computer Group, 1997, *Atlantis: Zapomniane
//! opowiesci*): its own build, atlantis-cd-pl-661504. Its Windows-1250
//! letters, tables and menu fonts, its edition and fixes, from the start-up a
//! new game to its first dialog line with a name typed in Polish letters, a
//! save and its load from the player screen and the LOAD list, and every
//! chapter the scripts reach, chained. The expected values are numbers only.
//!
//! Needs the folder of the CD's images (four `.iso`), or a folder with its
//! `atlantis.exe` and `BIGCD1.BIG` ... `BIGCD4.BIG`: set `ATLANTIS_DATA_PL`;
//! without it the tests are skipped.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use atlantis_data::disc_image::{DiscImage, DiscSet};
use atlantis_data::exe::{PL_CD, PL_FONTMAX_WIDTHS, PL_FONTMIN_ADVANCE};
use atlantis_data::saves::{Checkpoint, Players, PLAYERS_SIZE_FR};
use atlantis_data::sprite::{limits, read_spr_file};
use atlantis_data::{Game, StdDir, TextCodePage};
use atlantis_engine::audio::Mixer;
use atlantis_engine::checkpoint::PLAYERS_FILE;
use atlantis_engine::con_script::script::{latin1_bytes, ConItem};
use atlantis_engine::con_script::{con_track_letter, ConScript};
use atlantis_engine::hooks::DirectLoader;
use atlantis_engine::scripts::Scripts;
use atlantis_engine::subtitles::{split_subtitle, FontFace, SubtitleFont};
use atlantis_engine::sys::{Input, Key, MouseButton, Runner, Sys};
use atlantis_engine::ui::layout::{menu_number, walk_menu_text, MenuRules, MenuWalk};
use atlantis_engine::{
    BugFix, BugFixes, Engine, Event, FixData, MemStore, Options, SaveStore, Start,
};
use md5::{Digest, Md5};

const VAR: &str = "ATLANTIS_DATA_PL";
const BUILD: &str = "atlantis-cd-pl-661504";

/// The `.iso` images of `dir`, in name order; `None` without any.
fn iso_set(dir: &Path) -> Option<DiscSet> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .expect("the images' folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("iso")))
        .collect();
    paths.sort();
    if paths.is_empty() {
        return None;
    }
    let images: Vec<DiscImage> = paths.iter().filter_map(|p| DiscImage::open(p)).collect();
    assert_eq!(images.len(), 4, "four disc images in {}", dir.display());
    Some(DiscSet { images })
}

fn game(test: &str) -> Option<Game> {
    let Some(dir) = std::env::var_os(VAR) else {
        eprintln!("{VAR} not set: {test} skipped");
        return None;
    };
    let dir: &Path = dir.as_ref();
    let g = match iso_set(dir) {
        Some(set) => Game::open(Arc::new(set)).expect("the game from its images"),
        None => Game::open(Arc::new(StdDir::new(dir))).expect("the game from its folder"),
    };
    assert_eq!(g.exe.build.name, BUILD);
    Some(g)
}

/// The dialog lines' texts of a CON file, as the breaker gets them: the
/// text after "] " up to the CR.
fn dialog_texts(con: &[u8]) -> Vec<&[u8]> {
    con.split(|&c| c == b'\n')
        .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
        .filter(|l| l.first() == Some(&b'['))
        .filter_map(|l| {
            let close = l.iter().position(|&c| c == b']')?;
            let rest = &l[close + 1..];
            (!rest.iter().all(u8::is_ascii_whitespace))
                .then(|| rest.strip_prefix(b" ").unwrap_or(rest))
        })
        .collect()
}

/// The CON files (first copies over the discs), in name order.
fn con_files(g: &Game) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = g
        .big
        .names()
        .filter(|n| n.ends_with(".CON"))
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|n| {
            let data = g.big.read(&n).unwrap();
            (n, data)
        })
        .collect()
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// The texts are Windows-1250, as a Polish Windows reads them: every
/// byte of the dialog lines has a character there, the Polish letters
/// among them, and the subtitle font has a glyph for each.
#[test]
fn polish_letters_in_the_subtitles() {
    let Some(g) = game("polish_letters_in_the_subtitles") else {
        return;
    };
    let cp = g.exe.build.text_code_page;
    assert_eq!(cp, TextCodePage::Windows1250);
    let mut chars = BTreeSet::new();
    for (_, con) in con_files(&g) {
        for t in dialog_texts(&con) {
            let s = cp.decode(t);
            assert!(!s.contains('\0'), "{s}");
            chars.extend(s.chars().filter(|c| !c.is_ascii()));
        }
    }
    let got: String = chars.iter().collect();
    assert_eq!(got, "óĄąćęŁłńŚśŹźŻż„");
    let face = FontFace::bundled(cp);
    for c in &chars {
        assert!(face.has_char(*c), "no glyph for {c}");
    }
    let font = SubtitleFont::with_code_page(cp);
    let mut px = vec![0u16; 64 * 20];
    font.draw(&mut px, 64, 20, &[0xb9], 2, 2, 60, 0xffff);
    assert!(px.contains(&0xffff), "ą drawn");
}

/// The program's tables: the reference's music and sound names, 51 bag
/// objects and 9 guests, the row `Nowy gracz` (no '#', also the label), and
/// the menu width tables the port holds equal to the program's bytes (DGROUP
/// at 0x00480000, raw 0x70400). FONTMAX has 224 frames and the table 223
/// widths. They agree up to byte 0x98. From 0x99 on an entry is its own
/// glyph's width or the next glyph's: 0x99 and 0x9b, blank frames 2 pixels
/// wide, have the 15 of `š` (0x9a) and `ś` (0x9c), between them `š` its own.
/// One entry is neither: 0xe5 holds 10, where its glyph is 11 pixels wide and
/// the next one, `ć`, 17; why is not known.
/// Eight Polish letters take the next glyph's width.
#[test]
fn tables_of_this_build() {
    let Some(g) = game("tables_of_this_build") else {
        return;
    };
    let exe = &g.exe;
    assert_eq!(exe.new_player_marker, b"Nowy gracz");
    assert_eq!(exe.new_player_label, b"Nowy gracz");
    // The music and NewSound names: the reference's (the golden of
    // atlantis-data's tests, the names joined in capitals).
    let golden = include_str!("../../atlantis-data/tests/golden/scripts_music.txt");
    let value = |key: &str| {
        golden
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(' '))
            .unwrap()
            .to_string()
    };
    let digest = |names: &[String]| {
        let joined: Vec<String> = names.iter().map(|n| n.to_ascii_uppercase()).collect();
        hex(&Md5::digest(joined.join("\n").as_bytes()))
    };
    assert_eq!(exe.music_names.len().to_string(), value("music_count"));
    assert_eq!(digest(&exe.music_names), value("music_names"));
    assert_eq!(
        exe.newsound_names.len().to_string(),
        value("newsound_count")
    );
    assert_eq!(digest(&exe.newsound_names), value("newsound_names"));
    assert_eq!(exe.inventory_object_ids.len(), 51);
    assert_eq!(exe.guest_sprite_ids.len(), 9);
    let bytes = g.big.source().read("ATLANTIS.EXE").unwrap();
    assert_eq!(bytes.len(), 661_504);
    assert_eq!(bytes[0x76a09..0x76a09 + 223], PL_FONTMAX_WIDTHS);
    assert_eq!(bytes[0x76ae8..0x76ae8 + 191], PL_FONTMIN_ADVANCE);
    assert_eq!(bytes[0x76ba7..0x76ba7 + 256], exe.credit_widths);
    assert_eq!(PL_CD.credit_widths_va, 0x0048_67a7);
    let (w, h) = limits::DEFAULT;
    let frames = |n: &str| {
        let d = g.big.read(&format!("SPRITE\\2D\\{n}.SPR")).unwrap();
        read_spr_file(&d, w, h).unwrap()
    };
    let fontmax = frames("FONTMAX");
    let widths: Vec<u8> = fontmax.iter().map(|s| s.w as u8).collect();
    assert_eq!(widths.len(), 224);
    assert_eq!(widths[..0x99 - 0x20], PL_FONTMAX_WIDTHS[..0x99 - 0x20]);
    assert_eq!(
        [0x99, 0x9a, 0x9b, 0x9c].map(|b| widths[b - 0x20]),
        [2, 15, 2, 15]
    );
    assert_eq!(PL_FONTMAX_WIDTHS[0x99 - 0x20..0x9c - 0x20], [15, 15, 15]);
    assert_eq!([0xe5, 0xe6].map(|b| widths[b - 0x20]), [11, 17]);
    assert_eq!(PL_FONTMAX_WIDTHS[0xe5 - 0x20], 10);
    for b in 0x99..0xffusize {
        let (own, next) = (widths[b - 0x20], widths[b + 1 - 0x20]);
        let w = PL_FONTMAX_WIDTHS[b - 0x20];
        assert!(w == own || w == next || b == 0xe5, "{b:#x}");
    }
    for (n, count) in [
        ("FONTMAX2", 224),
        ("FONTMIN", 224),
        ("FONTMIN2", 224),
        ("CREDBLAN", 223),
        ("CREDBLEU", 223),
    ] {
        assert_eq!(frames(n).len(), count, "{n}");
    }
    let mut next_width = String::new();
    for c in "ĄĆĘŁŃÓŚŹŻąćęłńóśźż".chars() {
        let b = (0x80..=0xffu8)
            .find(|&b| TextCodePage::Windows1250.char_of(b) == c)
            .unwrap();
        let i = usize::from(b - 0x20);
        assert!(widths[i] > 2, "{c} has no glyph");
        if widths[i] != PL_FONTMAX_WIDTHS[i] {
            assert_eq!(PL_FONTMAX_WIDTHS[i], widths[i + 1], "{c}");
            next_width.push(c);
        }
    }
    assert_eq!(next_width, "ÓŻąćęśźż");
}

/// The release as shown, and the fixes the options list for it: the
/// every-build fixes and the 1998 program's hexagon; not the German `ß`
/// one (0xe1 is `á` here, a glyph of its fonts), nor the disc revisions
/// (the fonts and credits are the same on every disc).
#[test]
fn edition_and_fixes_of_this_cd() {
    let Some(g) = game("edition_and_fixes_of_this_cd") else {
        return;
    };
    assert_eq!(
        g.edition().to_string(),
        "CD, Polish (IPS Computer Group, November 1997 build)"
    );
    let b = g.exe.build;
    assert!(b.players_1997 && b.subtitle_click_cycle && !b.bitmap_subtitles);
    let data = FixData::of(&g);
    assert!(!data.sharp_s && !data.disc_revisions);
    let own: Vec<BugFix> = BugFix::of_game(&g)
        .into_iter()
        .filter(|f| !f.of_every_build())
        .collect();
    assert_eq!(own, [BugFix::HexagonPieces]);
}

struct Headless {
    sys: Rc<Sys>,
    runner: Runner,
    now: u64,
    sound: Vec<f32>,
    alive: bool,
}

impl Headless {
    fn new(g: Game, opts: Options) -> Headless {
        let sys = Sys::new(Mixer::new());
        Headless {
            runner: Runner::new(sys.clone(), atlantis_engine::run(sys.clone(), g, opts)),
            sys,
            now: 0,
            sound: vec![0.0; 2 * (22050 * 16 / 1000)],
            alive: true,
        }
    }

    fn step(&mut self) -> bool {
        self.alive = self.runner.step(self.now);
        self.sys.mixer.fill(&mut self.sound, 22050, 2);
        self.now += 16;
        self.alive
    }

    fn steps(&mut self, n: usize) {
        for _ in 0..n {
            if !self.step() {
                break;
            }
        }
    }

    fn click(&mut self, x: i32, y: i32) {
        let button = MouseButton::Left;
        // The pointer moves a poll before the press: a poll that sees a
        // press edge does not pump the WM_MOUSEMOVE (0x0041a2b5).
        self.sys.push_input(Input::MouseMove { x, y });
        self.step();
        self.sys.push_input(Input::MouseDown { button, x, y });
        self.step();
        self.sys.push_input(Input::MouseUp { button, x, y });
        self.steps(3);
    }

    fn key(&mut self, k: Key) {
        self.sys.push_input(Input::KeyDown(k));
        self.sys.push_input(Input::KeyUp(k));
        self.steps(2);
    }

    fn until(&mut self, n: usize, mut f: impl FnMut(&Headless) -> bool) -> bool {
        for _ in 0..n {
            if f(self) || !self.step() {
                return f(self);
            }
        }
        false
    }
}

fn menus(t: &Rc<RefCell<Vec<Event>>>, m: &str) -> usize {
    t.borrow()
        .iter()
        .filter(|e| matches!(e, Event::Menu(n) if n == m))
        .count()
}

/// From the start-up to the player screen: clicks through the films.
fn to_player_screen(h: &mut Headless, trace: &Rc<RefCell<Vec<Event>>>) -> bool {
    for _ in 0..100 {
        h.steps(30);
        if menus(trace, "SELEMENU.TXT") > 0 {
            return true;
        }
        h.click(320, 240);
    }
    false
}

/// The text of the dialog line `letter` of section `section` in the CON
/// of `chapter`.
fn line_text(g: &Game, chapter: u32, section: i32, letter: char) -> Option<Vec<u8>> {
    let con = g.big.read(&format!("SCENAR\\CHAPI{chapter:03}.CON"))?;
    let script = ConScript::parse(&con);
    script
        .sections()
        .iter()
        .filter(|s| s.id == section)
        .find_map(|s| {
            s.items
                .iter()
                .filter_map(|i| match i {
                    ConItem::Line(l) => Some(l),
                    ConItem::Set { .. } => None,
                })
                .enumerate()
                .find(|(k, _)| con_track_letter(*k) == letter)
                .map(|(_, l)| latin1_bytes(&l.text))
        })
}

/// The number of 14-pixel row bands above y 0x1ce, from x 5, holding the
/// subtitles' white (0xffff) over at least `min` pixels, counted up from
/// the bottom row until a band without.
fn white_rows(screen: &[u16], min: usize) -> usize {
    let mut n = 0;
    loop {
        let y0 = 0x1ce - (n as i32 + 2) * 14;
        if y0 < 0 {
            return n;
        }
        let white = (y0..y0 + 14)
            .flat_map(|y| (5..635).map(move |x| (x, y)))
            .filter(|&(x, y)| screen[y as usize * 640 + x as usize] == 0xffff)
            .count();
        if white < min {
            return n;
        }
        n += 1;
    }
}

/// From the start-up: the logos, the player screen, a new player, the
/// first chapter, the clicks through the opening to the first dialog line
/// with a subtitle: CHAPI001's first line, its rows as the original's
/// breaker cuts them, that many rows of white on the screen; then the line
/// played with that many rows.
#[test]
fn new_game_to_the_first_dialog() {
    let Some(g) = game("new_game_to_the_first_dialog") else {
        return;
    };
    let Some(probe) = game("new_game_to_the_first_dialog") else {
        return;
    };
    let trace = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(MemStore::new());
    let opts = Options {
        trace: Some(trace.clone()),
        saves: store.clone(),
        start: Start::Boot,
        subtitles: true,
        ..Options::default()
    };
    let mut h = Headless::new(g, opts);
    assert!(to_player_screen(&mut h, &trace), "no player screen");
    h.steps(10);
    h.click(200, 259);
    // "Łoś": `Ł` (0xa3) and `ś` (0x9c) are within the name entry's
    // 0x20..0xa7 in Windows-1250.
    for c in "Łoś".chars() {
        h.key(Key::Char(c));
    }
    h.steps(8);
    h.key(Key::Enter);
    assert!(
        h.until(2000, |_| trace.borrow().contains(&Event::ChapterLoaded(1))),
        "chapter 1 not loaded"
    );
    // The player row as typed, in a players.atl of 95 bytes.
    let file = store.read(PLAYERS_FILE).expect("players.atl");
    assert_eq!(file.len(), PLAYERS_SIZE_FR);
    let marker = probe.exe.new_player_marker.clone();
    let players = Players::read_rows(&file, &marker, false).expect("the players");
    assert!(
        (0..players.player_count()).any(|i| players.name(i) == b"\xa3o\x9c"),
        "{:?}",
        (0..players.player_count())
            .map(|i| players.name(i).to_vec())
            .collect::<Vec<_>>()
    );
    let mut found = None;
    for _ in 0..400 {
        let seen = trace.borrow().len();
        h.steps(15);
        let before = h.sys.screen.borrow().clone();
        h.steps(5);
        let moving = *h.sys.screen.borrow() != before;
        let hit = trace.borrow()[seen..].iter().find_map(|e| match e {
            Event::Line {
                section, letter, ..
            } => Some((*section, *letter)),
            _ => None,
        });
        if let Some((section, letter)) = hit {
            if let Some(text) = line_text(&probe, 1, section, letter) {
                let trimmed = text.trim_ascii_end().to_vec();
                if !trimmed.is_empty() {
                    found = Some((section, letter, trimmed));
                    break;
                }
            }
        }
        // Clicks skip the films (a moving screen) only: a press in the
        // pause after one (the StopMusik fade polls nothing, FUN_0042a100
        // @ 0x0042aed0) is a press edge for the next line's first poll,
        // which it would end.
        if !h.sys.mouse_locked() && moving {
            h.click(320, 240);
        }
    }
    let (section, letter, text) = found.expect("no dialog line");
    let con = probe.big.read("SCENAR\\CHAPI001.CON").unwrap();
    let raw = dialog_texts(&con)[0];
    assert_eq!(raw.trim_ascii_end(), &text[..], "not CHAPI001's first line");
    let rows = split_subtitle(raw);
    let mut drawn = 0;
    for _ in 0..200 {
        h.step();
        let n = white_rows(&h.sys.screen.borrow(), 15);
        if n >= rows.len() {
            drawn = n;
            break;
        }
    }
    assert_eq!(drawn, rows.len(), "the first line's rows on the screen");
    assert!(
        h.until(3000, |_| trace.borrow().iter().any(|e| matches!(
            e,
            Event::LinePlayed { section: s, letter: l, subtitles, .. }
                if *s == section && *l == letter && *subtitles == rows.len()
        ))),
        "the line's subtitles"
    );
    h.sys.push_input(Input::Quit);
    assert!(h.until(600, |hh| !hh.alive), "the game did not end");
}

/// The chapters of `g` the scripts reach from chapter 1, breadth first
/// along their `Chapter=` commands (the chapters with a CON file).
fn chapter_chain(g: &Game) -> Vec<u32> {
    let mut links: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (name, con) in con_files(g) {
        let Some(n) = name
            .strip_prefix("SCENAR\\CHAPI")
            .and_then(|r| r.strip_suffix(".CON"))
            .and_then(|r| r.parse::<u32>().ok())
        else {
            continue;
        };
        let text = String::from_utf8_lossy(&con).to_ascii_lowercase();
        let mut to = Vec::new();
        for (at, _) in text.match_indices("chapter") {
            let rest = text[at + 7..].trim_start();
            if let Some(v) = rest.strip_prefix('=') {
                let digits: String = v
                    .trim_start()
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                if let Ok(d) = digits.parse() {
                    to.push(d);
                }
            }
        }
        links.insert(n, to);
    }
    let mut order = Vec::new();
    let mut seen = BTreeSet::from([1]);
    let mut queue = VecDeque::from([1]);
    while let Some(c) = queue.pop_front() {
        order.push(c);
        for &d in &links[&c] {
            if links.contains_key(&d) && seen.insert(d) {
                queue.push_back(d);
            }
        }
    }
    assert_eq!(seen.len(), links.len(), "every chapter reached");
    order
}

/// The whole story's chapters chained: from a new game, each chapter the
/// scripts reach entered in turn as a `Chapter=` command enters it (the
/// checkpoint written, then players.atl, the chapter's CON loaded and its
/// /INIT run), each checkpoint parsed back with its chapter.
#[test]
fn every_chapter_chained() {
    let Some(g) = game("every_chapter_chained") else {
        return;
    };
    let chain = chapter_chain(&g);
    assert_eq!(chain.len(), 75);
    let store = Rc::new(MemStore::new());
    let sys = Sys::new(Mixer::new());
    let s2 = sys.clone();
    let st = store.clone();
    let steps = chain.clone();
    let mut r = Runner::new(sys.clone(), async move {
        let mut e = Engine::new(s2, g, Rc::new(DirectLoader));
        e.saves = st;
        let marker = e.game.exe.new_player_marker.clone();
        e.players = Players::new(&marker);
        e.players.layout_1997 = e.game.exe.build.players_1997;

        e.player = e.players.create(b"Ana").expect("a row");
        let mut scripts = Scripts::default();
        e.load_checkpoint(&mut scripts, false).await;
        for c in steps.into_iter().skip(1) {
            scripts
                .exec_set(&mut e, None, &format!("chapter={c}"))
                .await;
            assert_eq!(e.chapter, c);
        }
    });
    let mut t = 0;
    while r.step(t) {
        t += 16;
        assert!(t < 16 * 2_000_000, "the chapter changes did not end");
    }
    for &c in chain.iter().skip(1) {
        let name = format!("pa{c}.gam");
        let cp = store.read(&name).unwrap_or_else(|| panic!("{name}"));
        let cp = Checkpoint::parse(&cp).expect("a checkpoint");
        assert_eq!(u32::from(cp.chapter), c, "{name}");
    }
    let file = store.read(PLAYERS_FILE).unwrap();
    assert_eq!(file.len(), PLAYERS_SIZE_FR);
}

/// A checkpoint of chapter 2 for the player "Ana" in `store`, as the
/// chapter change writes it (`Chapter=2`: the checkpoint, then
/// players.atl).
fn checkpoint_of_chapter_2(g: Game, store: Rc<MemStore>) {
    let sys = Sys::new(Mixer::new());
    let s2 = sys.clone();
    let mut r = Runner::new(sys.clone(), async move {
        let mut e = Engine::new(s2, g, Rc::new(DirectLoader));
        e.saves = store;
        let marker = e.game.exe.new_player_marker.clone();
        e.players = Players::new(&marker);
        e.players.layout_1997 = e.game.exe.build.players_1997;

        e.player = e.players.create(b"Ana").expect("a row");
        let mut scripts = Scripts::default();
        e.load_checkpoint(&mut scripts, false).await;
        scripts.exec_set(&mut e, None, "chapter=2").await;
    });
    let mut t = 0;
    while r.step(t) {
        t += 16;
        assert!(t < 16 * 200_000, "the chapter change did not end");
    }
}

/// The centre of record `n` of a menu as the build walks it.
fn record_centre(g: &Game, file: &str, n: usize) -> (i32, i32) {
    let text = g.big.read(&format!("SPRLIST\\{file}")).unwrap();
    let mut walk = MenuWalk::default();
    let rules = MenuRules::of_build(g.exe.build, &BugFixes::NONE);
    let number = menu_number(file).unwrap() as i32;
    walk_menu_text(&text, number, -1, 0, 0, rules, &mut walk);
    let r = walk.records[n];
    (
        i32::from(r.x) + i32::from(r.w) / 2,
        i32::from(r.y) + i32::from(r.h) / 2,
    )
}

/// A save and its load: the checkpoint of a chapter change (players.atl of
/// 95 bytes), the player chosen on the player screen (its checkpoint
/// loaded), then the in-game menu's LOAD list with that checkpoint and its
/// load.
#[test]
fn save_and_load() {
    let Some(g) = game("save_and_load") else {
        return;
    };
    let Some(g2) = game("save_and_load") else {
        return;
    };
    let Some(probe) = game("save_and_load") else {
        return;
    };
    let store = Rc::new(MemStore::new());
    checkpoint_of_chapter_2(g, store.clone());
    assert!(store.read("pa2.gam").is_some(), "{:?}", store.list());
    assert_eq!(
        store.read(PLAYERS_FILE).map(|p| p.len()),
        Some(PLAYERS_SIZE_FR)
    );
    let trace = Rc::new(RefCell::new(Vec::new()));
    let opts = Options {
        trace: Some(trace.clone()),
        saves: store.clone(),
        start: Start::Boot,
        ..Options::default()
    };
    let mut h = Headless::new(g2, opts);
    assert!(to_player_screen(&mut h, &trace), "no player screen");
    h.steps(10);
    let loaded = |t: &Rc<RefCell<Vec<Event>>>| {
        t.borrow()
            .iter()
            .filter(|e| matches!(e, Event::CheckpointLoaded(n) if n == "pa2.gam"))
            .count()
    };
    // The player's row, a double click: its checkpoint.
    h.click(200, 259);
    h.click(200, 259);
    assert!(
        h.until(2000, |_| loaded(&trace) > 0),
        "pa2.gam not loaded from the player screen"
    );
    // Escape in the place: the in-game menu; LOAD: the list with the
    // checkpoint; a double click on its row loads it again.
    let mut menu = false;
    for _ in 0..400 {
        h.steps(30);
        if h.sys.mouse_locked() {
            h.key(Key::Escape);
            if h.until(10, |_| menus(&trace, "MAINMENU.TXT") > 0) {
                menu = true;
                break;
            }
        } else {
            h.click(320, 240);
        }
    }
    assert!(menu, "the in-game menu did not open");
    h.steps(10);
    let load = record_centre(&probe, "MAINMENU.TXT", 0);
    h.click(load.0, load.1);
    assert!(
        h.until(30, |_| menus(&trace, "LOADMENU.TXT") > 0),
        "no LOAD list"
    );
    h.sys.push_input(Input::MouseMove { x: 639, y: 0 });
    h.steps(10);
    let row = (200, 0x6e + 11);
    h.click(row.0, row.1);
    h.click(row.0, row.1);
    assert!(
        h.until(2000, |_| loaded(&trace) > 1),
        "pa2.gam not loaded from the LOAD list"
    );
    h.sys.push_input(Input::Quit);
    assert!(h.until(600, |hh| !hh.alive), "the game did not end");
}
