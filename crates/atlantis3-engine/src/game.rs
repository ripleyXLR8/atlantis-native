//! The game from launch to the places: the loop modes of `Game.exe`'s frame
//! task (@ 0x004d5c90) that the first chapters use: the intro (mode 1), the
//! warp (mode 3, `AtlWarp_continue` @ 0x0043ff20) and the videos (mode 4,
//! `AtlHnm_continue` @ 0x00421c10), with the chapter scripts run by
//! *Atlantis II*'s interpreter under *Atlantis III*'s rules
//! (`atlantis2_engine::script::a3`).
//!
//! Time is the caller's: [`Game::step`] is given the seconds since the
//! start, once per displayed frame. The menus are not ported: after the
//! intro, [`Game::new_game`] does what the start page's empty player slot
//! does.

use std::sync::Arc;

use atlantis2_data::defnames::DefNames;
use atlantis2_data::wam::{self, Wam};
use atlantis2_engine::camera::direction_angles;
use atlantis2_engine::look::Look;
use atlantis2_engine::script::{AnimOp, DialStart, Host, Script};
use atlantis2_engine::turn::{Turn, Zoom};
use atlantis2_engine::warp::{A3Raster, FRAME_TO_FACE};
use atlantis2_engine::{Camera, Fpu, Renderer, Variant};
use atlantis3_data::spr::{Bank, Depth, Target};
use atlantis3_data::A3Files;

use crate::audio::{csm_gain, Audio, CHANNEL_CINEMA, CHANNEL_MUSIC, CHANNEL_PLACE, CHANNEL_VOICE};
use crate::cinema::Cinema;
use crate::menu::PagePixel;
use crate::music2004::{GameBackend, Music2004, OggSlots};
use crate::place_anim::Slots;
use crate::px::{Faces, Surface};
use crate::startup::Startup;
use crate::with_px;
use atlantis2_engine::crt::Rand;
use atlantis2_engine::place_sound::{sources, Source};
use atlantis3_data::coord::Coord;
use std::collections::{BTreeMap, HashMap};

mod anim_sounds;
mod board;
mod carte2004;
mod credits;
mod dialog2004;
mod film;
mod frame_tab;
mod hooks;
mod inventory2004;
mod menus2004;
mod pages;
mod puzzles2004;
mod sfx;
mod sfx2004;
mod subtitles;

pub use board::BoardInput;
pub use credits::{Credits, Print};
pub use dialog2004::DialogMedia2004;
#[doc(hidden)]
pub use hooks::star_room_tables;
pub use hooks::Screen;
pub use subtitles::{TextPrint, VoiceSlotState};

/// A decoded sound: rate, channels, interleaved samples.
type Decoded = (u32, u16, Arc<Vec<i16>>);

/// A gap of the game's clock over which the 15 Hz tick's seconds
/// accumulator drops the time instead of counting it (the float 10.0
/// @ 0x0070049c, compared @ 0x0043e59b).
const STALL_DROPPED: f64 = 10.0;

/// How long no output may leave a dialog voice's channel in place past the
/// voice's length before the line is taken as over (seconds).
const VOICE_STALL: f64 = 0.25;

/// The decoded sounds kept for replays (bytes of samples), the sounds a
/// channel plays aside.
const SOUND_CACHE_BYTES: usize = 48 << 20;

/// The world folders (@ 0x004150b0..0x004151f0, index = `MONDE`).
pub const WORLDS: [&str; 6] = ["", "hoggar", "ldm", "bagdad", "paleo", "inter"];

/// The warp's field of view, 76°, as the 25 Hz ticks set it (@ 0x004409f0,
/// [`dialog_fov`]: the 1/180 is a double).
fn warp_fov(fpu: Fpu) -> f32 {
    dialog_fov(fpu, 76.0)
}

/// The zone aim of *Atlantis III* (@ 0x004634a0): the points summed on the
/// x87 stack and rounded to float once, then their direction's angles.
pub fn zone_aim_a3(fpu: Fpu, points: &[[f32; 3]]) -> (f32, f32) {
    let mut s = [0f64; 3];
    for p in points {
        for (i, v) in s.iter_mut().enumerate() {
            *v = fpu.add(f64::from(p[i]), *v);
        }
    }
    direction_angles(fpu, s.map(|v| fpu.f32(v)))
}

/// Why the game cannot start.
#[derive(Debug)]
pub enum GameError {
    Missing(String),
    Script(String),
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::Missing(n) => write!(f, "{n}: not found"),
            GameError::Script(e) => write!(f, "script: {e}"),
        }
    }
}

impl std::error::Error for GameError {}

/// The loop mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Mode 1: the intro.
    Intro,
    /// Mode 3: the panorama.
    Warp,
    /// Mode 4: a cinematic (CryoMovie) or a travel video (Hnm_Framer).
    Video,
    /// Mode 7: the inventory over the frozen warp.
    Inventory,
    /// Mode 8: the subject menu over the frozen warp.
    Subjects,
    /// Mode 5: a dialog (`AtlDial_Continue` @ 0x0040d3e0).
    Dialog,
    /// Mode 6: a menu page (@ 0x004591a0).
    Menu,
    /// Modes 9..18: a full-screen puzzle or map ([`Screen`]).
    Screen,
    /// The 2004 program's modes 13..21: a mini-game
    /// ([`crate::puzzles2004`]).
    Puzzle2004,
    /// The 2004 program's mode 10: the Gameboy (`AtlCarte`, FUN_00409ed0).
    Carte2004,
    /// Nothing to show (before the intro, after the game stopped).
    Idle,
}

/// A video being played.
struct Playing {
    cinema: Cinema,
    /// When it started (the game's seconds).
    start: f64,
    /// A travel video (Hnm_Framer, silent, 15 fps by the clock), drawn
    /// with the move's transition sprites.
    travel: bool,
    /// The mode to go back to (@ 0x0075609c).
    back: Mode,
    /// The frame drawn last.
    shown: u32,
    /// The caption (`loc\text\<lang>\CineNNN.txt`) and its fade.
    caption: Option<crate::caption::CaptionFade>,
    /// The move's transition sprites (`spf\SPF640\<world>\`, `SPF800` with WarpRes 1024).
    spf: Vec<Bank>,
    /// A travel video's rate (0x00756488), the time of its last frame
    /// (0x00756440, the start's at first) and "no continue call yet"
    /// (0x0075649e, set by `AtlHnm_start`, cleared by every call).
    fps: u32,
    last: f64,
    fresh: bool,
    /// The cue lines (`hnm\cineNNN.txt`): the line, shown, done.
    cues: Vec<(atlantis3_data::cine_txt::Cue, bool, bool)>,
}

/// The subtitle line (@ 0x0074f338): the text, its colour, and whether it
/// is a caption (flag 0x00755751).
#[derive(Clone, Debug)]
struct Subtitle {
    text: Vec<u8>,
    rgb: [u8; 3],
    caption: bool,
}

/// A move in progress (the globals @ 0x00756074..0x00756094).
#[derive(Clone, Debug, Default)]
struct Moving {
    turn: Option<Turn>,
    pending: bool,
    next: Option<u32>,
    arrival: (f32, f32),
}

/// The place the player is in.
#[derive(Default)]
struct Place {
    wam: Wam,
    name: String,
    view: Option<u32>,
    /// The six faces, in the display's format.
    faces: Faces,
    /// The cube file the faces come from.
    cube: String,
}

/// The game.
pub struct Game {
    files: A3Files,
    pub startup: Startup,
    /// The port's bug fixes the game started with ([`crate::Fixes`]).
    pub fixes: crate::Fixes,
    width: usize,
    height: usize,
    /// The screen, in the display's format (`PixelFormat`).
    screen: Surface,
    pub audio: Audio,
    names: DefNames,
    script: Option<Box<Script>>,
    /// The world (`MONDE`, @ 0x0077bd04): the folders of the cubes, place
    /// animations, cinematics and music.
    world: i32,
    mode: Mode,
    /// The game's clock (seconds) at the last step.
    now: f64,
    /// The 15 Hz tick's last time and the warp step's 25 Hz accumulator
    /// (@ 0x007592a0) and its last time (@ 0x00759298).
    tick_last: f64,
    look_acc: f32,
    look_last: Option<f64>,
    /// An `AngleWarpXNow` run by the dialogs' camera while the script was
    /// borrowed: the script's angle (`Script::angle_x`) to set when it is
    /// back ([`Game::run_command_now`]).
    angle_x_now: Option<f32>,
    place: Place,
    camera: Camera,
    /// *Atlantis Evolution*'s 2004 ship node and `TANGAGEWARP` pitching
    /// (only the 2004 program uses it).
    ship: crate::tangage::Ship,
    /// The previous frame's time: the 2004 pitching's step takes the
    /// previous frame routine's duration (FUN_004a2630, the float
    /// 0x00719d94 the frame routine @ 0x004a14d0..0x004a15ea measures).
    ship_last: Option<f64>,
    look: Look,
    renderer: Renderer,
    zoom: Zoom,
    moving: Moving,
    /// The camera's angles at the last Escape press (0x0077e648 /
    /// 0x0078111c, stored by the keyboard callback with 0x004408e0
    /// @ 0x0042ac35 before the Escape handler): the in-game menu's
    /// `BT_BACK` enters the view again with them ([`Game::reenter_view`]).
    escape_angles: (f32, f32),
    /// The save's quaternion (0x0077b678..0x0077b684, copied by the
    /// writer through 0x00441080): identity at start (0x0043f0e0), the
    /// camera's at each Escape from the warp (0x00441000 @ 0x0042ad41,
    /// before the menu's capture) and the loaded one (0x00441040). Not
    /// the live camera: a `SAVE=n` quick save keeps the last of those.
    saved_quaternion: [f32; 4],
    centre: Option<usize>,
    /// The view's place animations, the faces they are drawn into, the
    /// C library's `rand` and the 15 Hz tick count with its "a tick
    /// passed" flag for the animations (@ 0x0077ad78, 0x0077addc).
    slots: Slots,
    spw_cache: HashMap<String, Option<Arc<Bank>>>,
    work: Faces,
    rand: Rand,
    ticks: u32,
    anim_tick: bool,
    video: Option<Playing>,
    /// *Atlantis Evolution*'s 2004 film (`AtlBink`, loop mode 5:
    /// [`Mode::Video`] here), its sound track (which plays on after the
    /// film's natural end), the `%` of the last `CINEMA=` line (0x006ac080)
    /// and the `#CINEMATIQUES#` names ([`film`]).
    film: Option<film::FilmPlaying>,
    film_sound: Option<crate::film2004::FilmSound>,
    /// The cine-in or cine-out running (0x006e01f0 / 0x006e01f4), the
    /// cine-in and cine-out wanted (0x006e01e8 / 0x006e01ec, set by every
    /// `CINEMA=`) and Escape / Space in loop mode 5 (0x006e9e70).
    film_cine: Option<film::Cine>,
    film_cine_in: bool,
    film_cine_out: bool,
    /// 0x006e01e0: the last film's travel flag, as `AtlBink_Start` sets it
    /// after its frame rate check (@ 0x00402449); kept across films.
    film_traj: bool,
    /// 0x006e01f4 left at 1 outside loop mode 5: a cine-in whose
    /// `AtlBink_Start` failed with a cine-out wanted ([`film`]); the next
    /// film's passes run that cine-out.
    film_cine_out_stale: bool,
    film_skip_key: bool,
    /// `AtlBink_Start` ran while the script was out of the game (a
    /// `CINEMA=` without cine-in): its `NUMFRAMEVIDEO` := 0 is written
    /// when the script is back ([`Game::with_script`]).
    numframevideo_reset: bool,
    /// `VUEANGLES` entering its view: FUN_00442c80's `turn` 0.
    view_no_turn_2004: bool,
    /// The 2004 full-screen sprite (`SPRPLEINECRAN`, the bank name
    /// 0x0070c970): its name and bank, drawn over every warp draw.
    spr_plein_ecran: Option<(String, Bank)>,
    /// The 2004 program's dialog running (`AtlDial`, 0x006e6f5c), its
    /// data (read at the first `DIAL`) and the player perso (`PLAYERNAME`,
    /// 0x006e6f40).
    dialog2004: Option<dialog2004::Dialog2004>,
    /// The 2004 program's "a dialog runs" byte (atlantis4-cd-en-3022848
    /// 0x006e6f58: := 1 by `AtlDial_Start` @ 0x00410219 after the first
    /// line's `Perform`, := 0 by `AtlDial_Close` @ 0x00411273), any dialog
    /// (light, voice-over or not).
    dialog_on_2004: bool,
    dialogs2004: Option<atlantis3_data::evolution2004_dialog::Dialogs2004>,
    player_2004: String,
    film_percent: f32,
    cinematiques: atlantis3_data::evolution2004_film::Cinematiques,
    /// The 2004 program's `#SONS#` (`PLAYSOUND`'s files).
    sons: atlantis3_data::evolution2004_film::Cinematiques,
    /// The 2004 program's `AtlSound` samples and channels.
    sfx2004: sfx2004::Sfx2004,
    /// The intro's videos still to play ([`intro_videos`]).
    intro_next: Vec<(&'static str, u32)>,
    /// The 2004 program's start-up logos still to play (FUN_0045e970:
    /// `loc\text\<SousTitre>\logos.txt`'s films, last first); `Some`
    /// while the logo sequence runs (loop mode 1).
    logos_2004: Option<Vec<String>>,
    /// The 2004 program's `Puzzles` counters (`Atlantis4.cfg`,
    /// 0x00719b58..), written back by its options' writer.
    puzzles_2004: [i32; 8],
    /// The 2004 program's mini-games ([`crate::puzzles2004`]).
    puzzles2004: puzzles2004::State,
    /// The 2004 program's Gameboy (`AtlCarte`, mode 10).
    carte2004: carte2004::State,
    /// The previous frame's duration (FUN_004a2630), seconds.
    frame_t: f32,
    /// The click flags (@ 0x007592b8, double click @ 0x007592bb) and the
    /// last left press (@ 0x00759280).
    click: bool,
    double_click: bool,
    last_press: Option<f64>,
    /// The cursor: `spr\Interface.spr`, its frame range and frame, and the
    /// time of its last step (@ 0x00756570..0x00756578, 0x00756500).
    interface: Option<Bank>,
    cursor_range: (i32, i32),
    cursor_frame: i32,
    cursor_time: f64,
    /// The place sprite under the centre in the frame drawn (the sprite
    /// pass's hit test, @ 0x00440bf0 → @ 0x00439940): its state's click
    /// kind (@ 0x007594e4 + 0x490 slot) and the cursor kind (@ 0x0076e928:
    /// 1 object, 2 character).
    cursor_hit: Option<(i32, i32)>,
    /// The music (`STARTMUSIK`): the file playing, to start it again after
    /// a cinematic (@ 0x00433d00).
    music: Option<String>,
    /// *Atlantis Evolution*'s 2004 music ([`crate::music2004`]): its slots,
    /// their streams, and the files they opened (for the log and tests).
    pub music2004: Music2004,
    music2004_streams: OggSlots,
    pub music2004_opened: Vec<String>,
    /// The sounds decoded so far, by file.
    sounds: HashMap<String, Option<Decoded>>,
    /// The place's `Coord` file, the listener's position (@ 0x0074e898)
    /// and the active place sounds by object name (the map of
    /// `AtlBruitages_InitWarp` @ 0x00401f30).
    coord: Coord,
    listener: [f32; 3],
    place_sounds: BTreeMap<String, Source>,
    /// The place sounds playing, one per sound file (the sound map
    /// 0x00759340 holds one CSM sound per name), on the channels
    /// `CHANNEL_PLACE + k`: the file and the position it was started at.
    place_voices: Vec<Option<(String, [f32; 3])>>,
    /// The interdimension's swaying camera: its amplitude and phase.
    sway: crate::sway::Sway,
    /// A dialog the port does not play: the waiting section goes on at the
    /// next warp frame, as after the dialog's end.
    resume_next: bool,
    /// The free pointer of the inventory and the subject menu
    /// (@ 0x007592b0, 0x007592b4) and the mode they return to
    /// (@ 0x007564e0).
    pointer: (i32, i32),
    prev_mode: Mode,
    inventory: crate::inventory::Inventory,
    /// The world's banks: `<World>Objets.SPR`, `<World>ObjetsEnMain.SPR`,
    /// `<World>SujetsNN.spr` (opened by `MONDE`), `fleche.SPR`.
    objects: Option<Bank>,
    objects_hand: Option<Bank>,
    /// `Objects.txt` of the subtitle language (the hover label's names).
    object_names: Option<atlantis3_data::objects::ObjectNames>,
    /// Tests: the place frame hook's runs (0x004c27d0) since the last reset.
    hook_calls: u32,
    /// Tests: the text the inventory's hover label drew this frame.
    label_text: Option<Vec<u8>>,
    subjects_bank: Option<Bank>,
    arrows: Option<Bank>,
    banks_world: i32,
    /// The 2004 program's disc of the banks (`CHANGECD=n`, 1..4; 0 none).
    disc_2004: i32,
    /// The 2004 program's followers and object shown big
    /// ([`inventory2004`]).
    inv2004: inventory2004::State,
    /// The place sprite under the centre when a click was made (the
    /// render's hit, @ 0x0077b670): its slot's character or object id and
    /// click kind.
    sprite_hit: Option<(i32, i32)>,
    /// The disc in the drive (`CurrentCD` of the saves, @ 0x00789d38;
    /// never set by the GOG build's code paths met so far: 0). The CD's
    /// program sets it to every non-zero `CHANGECD` mask
    /// (atlantis3-cd-fr-3379200 @ 0x00457903).
    current_cd: i32,
    /// The release of the install's program (GOG.com's when it is not
    /// known, as for the tests' data without an executable).
    release: atlantis3_data::Release,
    /// The spinning top's handler armed (@ 0x007899d3).
    /// The credits page (menu page 9), after the ending.
    credits: Option<credits::Credits>,
    /// The places' hooks' state ([`hooks`]).
    puzzles: hooks::Puzzles,
    /// A right click not yet seen by a screen.
    right_clicked: bool,
    /// Tests replaying the script harness: every move turns (see
    /// [`Game::set_harness_turns`]).
    harness_turns: bool,
    /// Values the next script-visible `rand()` calls return (tests: the
    /// original seeds `rand` with the clock).
    rand_queue: std::collections::VecDeque<i32>,
    /// The player number of the save names (1) and the saves written,
    /// by file name; also kept in `save_dir` when one is given.
    player: i32,
    saves: HashMap<String, Vec<u8>>,
    pub save_dir: Option<std::path::PathBuf>,
    /// The save files written since [`Game::take_written_saves`], by name
    /// (an app that keeps the saves elsewhere than a folder).
    saves_written: Vec<String>,
    /// The clock of the saves' `DateAndTime`, in seconds since 1970.
    pub unix_time: fn() -> i64,
    /// `Atlantis3.cfg`'s play-time counter in use (@ 0x00789bf0: the
    /// player slot chosen on the start page less one, −1 none until then)
    /// and the clock's time it last counted from (@ 0x00789b58).
    play_slot: Option<usize>,
    play_mark: f64,
    /// The local time zone's offset from UTC at that time, in seconds:
    /// the saves are stamped in local time (`_strdate` / `_strtime`). The
    /// apps give the system's; 0 (UTC) by default.
    pub utc_offset: fn() -> i64,
    /// The text resources (loaded at the first text) and the subtitle
    /// line.
    texts: Option<crate::text::Texts>,
    subtitle: Option<Subtitle>,
    /// The world's dialogs (loaded at each `MONDE`), the dialog playing,
    /// its renderer at the dialog surface's size and the dialog's 15 Hz
    /// tick byte (@ 0x0077adde).
    dialogs: Option<crate::dialog::Dialogs>,
    running: Option<crate::dialog::Running>,
    dialog_renderer: Renderer,
    dialog_tick: bool,
    /// The field of view (@ 0x007182dc, radians).
    camera_fov: f32,
    /// The speakers' heads by (mesh, stand), loaded at their first line.
    heads: HashMap<(String, i32), Option<atlantis2_engine::head::Head>>,
    /// The menu page shown (mode 6).
    /// The menu pages (loop mode 6, [`crate::menu::Menus`]).
    menus: crate::menu::Menus,
    /// Tests: the dialog events logged, and the voice model (a voice
    /// plays for n `IsPlaying` calls).
    #[doc(hidden)]
    pub dialog_events: Option<Vec<String>>,
    #[doc(hidden)]
    pub voice_model: Option<u32>,
    /// Tests: the speakers' ticks and heads (off: as a harness that stubs
    /// them, no `rand` drawn by the eyes).
    #[doc(hidden)]
    pub dialog_heads: bool,
    /// The script asked to stop.
    pub quit: bool,
    /// What the scripts did that the port does not play yet (logged once
    /// each).
    pub not_ported: Vec<String>,
    /// The C code's sound objects and the voice slots ([`sfx`]).
    csounds: sfx::CSounds,
    /// Tests: the observation log of the board goldens (commands the C
    /// code runs, shows / hides, animation calls, sounds, voices, scans,
    /// `rand` draws, sprite calls, flips); `None` in play, where nothing
    /// is recorded.
    #[doc(hidden)]
    pub trace: Option<Vec<String>>,
    /// Tests: the digest a traced flip records of the screen.
    #[doc(hidden)]
    pub trace_digest: Option<fn(&[u16]) -> String>,
    /// Tests: the panorama replaced by black (the emulation harnesses'
    /// `warp=flat`).
    #[doc(hidden)]
    pub flat_warp: bool,
    /// Tests: every view entry logged `view <n>` at its start, and a
    /// cinematic logged `cinema <file>` and taken as played at once (the
    /// tower harness's stub of `AtlHnm_start`).
    #[doc(hidden)]
    pub trace_views: bool,
    #[doc(hidden)]
    pub stub_cinemas: bool,
    /// Tests: the whole-story harness's sound model ([`sfx`]): `PLAYVOICE`
    /// only logged, a sound started by `Play` playing for ever.
    #[doc(hidden)]
    pub story_sound_model: bool,
    /// Tests: the parts the whole-story harness stubs (the dialogs' set-up
    /// and start, the place sounds' restarts, the warp draw's sprite pass
    /// with the place animations' sounds) draw from a generator of their
    /// own or none, leaving `rand` alone as the stubs do.
    #[doc(hidden)]
    pub stub_rand: bool,
}

impl Game {
    /// The game of the install `files`: its settings and the start-up's
    /// script part (chapter 0's boot state, the funeral chamber). Nothing
    /// is shown before [`Game::start_intro`] or [`Game::new_game`]. Every
    /// bug fix on but `fix_32bits` ([`crate::Fixes::original_depth`]).
    pub fn new(files: A3Files) -> Result<Game, GameError> {
        Game::with_fixes(files, crate::Fixes::original_depth())
    }

    /// [`Game::new`] with the bug fixes `fixes` (`--original`:
    /// [`crate::Fixes::original`]).
    pub fn with_fixes(files: A3Files, fixes: crate::Fixes) -> Result<Game, GameError> {
        let startup = Startup::read_with(&files, fixes);
        let (width, height) = startup.screen();
        let defnames = files
            .read("scenar/defnames.con")
            .ok_or_else(|| GameError::Missing("scenar\\defnames.con".into()))?;
        let names = DefNames::parse(&defnames).map_err(|e| GameError::Script(e.to_string()))?;
        let mut script = Script::new_a3(&defnames).map_err(GameError::Script)?;
        let cinematiques = if files.is_evolution_2004() {
            atlantis3_data::evolution2004_film::Cinematiques::parse(&defnames)
        } else {
            Default::default()
        };
        let sons = if files.is_evolution_2004() {
            atlantis3_data::evolution2004_sfx::sons(&defnames)
        } else {
            Default::default()
        };
        script.evolution_2004 = files.is_evolution_2004();
        let release = files
            .build()
            .map_or(atlantis3_data::Release::Gog2003, |b| b.release);
        script.a3_disc_test = release.disc_test();
        // The save thumbnails' row scan: GOG.com's 2022 program's, but the
        // 2015 / 2018 `Game.exe`'s and the CD's (`Build::thumb_rows`).
        let thumb_rows = files
            .build()
            .map_or(atlantis3_data::spr_encode::RowScan::W10, |b| b.thumb_rows);
        let fpu = Fpu::Double;
        let mut renderer = Renderer::new(Variant::PII, fpu, width, height);
        let face = face_size(&files);
        renderer.a3 = Some(A3Raster {
            smooth: startup.config.smooth,
            face,
        });
        let startup_smooth = startup.config.smooth;
        let dialog_size = startup.warp_view();
        // The display in the format of `PixelFormat` (@ 0x004074d0).
        let depth = if startup.config.pixel_format.bits() > 16 {
            Depth::Xrgb8888
        } else {
            Depth::Rgb565
        };
        let interface = files
            .read("spr/Interface.spr")
            .and_then(|d| Bank::parse(&d, depth).ok());
        if interface.is_none() {
            log::warn!("spr\\Interface.spr missing or unreadable: no cursor");
        }
        let look = Look {
            invert_y: startup.config.invert_mouse_y,
            ..Look::default()
        };
        let mut game = Game {
            files,
            startup,
            fixes,
            width,
            height,
            screen: Surface::new(depth, width * height),
            audio: Audio::new(),
            names,
            script: Some(Box::new(script)),
            world: 1,
            mode: Mode::Idle,
            now: 0.0,
            tick_last: 0.0,
            look_acc: 0.0,
            look_last: None,
            angle_x_now: None,
            place: Place::default(),
            camera: Camera::new(fpu, width as u32, height as u32),
            ship: Default::default(),
            ship_last: None,
            look,
            renderer,
            zoom: Zoom::default(),
            moving: Moving::default(),
            escape_angles: (0.0, 0.0),
            saved_quaternion: [0.0, 0.0, 0.0, 1.0],
            centre: None,
            slots: Slots::default(),
            spw_cache: HashMap::new(),
            work: Default::default(),
            rand: Rand::new(0),
            ticks: 0,
            anim_tick: false,
            video: None,
            film: None,
            film_sound: None,
            film_cine: None,
            film_cine_in: false,
            film_cine_out: false,
            film_traj: false,
            film_cine_out_stale: false,
            film_skip_key: false,
            numframevideo_reset: false,
            view_no_turn_2004: false,
            spr_plein_ecran: None,
            dialog2004: None,
            dialog_on_2004: false,
            dialogs2004: None,
            player_2004: atlantis3_data::evolution2004_dialog::DEFAULT_PLAYER.to_string(),
            // The data's 100.0 (0x006ac080).
            film_percent: 100.0,
            cinematiques,
            sons,
            sfx2004: Default::default(),
            intro_next: Vec::new(),
            logos_2004: None,
            puzzles_2004: [0; 8],
            puzzles2004: Default::default(),
            carte2004: Default::default(),
            frame_t: 0.0,
            click: false,
            double_click: false,
            last_press: None,
            interface,
            cursor_range: (0, 0),
            cursor_frame: 0,
            cursor_time: 0.0,
            cursor_hit: None,
            resume_next: false,
            music: None,
            music2004: Music2004::default(),
            music2004_streams: OggSlots::default(),
            music2004_opened: Vec::new(),
            sounds: HashMap::new(),
            coord: Coord::default(),
            listener: [0.0; 3],
            place_sounds: BTreeMap::new(),
            place_voices: vec![None; CHANNEL_VOICE - CHANNEL_PLACE],
            sway: crate::sway::Sway::default(),
            pointer: (0, 0),
            prev_mode: Mode::Warp,
            inventory: Default::default(),
            objects: None,
            objects_hand: None,
            object_names: None,
            hook_calls: 0,
            label_text: None,
            subjects_bank: None,
            arrows: None,
            banks_world: 0,
            disc_2004: 0,
            inv2004: Default::default(),
            sprite_hit: None,
            current_cd: 0,
            release,
            texts: None,
            subtitle: None,
            dialogs: None,
            running: None,
            dialog_renderer: {
                let (w, h) = dialog_size;
                let mut r = Renderer::new(Variant::PII, Fpu::Double, w, h);
                r.a3 = Some(A3Raster {
                    smooth: startup_smooth,
                    face,
                });
                r
            },
            dialog_tick: false,
            menus: Default::default(),
            heads: HashMap::new(),
            dialog_events: None,
            voice_model: None,
            dialog_heads: true,
            camera_fov: warp_fov(Fpu::Double),
            credits: None,
            puzzles: hooks::Puzzles::new(),
            right_clicked: false,
            harness_turns: false,
            rand_queue: Default::default(),
            player: atlantis3_data::save::DEFAULT_PLAYER,
            saves: HashMap::new(),
            save_dir: None,
            saves_written: Vec::new(),
            unix_time: pages::system_unix_time,
            play_slot: None,
            play_mark: 0.0,
            utc_offset: || 0,
            quit: false,
            not_ported: Vec::new(),
            csounds: Default::default(),
            trace: None,
            trace_digest: None,
            flat_warp: false,
            trace_views: false,
            stub_cinemas: false,
            story_sound_model: false,
            stub_rand: false,
        };
        if game.files.is_evolution_2004() {
            // The 2004 sound's start (@ 0x0042edf3): FUN_00430dd0(Global)
            // then FUN_00430cb0(Music), from `Atlantis4.cfg`.
            let (g, m) = (
                game.startup.config.global_volume as f32,
                game.startup.config.music_volume as f32,
            );
            game.with_music_2004(|mu, b| {
                mu.set_global_volume(b, g);
                mu.set_music_volume(b, m);
            });
        }
        game.menus.encoder.rows = thumb_rows;
        // `AtlScarabee_MainInit` (@ 0x004d67b0). The 2004 program has no
        // scarab case: no `Scarabee` in atlantis4-cd-en-3022848.
        if !game.files.is_evolution_2004() {
            game.scarab_reload_banks();
        }
        if !game.with_script(|s, h| s.boot_a3(h)) {
            return Err(GameError::Script(game.script_error()));
        }
        Ok(game)
    }

    fn script_error(&self) -> String {
        self.script
            .as_ref()
            .and_then(|s| s.fatal.clone())
            .unwrap_or_default()
    }

    /// Runs `f` with the script and the game as its host.
    fn with_script<R: Default>(&mut self, f: impl FnOnce(&mut Script, &mut dyn Host) -> R) -> R {
        let Some(mut s) = self.script.take() else {
            return R::default();
        };
        if let Some(a) = self.angle_x_now.take() {
            s.angle_x = a;
        }
        let r = f(&mut s, self);
        if std::mem::take(&mut self.numframevideo_reset) {
            s.set_var("NUMFRAMEVIDEO", 0);
        }
        if let Some(e) = &s.fatal {
            log::error!("script: {e}");
        }
        self.quit |= s.quit;
        self.script = Some(s);
        r
    }

    /// The clock in local time, seconds since 1970 ([`Game::unix_time`]
    /// shifted by [`Game::utc_offset`]).
    pub(crate) fn local_time(&self) -> i64 {
        (self.unix_time)() + (self.utc_offset)()
    }

    /// The script, for tests.
    pub fn script(&self) -> Option<&Script> {
        self.script.as_deref()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The screen as last drawn, `width` x `height`, on a 16-bit display
    /// (RGB565; empty on a 32-bit one: [`Game::surface`]).
    pub fn screen(&self) -> &[u16] {
        self.screen.as_565().unwrap_or(&[])
    }

    /// The screen as last drawn, in the display's format.
    pub fn surface(&self) -> &Surface {
        &self.screen
    }

    /// The display's pixel format.
    /// The panorama file of view `name`: *Atlantis III*'s
    /// `warp\Warp<res>\<world>\<name>`; the 2004 program's
    /// `warp\<name>` on the current disc (@ 0x00442d96..0x00442db4: the
    /// view's name to the warp path builder FUN_00417670).
    pub(crate) fn cube_path(&self, name: &str) -> String {
        if self.files.is_evolution_2004() {
            return format!("warp/{name}");
        }
        let folder = WORLDS.get(self.world as usize).copied().unwrap_or("");
        let warp = crate::travel::warp_folder(self.startup.config.warp_res);
        format!("warp/{warp}/{folder}/{name}")
    }

    /// The faces of view `name`'s panorama in the display's format; the
    /// debug colours when the file is missing; `None` (logged) when it does
    /// not decode.
    pub(crate) fn read_cube(&self, name: &str) -> Option<Faces> {
        let path = self.cube_path(name);
        let depth = self.depth();
        let Some(data) = self.files.read(&path) else {
            let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            return Some(missing_cube(&self.files, dir, name, depth));
        };
        let faces = if self.files.is_evolution_2004() {
            faces_of_jp6(&data, depth)
        } else {
            faces_of(&data, depth).map_err(|e| format!("{e:?}"))
        };
        faces.map_err(|e| log::error!("{path}: {e}")).ok()
    }

    pub fn depth(&self) -> Depth {
        self.screen.depth()
    }

    /// Tests: the game started on a display of format `depth` (as
    /// `PixelFormat` gives it at start-up): the screen and the cursor's
    /// bank in it; views entered after this load their cube, place sprites
    /// and videos in it.
    #[doc(hidden)]
    pub fn start_at_depth(&mut self, depth: Depth) {
        self.screen = Surface::new(depth, self.width * self.height);
        self.interface = self
            .files
            .read("spr/Interface.spr")
            .and_then(|d| Bank::parse(&d, depth).ok());
        self.banks_world = 0;
        self.place.cube.clear();
    }

    /// Tests: the view's cube faces as loaded (the display's format).
    #[doc(hidden)]
    pub fn place_faces(&self) -> &Faces {
        &self.place.faces
    }

    /// Tests: every byte of the six faces set to `byte` (what new heap
    /// blocks may hold after the options' display switch).
    #[doc(hidden)]
    pub fn test_fill_faces(&mut self, byte: u8) {
        match &mut self.place.faces {
            Faces::Rgb565(f) => f
                .iter_mut()
                .for_each(|x| x.fill(u16::from_ne_bytes([byte; 2]))),
            Faces::Xrgb8888(f) => f
                .iter_mut()
                .for_each(|x| x.fill(u32::from_ne_bytes([byte; 4]))),
        }
    }

    /// Tests: the view's place animations, to change.
    #[doc(hidden)]
    pub fn test_slots_mut(&mut self) -> &mut Slots {
        &mut self.slots
    }

    /// Tests: the angles stored at the last Escape press (0x0077e648 /
    /// 0x0078111c).
    #[doc(hidden)]
    pub fn escape_angles(&self) -> (f32, f32) {
        self.escape_angles
    }

    /// Tests: the screen to write into (what a pass leaves on it), on a
    /// 16-bit display.
    #[doc(hidden)]
    pub fn test_screen_mut(&mut self) -> &mut [u16] {
        match &mut self.screen {
            Surface::Rgb565(s) => s,
            Surface::Xrgb8888(_) => &mut [],
        }
    }

    /// The game's files.
    pub fn files(&self) -> &A3Files {
        &self.files
    }

    /// The release of the install's program ([`atlantis3_data::Release`]).
    pub fn program_release(&self) -> atlantis3_data::Release {
        self.release
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The 2004 program's ship node and pitching (`TANGAGEWARP`).
    pub fn ship(&self) -> &crate::tangage::Ship {
        &self.ship
    }

    /// The place's file name and the current view.
    pub fn place(&self) -> (&str, Option<u32>) {
        (&self.place.name, self.place.view)
    }

    pub fn wam(&self) -> &Wam {
        &self.place.wam
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Tests: the 2004 full-screen sprite's name (`SPRPLEINECRAN`).
    #[doc(hidden)]
    pub fn spr_plein_ecran_2004(&self) -> Option<&str> {
        self.spr_plein_ecran.as_ref().map(|(n, _)| n.as_str())
    }

    /// The camera's angles in degrees (yaw, pitch).
    pub fn angles_deg(&self) -> (f32, f32) {
        let (y, p) = self.camera.angles();
        (y.to_degrees(), p.to_degrees())
    }

    /// The zone under the screen centre (its index in the view).
    pub fn centre_zone(&self) -> Option<usize> {
        self.centre
    }

    /// The video playing: its name and the frames shown.
    pub fn video(&self) -> Option<(&str, u32)> {
        self.video
            .as_ref()
            .map(|v| (v.cinema.name(), v.cinema.frames_shown()))
    }

    /// Whether the video playing is a travel video (Hnm_Framer).
    pub fn video_is_travel(&self) -> bool {
        self.video.as_ref().is_some_and(|v| v.travel)
    }

    /// Whether Space would stop what plays ([`Game::skip`]): a cinematic
    /// (not a travel video, which a click ends), or the 2004 program's
    /// film or logos.
    pub fn skippable(&self) -> bool {
        self.film_running_2004()
            || self.logos_running_2004()
            || self.video.as_ref().is_some_and(|v| !v.travel)
    }

    /// The screen the in-game menu captured for the save thumbnails.
    #[doc(hidden)]
    pub fn menu_capture(&self) -> Option<&[u16]> {
        self.menus.capture.as_ref().and_then(|c| c.0.as_565())
    }

    /// Whether a move waits to complete (the turn ended, the new view not
    /// entered yet).
    pub fn move_pending(&self) -> bool {
        self.moving.pending
    }

    /// The start page's player n (@ 0x00452000): `(chapter=600)` when
    /// `game<n>_1.sav` does not exist, else the newest of the run of saves
    /// from 1 loaded.
    pub fn new_game_or_load(&mut self, player: i32) -> bool {
        self.player = player;
        let mut newest = None;
        for k in 1.. {
            let name = atlantis3_data::save::game_save_name(player, k);
            if self.read_save(&name).is_none() {
                break;
            }
            newest = Some(name);
        }
        match newest {
            None => self.new_game(),
            Some(name) => {
                self.mode = Mode::Warp;
                let ok = self.load_named(&name);
                self.look_last = None;
                ok
            }
        }
    }

    /// The next value of a script-visible `rand()` (@ 0x006d348b): a
    /// queued one (tests), else the CRT's.
    fn script_rand(&mut self) -> i32 {
        let v = self
            .rand_queue
            .pop_front()
            .unwrap_or_else(|| self.rand.rand());
        self.tr(|| format!("rand {v}"));
        v
    }

    /// Tests: a line of the observation log ([`Game::trace`]).
    fn tr(&mut self, f: impl FnOnce() -> String) {
        if let Some(t) = self.trace.as_mut() {
            t.push(f());
        }
    }

    /// Tests: a line naming an entity (kind 1 a character, else an
    /// object).
    fn tr_entity(&mut self, kind: i32, id: i32, f: impl FnOnce(&str) -> String) {
        if self.trace.is_none() {
            return;
        }
        let section = if kind == 1 {
            atlantis2_data::defnames::PERSONNAGES
        } else {
            atlantis2_data::defnames::OBJETS
        };
        let name = usize::try_from(id)
            .ok()
            .and_then(|i| self.names.name(section, i))
            .map_or_else(
                || format!("{kind}#{id}"),
                |n| String::from_utf8_lossy(n).into_owned(),
            );
        self.tr(|| f(&name));
    }

    /// Tests: the flip (@ 0x0040fdf0) of a frame the C code drew itself,
    /// with the screen's digest.
    fn tr_flip(&mut self) {
        if self.trace.is_some() {
            let d = self.trace_digest.map_or_else(
                || "-".to_string(),
                |f| f(self.screen.as_565().unwrap_or(&[])),
            );
            self.tr(|| format!("flip {d}"));
        }
    }

    /// @ 0x0045f520: the slot of (id, kind) playing animation `number`
    /// (or the first) shown.
    fn slot_show(&mut self, id: i32, kind: i32, number: i32) {
        self.tr_entity(kind, id, |e| format!("show {e} kind {kind} arg {number}"));
        self.slots.show(id, kind, number, self.now);
    }

    /// @ 0x0045f610: every slot of (id, kind) hidden.
    fn slot_hide(&mut self, id: i32, kind: i32) {
        self.tr_entity(kind, id, |e| format!("hide {e} kind {kind} arg 0"));
        self.slots.hide(id, kind, self.now);
    }

    /// Tests: the `rand()` values drawn since the generator's state was
    /// `before` (the place animations' step, the slots' builder).
    fn tr_rand_since(&mut self, before: u32) {
        if self.trace.is_none() || self.rand.state == before {
            return;
        }
        let mut r = Rand::new(before);
        for _ in 0..100_000 {
            let v = r.rand();
            self.tr(|| format!("rand {v}"));
            if r.state == self.rand.state {
                break;
            }
        }
    }

    /// Tests replaying the original's script harness, whose move set-up
    /// always starts a turn (ended at the next frame) even when the camera
    /// already looks at the destination.
    #[doc(hidden)]
    pub fn set_harness_turns(&mut self, on: bool) {
        self.harness_turns = on;
    }

    /// Queues the values the next script-visible `rand()` calls return
    /// (tests replaying the original's run).
    pub fn queue_rand(&mut self, v: i32) {
        self.rand_queue.push_back(v);
    }

    /// The state of `rand`'s generator (tests: checking the draws made
    /// against a run of the original).
    #[doc(hidden)]
    pub fn rand_state(&self) -> u32 {
        self.rand.state
    }

    /// The game's clock set to `t` without the ticks in between (tests: a
    /// harness clock that jumps, as at a checkpoint's reload).
    #[doc(hidden)]
    pub fn set_clock(&mut self, t: f64) {
        self.now = t;
        self.tick_last = t;
    }

    /// Loads a save's text as the loader does (@ 0x0045b750), the save kept
    /// under `name` (tests: a story segment started from the original's
    /// save).
    pub fn load_save_text(&mut self, name: &str, text: Vec<u8>) -> bool {
        self.saves.insert(name.to_string(), text);
        self.video = None;
        self.mode = Mode::Warp;
        let ok = self.load_named(name);
        self.look_last = None;
        ok
    }

    /// Loads save `name` (the loader @ 0x0045b750).
    fn load_named(&mut self, name: &str) -> bool {
        let Some(d) = self.read_save(name) else {
            return false;
        };
        if self.files.is_evolution_2004() {
            return self.load_text_2004(&d);
        }
        let save = atlantis3_data::save::SaveGame::parse(&d);
        let data = load_data(&save);
        self.puzzles.after_load();
        let ok = self.with_script(|s, h| s.load_a3(h, &data));
        self.after_load_hook();
        ok
    }

    /// The player's next save `game<P>_<N>.sav` (the first N free,
    /// @ 0x0045e300); its name.
    pub fn save_game(&mut self) -> Option<String> {
        let name = (1..)
            .map(|k| atlantis3_data::save::game_save_name(self.player, k))
            .find(|n| self.read_save(n).is_none())?;
        let s = self.script.take()?;
        let data = self.save_text(&s);
        self.script = Some(s);
        self.store_save(&name, data);
        Some(name)
    }

    /// One pass of the dialog loop (tests): with or without the dialog's
    /// 15 Hz tick; whether the dialog still runs.
    #[doc(hidden)]
    pub fn dialog_pass(&mut self, tick: bool) -> bool {
        self.dialog_tick = tick;
        self.dialog_frame();
        self.running.is_some()
    }

    /// Starts dialog `n` as `DIAL` does (tests).
    #[doc(hidden)]
    pub fn start_dialog_now(&mut self, n: i32, voixoff: bool) {
        self.start_dialog(n, voixoff);
    }

    /// The world's dialogs loaded again with `rand` seeded (tests).
    #[doc(hidden)]
    pub fn reload_dialogs(&mut self, seed: u32) {
        self.rand = Rand::new(seed);
        let w = self.world;
        self.load_dialogs(w);
    }

    /// Whether a dialog plays.
    pub fn dialog_running(&self) -> bool {
        self.running.is_some()
    }

    /// The dialog playing: its number and line.
    pub fn dialog_line(&self) -> Option<(i32, i32)> {
        self.running.as_ref().map(|r| (r.dialog, r.line))
    }

    /// Ends the dialog playing (tests).
    #[doc(hidden)]
    pub fn finish_dialog(&mut self) {
        if self.running.is_some() {
            self.close_dialog();
        }
    }

    /// Whether a move turns the view.
    pub fn turning(&self) -> bool {
        self.moving.turn.is_some()
    }

    /// The intro (mode 1, @ 0x00459360): the videos of [`intro_videos`]
    /// for `Langue`, from `hnm\`, no caption (`Rien.txt` does not exist),
    /// one after the other; Space or Escape ends only the one playing. A
    /// missing file is skipped, as the original's failed `AtlHnm_start`
    /// ("cinématique introuvable", @ 0x004210d0) goes on with the next
    /// branch: GOG.com's German install has no `intro_ger.hnm`, so it
    /// plays `intro.hnm` alone, like the other languages.
    pub fn start_intro(&mut self) {
        // The start-up's player := 0 (0x0045f0c0(0) @ 0x004d68f9): the
        // data's 1 is for harness entry points only. With no player,
        // Escape on the start page opens the in-game menu with its load,
        // save and back buttons off (@ 0x0042af7f..0x0042afa7).
        self.player = 0;
        let mut videos = if self.release.cd_intro_table() {
            intro_videos_cd(&self.startup.config.langue)
        } else {
            intro_videos(&self.startup.config.langue)
        };
        videos.reverse();
        self.intro_next = videos;
        self.mode = Mode::Idle;
        self.next_intro_video();
    }

    /// The intro's next video that opens; none left: [`Mode::Idle`].
    fn next_intro_video(&mut self) {
        while let Some((name, fps)) = self.intro_next.pop() {
            if self.start_video(&format!("hnm/{name}"), fps, false, Mode::Idle, Vec::new()) {
                self.mode = Mode::Intro;
                return;
            }
            log::warn!("AtlHnm_start({name}): cinématique introuvable");
        }
        self.mode = Mode::Idle;
    }

    /// The start page's new game for an empty player slot (@ 0x00452b98;
    /// the 2004 program's: [`atlantis2_engine::script::Script::new_game_2004`]):
    /// the flags and the bag cleared, `(chapter=600)`, then the warp. The
    /// first warp frame's arrival scan plays chapter 1's three cinematics.
    pub fn new_game(&mut self) -> bool {
        self.video = None;
        self.film = None;
        self.film_cine = None;
        self.film_sound = None;
        self.audio.stop(CHANNEL_CINEMA);
        self.mode = Mode::Warp;
        let ok = if self.files.is_evolution_2004() {
            self.with_script(|s, h| s.new_game_2004(h))
        } else {
            self.with_script(|s, h| s.new_game_a3(h))
        };
        self.look_last = None;
        ok
    }

    /// Space or Escape (`WM_KEYDOWN` in the cinematic's wait loop
    /// @ 0x00421c5b): the cinematic stops, every other sound with it.
    /// Travel videos ignore keys.
    pub fn skip(&mut self) {
        // The 2004 program's keyboard callback: Escape (scan code 1) or
        // Space (0x39) in loop mode 5 sets 0x006e9e70 (@ 0x0042c504..
        // 0x0042c51b), which the film's loop reads.
        if self.film_running_2004() {
            self.film_skip_key = true;
            return;
        }
        if self.video.as_ref().is_some_and(|v| !v.travel) {
            // CryoMovie's loop of `AtlHnm_continue` on Space or Escape
            // (@ 0x00421e83..0x00421ebe): the film stopped (0x006b8e30),
            // then every sound object and place sound (0x00433580); the
            // film's normal end does not.
            self.sfx_stop_all();
            self.end_video();
        }
    }

    /// A mouse move of (dx, dy) mickeys (@ 0x004313a0): in the warp, not
    /// turning, the turn speeds gain dx / 2000 and lose dy / 2000; the
    /// centre zone is picked again.
    pub fn mouse_motion(&mut self, dx: i32, dy: i32) {
        if matches!(self.mode, Mode::Puzzle2004 | Mode::Carte2004) {
            self.puzzle_pointer_2004(dx, dy);
            return;
        }
        if matches!(
            self.mode,
            Mode::Inventory | Mode::Subjects | Mode::Menu | Mode::Screen
        ) {
            // The free pointer, clamped to the screen (@ 0x004313f6).
            self.pointer.0 = (self.pointer.0 + dx).clamp(0, self.width as i32 - 1);
            self.pointer.1 = (self.pointer.1 + dy).clamp(0, self.height as i32 - 1);
            return;
        }
        // The sway amplitude in loop mode 3, turning or not
        // (@ 0x004314a7..0x004314f1, [`crate::sway`]).
        if self.mode == Mode::Warp && !self.files.is_evolution_2004() {
            self.sway.mouse(self.camera.fpu, dx);
        }
        if self.mode != Mode::Warp || self.moving.turn.is_some() {
            return;
        }
        // The free pointer follows the mouse in the warp too: the callback
        // skips it only while a move turns or the demo runs (0x007812d4)
        // (@ 0x004313b7..0x00431444); the in-game menu starts with it
        // there (the warp's Escape does not centre it).
        if !self.menus.demo {
            self.pointer.0 = (self.pointer.0 + dx).clamp(0, self.width as i32 - 1);
            self.pointer.1 = (self.pointer.1 + dy).clamp(0, self.height as i32 - 1);
        }
        self.look.mouse(self.camera.fpu, dx, dy);
        self.centre = self.pick_centre();
    }

    /// The left button pressed (@ 0x00431580): the click flag, and the
    /// double-click flag within 0.2 s of the previous press. In a travel
    /// video a click ends it.
    pub fn click(&mut self) {
        // The mouse handler skips both buttons while a puzzle freezes the
        // input (@ 0x00431580, byte 0x00789d56).
        if self.puzzles.freeze {
            return;
        }
        if self.mode == Mode::Menu {
            self.menus.press();
        }
        self.click = true;
        let quick = self.last_press.is_some_and(|t| self.now - t < 0.2);
        if self.files.is_evolution_2004() {
            if quick {
                self.double_click = true;
            }
        } else {
            // The press writes the double-click byte 0x007592bb: 0, then 1
            // within 0.2 s of the previous press (@ 0x004315b1 /
            // 0x004315ec). It keeps its value until the next press, the
            // click that ends a travel video (@ 0x00422073) or `CINEMA`
            // (@ 0x00448322): the only writers.
            self.double_click = quick;
        }
        // The script reads the same flags (`Script::click`).
        if let Some(s) = self.script.as_mut() {
            s.click = true;
            s.double_click |= self.double_click;
        }
        self.last_press = Some(self.now);
    }

    /// Tests: a left press as the emulation harnesses make it (the click
    /// byte 0x007592b8 set, not the press callback): never a double click,
    /// however close to the previous press.
    #[doc(hidden)]
    pub fn harness_click(&mut self) {
        self.click();
        if !self.files.is_evolution_2004() {
            self.double_click = false;
        }
    }

    /// The free pointer (inventory, subject menu).
    pub fn pointer(&self) -> (i32, i32) {
        self.pointer
    }

    /// Puts the free pointer at (x, y) (tests; the window's absolute
    /// mouse).
    pub fn set_pointer(&mut self, x: i32, y: i32) {
        self.pointer = (
            x.clamp(0, self.width as i32 - 1),
            y.clamp(0, self.height as i32 - 1),
        );
    }

    /// The right button (@ 0x00431639..0x00431676): in the warp the
    /// inventory opens (unless it is open), even during a move's turn (no
    /// turn or pending-move test: the turn waits while the bag is open);
    /// in the inventory it closes, in the subject menu the menu closes.
    pub fn right_click(&mut self) {
        if self.puzzles.freeze {
            return;
        }
        if self.files.is_evolution_2004() {
            self.right_click_2004();
            return;
        }
        // The right button's byte (0x007592b9), read by the screens and the
        // hunt: set, then cleared again (@ 0x00431676) once the button
        // opened or closed the inventory or closed the subject menu (the
        // inventory's close clears it itself too, @ 0x00427b5d), so the
        // next warp frame never sees it; left set in the other modes, and
        // in the warp when the inventory's open flag is set (@ 0x0043166f).
        self.right_clicked = true;
        match self.mode {
            Mode::Warp => {
                if !self.inventory.open {
                    self.open_inventory();
                    self.right_clicked = false;
                }
            }
            Mode::Inventory => {
                self.close_inventory();
                self.right_clicked = false;
            }
            Mode::Subjects => {
                self.close_subjects();
                self.right_clicked = false;
            }
            _ => {}
        }
    }

    /// Tests: the inventory harness's reset between cases: alpha 0, the
    /// first slot 0 (the bag emptied by 0x0042a020 and the scroll stored).
    #[doc(hidden)]
    pub fn test_inventory_reset(&mut self) {
        self.inventory.alpha = 0.0;
        self.inventory.scroll = 0;
    }

    /// Tests: the place frame hook's runs (0x004c27d0) since
    /// [`Game::test_hook_calls_reset`].
    #[doc(hidden)]
    pub fn test_hook_calls(&self) -> u32 {
        self.hook_calls
    }

    #[doc(hidden)]
    pub fn test_hook_calls_reset(&mut self) {
        self.hook_calls = 0;
    }

    /// Tests: the inventory's first shown slot (@ 0x0075859c).
    #[doc(hidden)]
    pub fn test_inventory_scroll(&self) -> usize {
        self.inventory.scroll
    }

    /// Tests: the `Objects.txt` text of the hover label drawn by the last
    /// inventory frame.
    #[doc(hidden)]
    pub fn test_inventory_label(&self) -> Option<&[u8]> {
        self.label_text.as_deref()
    }

    /// Whether the inventory is open.
    pub fn inventory_open(&self) -> bool {
        self.inventory.open
    }

    /// The bag entries the inventory shows (the current world's).
    pub fn inventory_items(&self) -> Vec<atlantis2_engine::script::BagEntry> {
        self.script
            .as_ref()
            .map(|s| crate::inventory::shown(&s.bag, s.a3.world))
            .unwrap_or_default()
    }

    /// The object in the hand (`OBJETENMAIN`), 0 for none.
    pub fn object_in_hand(&self) -> i32 {
        self.script
            .as_ref()
            .map_or(0, |s| s.vars[s.keys.objetenmain])
    }

    /// The world's sprite banks, opened again when the world changed.
    fn world_banks(&mut self) {
        if self.files.is_evolution_2004() {
            self.disc_banks_reload_2004();
            return;
        }
        let world = self.world;
        if world == self.banks_world {
            return;
        }
        self.banks_world = world;
        let depth = self.depth();
        let open = |files: &A3Files, path: String| {
            let b = files.read(&path).and_then(|d| Bank::parse(&d, depth).ok());
            if b.is_none() {
                log::warn!("{path}: not found");
            }
            b
        };
        let name = crate::inventory::world_bank_name(world);
        self.objects = name.and_then(|n| open(&self.files, format!("spr/{n}Objets.SPR")));
        self.objects_hand =
            name.and_then(|n| open(&self.files, format!("spr/{n}ObjetsEnMain.SPR")));
        let lay = crate::subjects::Layout::for_width(self.width);
        self.subjects_bank = lay.bank_path(world).and_then(|p| open(&self.files, p));
        if self.arrows.is_none() {
            self.arrows = open(&self.files, "spr/fleche.SPR".into());
        }
    }

    /// The 2004 program's `CHANGECD=n` banks (FUN_00452310, a `switch` on
    /// 1..4; another `n` loads nothing): `spr\suj0<n>.spr` for the subject
    /// menu (FUN_0043dae0, [`crate::subjects::Layout::for_width_2004`]),
    /// `spr\invent0<n>.spr` for the inventory's objects (FUN_0042a460,
    /// name 0x006e7d58) and for the object in the hand (FUN_0042a570, name
    /// 0x006e7db0: the same file), `spr\suiveurs.spr` for the followers
    /// (FUN_0043d140, name 0x006ffc30; [`inventory2004`]). Each
    /// loader frees its previous bank when the name changed. The program
    /// has no `MONDE`: these are its only banks of objects and subjects.
    pub(crate) fn disc_banks_2004(&mut self, n: i32) {
        if !(1..=4).contains(&n) {
            return;
        }
        self.disc_2004 = n;
        self.disc_banks_reload_2004();
    }

    /// The 2004 banks of [`Game::disc_banks_2004`] parsed again when the
    /// disc or the depth changed.
    fn disc_banks_reload_2004(&mut self) {
        let n = self.disc_2004;
        if n == 0 || n == self.banks_world {
            return;
        }
        self.banks_world = n;
        let depth = self.depth();
        let open = |files: &A3Files, path: &str| {
            let b = files.read(path).and_then(|d| Bank::parse(&d, depth).ok());
            if b.is_none() {
                log::warn!("{path}: not found");
            }
            b
        };
        let invent = format!("spr/invent0{n}.spr");
        self.objects = open(&self.files, &invent);
        self.objects_hand = self.objects.clone();
        self.subjects_bank = crate::subjects::Layout::bank_path_2004(self.width, n)
            .and_then(|p| open(&self.files, &p));
        if self.arrows.is_none() {
            self.arrows = open(&self.files, "spr/fleche.SPR");
        }
        self.inv2004.followers_bank = open(&self.files, "spr/suiveurs.spr");
    }

    /// Tests: the sprite counts of the objects', the hand's and the
    /// subjects' banks (`None`: not loaded), after the banks were opened.
    #[doc(hidden)]
    pub fn object_banks(&mut self) -> [Option<usize>; 3] {
        self.world_banks();
        [&self.objects, &self.objects_hand, &self.subjects_bank].map(|b| b.as_ref().map(Bank::len))
    }

    /// The subject menu's geometry: *Atlantis III*'s by width, or the 2004
    /// program's.
    fn subject_layout(&self) -> crate::subjects::Layout {
        if self.files.is_evolution_2004() {
            crate::subjects::Layout::for_width_2004(self.width).0
        } else {
            crate::subjects::Layout {
                cd_columns: self.release.cd_subject_columns(),
                ..crate::subjects::Layout::for_width(self.width)
            }
        }
    }

    /// Opens the inventory (@ 0x00427a60): mode 7, the turn speeds
    /// zeroed, the hand emptied, alpha 0, the fade timer restarted.
    fn open_inventory(&mut self) {
        self.world_banks();
        self.prev_mode = self.mode;
        self.mode = Mode::Inventory;
        // The free pointer at the centre (@ 0x00431780); the turn speeds
        // are not cleared here.
        self.pointer = ((self.width / 2) as i32, (self.height / 2) as i32);
        if let Some(s) = self.script.as_mut() {
            s.empty_hand();
        }
        self.inventory.open = true;
        self.inventory.alpha = 0.0;
        self.inventory.fade_time = self.now;
        self.click = false;
        // `CtrlScenarIN` once (@ 0x00427a60).
        self.with_script(|s, h| {
            s.ctrl_scenar_in(h);
        });
    }

    /// Closes the inventory (@ 0x00427b20): the mode back; the items fade
    /// out over the warp.
    /// The inventory closed as a pick closes it (@ 0x00427b20), without
    /// the right button (tests: a harness picking an object that is not
    /// in the bag, which `SetObjetEnMain` then refuses).
    #[doc(hidden)]
    pub fn close_inventory_now(&mut self) {
        if self.inventory.open {
            self.close_inventory();
        }
    }

    fn close_inventory(&mut self) {
        self.inventory.open = false;
        // The 2004 program's close (FUN_00428750) ends an object shown big.
        self.inv2004.examine = None;
        self.mode = self.prev_mode;
        // The turn speeds zeroed (@ 0x00431760), the pointer cursor and
        // the hand cleared, the click flags cleared; alpha kept.
        self.look.stop();
        if let Some(s) = self.script.as_mut() {
            s.empty_hand();
            s.click = false;
        }
        self.click = false;
        self.clear_double_click_2004();
        self.look_last = None;
    }

    /// Opens the subject menu for `character` (@ 0x00440530 →
    /// @ 0x00427b80): `CLICPERSO`, mode 8, the pointer at the centre.
    fn open_subjects(&mut self, character: i32) {
        self.world_banks();
        if let Some(s) = self.script.as_mut() {
            let k = s.keys.clicperso;
            s.vars[k] = character;
        }
        self.prev_mode = self.mode;
        self.mode = Mode::Subjects;
        self.pointer = ((self.width / 2) as i32, (self.height / 2) as i32);
    }

    /// Closes the subject menu (@ 0x00427be0): the mode back, the turn
    /// speeds zeroed, the hand emptied, the click flags cleared.
    fn close_subjects(&mut self) {
        self.mode = self.prev_mode;
        self.look.stop();
        if let Some(s) = self.script.as_mut() {
            s.empty_hand();
            s.click = false;
        }
        self.click = false;
        self.clear_double_click_2004();
        self.look_last = None;
    }

    /// Whether the subject menu is open.
    pub fn subjects_open(&self) -> bool {
        self.mode == Mode::Subjects
    }

    /// A sprite drawn centred on (x, y) at an alpha (`AtlSpr_AffCentre`
    /// @ 0x00436b80 → `AtlSpr_Aff` @ 0x004367b0).
    #[allow(clippy::too_many_arguments)]
    fn aff_centre(
        screen: &mut Surface,
        w: usize,
        h: usize,
        bank: &Bank,
        idx: usize,
        x: i32,
        y: i32,
        alpha: f32,
    ) {
        with_px!(screen, s => {
            crate::inventory::aff_centre(s.as_mut_slice(), w, h, "", bank, idx, x, y, alpha);
        });
    }

    /// `AtlSpr_Aff` (@ 0x004367b0).
    #[allow(clippy::too_many_arguments)]
    fn aff(
        screen: &mut Surface,
        w: usize,
        h: usize,
        bank: &Bank,
        idx: usize,
        x: i32,
        y: i32,
        alpha: f32,
    ) {
        with_px!(screen, s => {
            crate::inventory::aff(s.as_mut_slice(), w, h, "", bank, idx, x, y, alpha);
        });
    }

    /// The inventory's items, bar and arrows at its alpha (@ 0x004299b0,
    /// @ 0x00428fd0).
    /// The hover label of the object under the pointer (@ 0x00429b80 →
    /// @ 0x0042a530), every frame, no delay.
    fn draw_inventory_label(&mut self) {
        self.label_text = None;
        let items = self.inventory_items();
        let Some(e) = self
            .inventory
            .hovered(self.width, self.height, self.pointer, &items)
        else {
            return;
        };
        self.draw_object_label(e.id);
    }

    /// The hover label of object `id` (@ 0x0042a530; the 2004 program's
    /// FUN_0042bed0, the same but for the layout's horizontal alignment 4,
    /// which FUN_00420b00 turns into `DT_RIGHT | DT_RTLREADING` only for a
    /// Hebrew or Arabic font (`tmCharSet` 0xb1 / 0xb2), left otherwise —
    /// the CD's `font.txt` fonts are `ANSI_CHARSET`; white, as every
    /// `AtlFont_Print` (FUN_004211d0 `SetTextColor(0xffffff)`)).
    pub(crate) fn draw_object_label(&mut self, id: i32) {
        let Some(key) = usize::try_from(id)
            .ok()
            .and_then(|i| self.names.name(atlantis2_data::defnames::OBJETS, i))
            .map(|n| String::from_utf8_lossy(n).into_owned())
        else {
            return;
        };
        if self.object_names.is_none() {
            let lang = self.startup.text_language();
            self.object_names = self
                .files
                .read(atlantis3_data::objects::objects_path(&lang).trim_start_matches("Datas/"))
                .and_then(|d| atlantis3_data::objects::ObjectNames::parse(&d).ok());
        }
        let Some(text) = self
            .object_names
            .as_ref()
            .and_then(|n| n.name(&key))
            .map(<[u8]>::to_vec)
        else {
            return;
        };
        self.label_text = Some(text.clone());
        let (w, h) = (self.width, self.height);
        self.texts();
        let Some(font) = self
            .texts
            .as_ref()
            .and_then(|t| t.gdi(crate::text::FontId::Default, w))
        else {
            return;
        };
        let halign = if self.files.is_evolution_2004() {
            crate::text::HALIGN_2004
        } else {
            0
        };
        // Measured and printed through `AtlFont_Print`'s variant
        // (@ 0x0041e390): the Simplified Chinese CD's hook's tag, if any.
        let text = self
            .texts
            .as_ref()
            .map_or(text.clone(), |t| t.library_text(&text).into_owned());
        let (_, zone, _) =
            crate::inventory::label_aligned(font, &text, self.pointer, w as i32, h as i32, halign);
        if let Some(t) = self.texts.as_ref() {
            with_px!(&mut self.screen, s => t.print(
                s,
                w,
                h,
                crate::text::FontId::Default,
                &text,
                zone,
                0xffffff,
            ));
        }
    }

    fn draw_inventory_items(&mut self) {
        let items = self.inventory_items();
        let objects = self
            .script
            .as_ref()
            .and_then(|s| crate::inventory::world_bank_name(s.a3.world))
            .map_or("Objets.spr", |n| match n {
                "Hoggar" => "HoggarObjets.spr",
                "LDM" => "LDMObjets.spr",
                "Bagdad" => "BagdadObjets.spr",
                "Paleo" => "PaleoObjets.spr",
                _ => "InterObjets.spr",
            });
        let banks = crate::inventory::Banks {
            interface: self.interface.as_ref(),
            objects: self.objects.as_ref(),
            arrows: self.arrows.as_ref(),
        };
        let (w, h) = (self.width, self.height);
        let (scroll, alpha) = (self.inventory.scroll, self.inventory.alpha);
        with_px!(&mut self.screen, s => {
            crate::inventory::draw_items(s.as_mut_slice(), w, h, &banks, &items, scroll, alpha, objects);
        });
    }

    /// The pointer `Interface.spr` #40 at the free pointer (@ 0x004281e0;
    /// the 2004 program's FUN_00429460, the same code, draws the frame
    /// its `SetCurseur` calls set: #29, [`pointer_frame`]).
    fn draw_pointer(&mut self) {
        if let Some(bank) = &self.interface {
            let (w, h) = (self.width, self.height);
            Self::aff(
                &mut self.screen,
                w,
                h,
                bank,
                pointer_frame(self.files.is_evolution_2004()),
                self.pointer.0,
                self.pointer.1,
                1.0,
            );
        }
    }

    /// A frame of the inventory or the subject menu (@ 0x00427c40): the
    /// warp drawn, not stepped, without its cursor; the overlay; the
    /// pointer; then the pick.
    fn overlay_frame(&mut self) {
        if self.mode == Mode::Inventory && self.files.is_evolution_2004() {
            self.inventory_frame_2004();
            return;
        }
        self.draw_warp_only();
        if self.mode == Mode::Inventory {
            // @ 0x00427c40: the items, the arrows, the bar, the pointer,
            // the pick, `Interp_GereFrame`, then a picked object closes
            // the inventory and goes in the hand; the fade's step.
            self.draw_inventory_items();
            self.draw_pointer();
            // The pick (@ 0x00429b80): the edge scrolling first, then the
            // hover label with the new scroll, then the click.
            let items = self.inventory_items();
            self.inventory
                .scroll_step(self.width, items.len(), self.pointer.0, self.now);
            self.draw_inventory_label();
            // The flip (@ 0x00427cc6): the subtitle line or the voice
            // slots over the inventory.
            self.flip_texts();
            // The click is tested and cleared only with the pointer in the
            // bar's row (@ 0x00429cfd..0x00429cff `jle` past the hover and
            // the click; @ 0x00429db7 / 0x00429dc0): a click above the bar
            // stays pending until the pointer enters the row (and takes the
            // object there) or the close clears it.
            let in_row = self.pointer.1 > self.height as i32 - crate::inventory::BAR_H;
            let picked = if in_row && std::mem::take(&mut self.click) {
                self.inventory
                    .pick(self.width, self.height, self.pointer, &items)
            } else {
                None
            };
            let (yaw, pitch) = self.camera.angles();
            self.with_script(|s, h| s.gere_frame(h, yaw, pitch));
            if let Some(e) = picked {
                self.close_inventory();
                if let Some(s) = self.script.as_mut() {
                    s.hold(e.id);
                }
            }
            // The place hook on every open-bag frame (@ 0x00427ce6: the `jle`
            // @ 0x00427cd6 skips only the close and the hold): the puzzles'
            // timers go on behind the bag.
            self.frame_hook();
            self.inventory.fade_step(self.now);
        } else {
            self.draw_subjects();
            self.draw_pointer();
            // The flip (@ 0x00427ed1), before the pick.
            self.flip_texts();
            if std::mem::take(&mut self.click) {
                let lay = self.subject_layout();
                let r = self.script.as_ref().map_or(-2, |s| {
                    lay.pick(&s.subjects, s.vars[s.keys.clicperso], self.pointer)
                });
                if r > -1 {
                    self.close_subjects();
                    self.sprite_hit = None;
                    self.with_script(|s, h| {
                        let k = s.keys.clone();
                        s.vars[k.sujet] = r;
                        s.subject_scan(h);
                        s.vars[k.clicperso] = 0;
                        s.vars[k.sujet] = -2;
                    });
                }
            }
        }
    }

    /// The subjects of `CLICPERSO` (@ 0x0043b850).
    fn draw_subjects(&mut self) {
        let lay = self.subject_layout();
        let evolution = self.files.is_evolution_2004();
        let Some(s) = self.script.as_ref() else {
            return;
        };
        let cells = lay.cells(&s.subjects.list(s.vars[s.keys.clicperso]));
        let (w, h) = (self.width, self.height);
        for c in cells {
            // The 2004 draw (FUN_0043e790 @ 0x0043e8d0) skips a value ≤ 0.
            let shown = !evolution || c.value > 0;
            if let (true, Some(bank), Ok(v)) =
                (shown, &self.subjects_bank, usize::try_from(c.value))
            {
                Self::aff_centre(&mut self.screen, w, h, bank, v, c.x, c.y, c.alpha);
            }
            if let Some(bank) = &self.interface {
                Self::aff_centre(
                    &mut self.screen,
                    w,
                    h,
                    bank,
                    lay.ring,
                    c.ring.0,
                    c.ring.1,
                    1.0,
                );
            }
        }
    }

    /// One displayed frame at the game's time `now` (seconds).
    pub fn step(&mut self, now: f64) {
        // The previous frame's duration (the 2004 pitching's `t`).
        let frame_t = self.ship_last.map_or(0.0, |t| now - t);
        self.ship_last = Some(now);
        self.frame_t = frame_t as f32;
        self.now = now;
        if let (Some(a), Some(s)) = (self.angle_x_now, self.script.as_mut()) {
            s.angle_x = a;
            self.angle_x_now = None;
        }
        // The 15 Hz tick (@ 0x0043e550): the scripts' clocks.
        let mut ticked = false;
        if now - self.tick_last > STALL_DROPPED {
            // The scheduler runs a task at most once a pass, with the real
            // time since its last run (atlantis3-gog-fr-3473408
            // @ 0x004dd336..0x004dd3a5; atlantis4-cd-en-3022848 the same
            // @ 0x004a8dc6..0x004a8e35): a stall over 10 s reaches the
            // tick as one call, whose accumulator drops it (@ 0x0043e59b;
            // @ 0x004414fb), so it adds nothing to `TIME1` / `TIME2`.
            ticked = true;
            let last = self.tick_last;
            self.tick_last = now;
            if let Some(s) = self.script.as_mut() {
                s.tick(now, last);
            }
            self.ticks = self.ticks.wrapping_add(1);
            self.anim_tick = true;
            self.dialog_tick = true;
        }
        while now - self.tick_last >= 1.0 / 15.0 {
            ticked = true;
            let last = self.tick_last;
            self.tick_last += 1.0 / 15.0;
            let t = self.tick_last;
            let second = self.script.as_mut().is_some_and(|s| s.tick(t, last));
            if second && self.files.is_evolution_2004() {
                // The 2004 program's second (FUN_00451a20, @ 0x00441538):
                // `RND` := rand() % 100, drawn before `RANDOM`, `TIME1` and
                // `TIME2` are set (which draw nothing).
                let r = self.script_rand() % 100;
                self.set_var("RND", r);
            }
            self.ticks = self.ticks.wrapping_add(1);
            self.anim_tick = true;
            self.dialog_tick = true;
        }
        match self.mode {
            Mode::Intro | Mode::Video => self.video_step(),
            Mode::Warp => {
                self.warp_frame();
                if self.files.is_evolution_2004() {
                    // FUN_00445760 at the warp routine's end (@ 0x00444168).
                    self.ship.step(&mut self.camera, frame_t as f32);
                }
            }
            Mode::Inventory | Mode::Subjects => self.overlay_frame(),
            Mode::Dialog if self.dialog2004.is_some() => self.dialog_frame_2004(),
            Mode::Dialog => self.dialog_frame(),
            Mode::Menu => self.menu_frame(),
            Mode::Screen => self.screen_frame(),
            Mode::Puzzle2004 => self.puzzle_frame_2004(),
            Mode::Carte2004 => self.carte_frame_2004(),
            Mode::Idle => {}
        }
        if self.logos_2004.is_some() && !self.film_running_2004() {
            self.next_logo_2004();
        }
        // The main loop's per-frame place part, after the mode's frame
        // (@ 0x004d5df9 → 0x004c1950).
        self.main_loop_hook();
        if self.files.is_evolution_2004() {
            self.music_2004_frame(ticked);
            self.film_sound_frame();
            self.voice_frame_2004();
        }
    }

    /// Runs `f` with the 2004 music and its [`GameBackend`].
    fn with_music_2004<R>(
        &mut self,
        f: impl FnOnce(&mut Music2004, &mut GameBackend<'_>) -> R,
    ) -> R {
        let mut b = GameBackend {
            files: &self.files,
            audio: &self.audio,
            rand: &mut self.rand,
            streams: &mut self.music2004_streams,
            opened: Some(&mut self.music2004_opened),
        };
        f(&mut self.music2004, &mut b)
    }

    /// The 2004 music's part of the frame: the streams decoded ahead and
    /// their `END_OF_SONG` passed to the sync callback (@ 0x004310e0, FMOD's
    /// thread in the original); then, when a 15 Hz tick passed (the timer's
    /// flag 0x0070c10d, one update however many ticks), the update the
    /// frame routine calls after the mode's part (@ 0x004a15bc →
    /// FUN_00430380).
    fn music_2004_frame(&mut self, ticked: bool) {
        let fired = self.music2004_streams.pump(&self.audio);
        self.with_music_2004(|m, b| {
            for ch in fired {
                m.sync(b, ch, crate::music2004::Sync::EndOfSong);
            }
            if ticked {
                m.tick(b);
            }
        });
        // The same update's end: the sample sweep (@ 0x00430853).
        if ticked && self.music2004.enabled {
            self.sweep_sfx_2004();
        }
    }

    // ---- videos -------------------------------------------------------

    /// `AtlHnm_start`: opens `path` (under `Datas\`) and switches to the
    /// video mode; false when the file is missing or unreadable.
    fn start_video(
        &mut self,
        path: &str,
        fps: u32,
        travel: bool,
        back: Mode,
        spf: Vec<Bank>,
    ) -> bool {
        let opened = atlantis2_engine::film_file::open(
            self.files.shared_source(),
            self.files.datas_path(path),
        );
        let Some(data) = opened else {
            log::warn!("{path}: not found");
            return false;
        };
        let name = path.rsplit('/').next().unwrap_or(path).to_string();
        let cinema = match Cinema::open_depth(&name, data, fps, self.depth()) {
            Ok(c) => c,
            Err(e) => {
                log::warn!("{e}");
                return false;
            }
        };
        if let Some(f) = cinema.audio_format() {
            self.audio.start_stream(
                CHANNEL_CINEMA,
                f.sample_rate,
                f.channels,
                self.cinema_gain(),
            );
        }
        self.video = Some(Playing {
            cinema,
            start: self.now,
            travel,
            back,
            shown: 0,
            caption: None,
            cues: Vec::new(),
            spf,
            fps: fps.max(1),
            last: self.now,
            fresh: true,
        });
        self.mode = Mode::Video;
        // A cinematic's first frame at once; a travel video's at the
        // next frame task's `AtlHnm_continue`.
        if !travel {
            self.video_step();
        }
        true
    }

    /// CryoMovie's volume (@ 0x006b9100 with `GlobalVolume`, 0..99, called
    /// @ 0x0042125c): below 100, without the Cryo Sound Library,
    /// `waveOutSetVolume(v × 0x028f028f)` @ 0x006b9135..0x006b9143, so each
    /// side gets v × 655 of 65535. The 2004 program's films keep v / 99.
    fn cinema_gain(&self) -> f32 {
        let v = self.startup.config.global_volume;
        if self.files.is_evolution_2004() {
            return v as f32 / 99.0;
        }
        (v * 655) as f32 / 65535.0
    }

    /// Tests: [`Game::cinema_gain`].
    #[doc(hidden)]
    pub fn test_cinema_gain(&self) -> f32 {
        self.cinema_gain()
    }

    fn video_step(&mut self) {
        if self.film_running_2004() {
            self.film_pass_2004();
            return;
        }
        let Some(v) = self.video.as_mut() else {
            self.mode = Mode::Idle;
            return;
        };
        let mut advanced = false;
        if v.travel {
            // Hnm_Framer (@ 0x00421f01..): nothing before 1 / fps s since
            // the last frame (the click test not reached), then one frame.
            v.fresh = false;
            if self.now - v.last < 1.0 / f64::from(v.fps) {
                return;
            }
            v.last = self.now;
            if !v.cinema.advance() {
                self.end_video();
                return;
            }
            advanced = true;
        } else {
            let elapsed_ms = ((self.now - v.start) * 1000.0).max(0.0) as u64;
            while v.cinema.frames_shown() == 0 || v.cinema.next_due_ms() <= elapsed_ms {
                if !v.cinema.advance() {
                    break;
                }
                advanced = true;
                let pcm = v.cinema.take_audio();
                if !pcm.is_empty() {
                    self.audio.push(CHANNEL_CINEMA, &pcm);
                }
            }
        }
        if advanced {
            v.shown = v.cinema.frames_shown();
            // The caption's fade and the cue lines (@ 0x00421c7f..).
            let frame = v.shown as i32;
            let fpu = self.camera.fpu;
            if let Some(c) = v.caption.as_mut() {
                for op in c.frame(frame, fpu) {
                    self.subtitle = match op {
                        crate::caption::CaptionOp::Set(rgb) => Some(Subtitle {
                            text: c.caption.text.clone(),
                            rgb,
                            caption: true,
                        }),
                        crate::caption::CaptionOp::Clear => None,
                    };
                }
            }
            for (cue, shown, done) in v.cues.iter_mut() {
                if *done {
                    continue;
                }
                if !*shown && frame >= cue.from_frame {
                    *shown = true;
                    let text = self
                        .texts
                        .get_or_insert_with(|| {
                            crate::text::Texts::load(&self.files, &self.startup.text_language())
                        })
                        .dial(cue.dialog, cue.line)
                        .map(<[u8]>::to_vec)
                        .unwrap_or_default();
                    self.subtitle = Some(Subtitle {
                        text,
                        rgb: cue.rgb(),
                        caption: false,
                    });
                }
                if *shown && frame >= cue.to_frame {
                    *done = true;
                    self.subtitle = None;
                }
            }
            let (w, h) = v.cinema.size();
            let (sw, sh) = (self.width, self.height);
            match (v.cinema.frame_px(), &mut self.screen) {
                (crate::cinema::Frame::Rgb565(f), Surface::Rgb565(out)) => {
                    video_frame(f, w, h, &v.spf, v.shown, out, sw, sh)
                }
                (crate::cinema::Frame::Xrgb8888(f), Surface::Xrgb8888(out)) => {
                    video_frame(f, w, h, &v.spf, v.shown, out, sw, sh)
                }
                _ => {}
            }
        }
        let travel = v.travel;
        // Hnm_Framer's end test (@ 0x00443a00, after the frame and the
        // click test): the frames read equal the file's count, so the call
        // that shows the last frame ends the video.
        let ended = v.cinema.ended()
            || (travel && advanced && v.cinema.frames_shown() >= v.cinema.frame_count());
        // The flip of a new frame (@ 0x00422002): the subtitle line, else
        // the voice slots (@ 0x0040de60).
        if advanced {
            self.flip_texts();
        }
        // A travel video's frame drawn: a click or a double click ends it
        // (@ 0x00422019: both flags cleared), then the stream's end.
        if travel && (self.click || self.double_click) {
            self.click = false;
            self.double_click = false;
            self.end_video();
            return;
        }
        if ended {
            self.end_video();
        }
    }

    /// Escape during a travel video (@ 0x0042ac50, loop mode 4). Before
    /// the video's first `AtlHnm_continue` call: `AtlHnm_end` only (back to
    /// the warp, nothing else). Otherwise: the subtitle off, 0x0044c620(1)
    /// ([`Script::interrupt_lock`]), `AtlHnm_end` (the warp mode back, then
    /// `Interp_CloseInterrupt(1)`, which runs the last interrupted
    /// section's tail again: the original's bug, kept), the screen captured
    /// for the save thumbnails (the last travel frame shown), loop mode 6
    /// with the warp to go back to, the in-game menu (page 1) — or, during
    /// the start page's demo, page 0 without the capture. The place sounds
    /// go on (unlike the warp's Escape).
    pub(crate) fn escape_travel(&mut self) {
        let Some(v) = self.video.as_ref() else {
            return;
        };
        if v.fresh {
            self.end_video();
            return;
        }
        self.subtitle = None;
        if let Some(s) = self.script.as_mut() {
            s.interrupt_lock();
        }
        self.end_video();
        if self.menus.demo {
            self.enter_menu(crate::menu::PAGE_START);
            return;
        }
        let capture = (self.screen.clone(), self.width, self.height);
        if self.enter_menu(crate::menu::PAGE_MAIN) {
            self.menus.capture = Some(capture);
        }
    }

    /// The end of a video (@ 0x00422090): the mode back, then
    /// `Interp_CloseInterrupt(1)`: a section waiting for it goes on.
    fn end_video(&mut self) {
        let Some(v) = self.video.take() else {
            return;
        };
        self.subtitle = None;
        self.audio.stop(CHANNEL_CINEMA);
        self.mode = v.back;
        if !v.travel {
            // The music starts again from its beginning (@ 0x00433d00).
            if let Some(m) = self.music.clone() {
                self.play_music(&m);
            }
        }
        if v.back == Mode::Idle {
            if !self.intro_next.is_empty() {
                self.next_intro_video();
            }
            return;
        }
        self.click = false;
        self.with_script(|s, h| s.close_interrupt(h));
        self.look_last = None;
    }

    // ---- the warp ------------------------------------------------------

    /// The 2004 program's double-click flag cleared at the warp frame's
    /// end and when a menu closes, as before. *Atlantis III* keeps its byte
    /// 0x007592bb until the next press (see [`Game::click`]): a double
    /// click during a move's turn still skips the travel video at the
    /// completion (@ 0x00440242).
    fn clear_double_click_2004(&mut self) {
        if self.files.is_evolution_2004() {
            self.double_click = false;
        }
    }

    /// `AtlWarp_continue` (@ 0x0043ff20).
    fn warp_frame(&mut self) {
        if std::mem::take(&mut self.resume_next) {
            self.with_script(|s, h| {
                s.dialog_ended(h);
            });
        }
        // 1. The step: 25 Hz ticks of the look or the turn, the centre pick.
        self.warp_step();
        // 2. The frame drawn; with the click flag set, the sprite pass
        // records the place sprite under the centre (@ 0x00440bf0).
        let drawn = self.draw_warp();
        if self.click && self.sprite_hit.is_none() {
            self.sprite_hit = self.sprite_under_centre();
        }
        // 3. The script's waits; one that ends flips the drawn frame
        // (@ 0x0043ffaa, 0x0044001b, 0x00440067).
        if self.with_script(|s, h| s.check_waits(h)) {
            self.click = false;
            if drawn && !self.flip_suppressed() {
                self.flip_texts();
            }
            return;
        }
        // 4. Not turning (a turn that ended at step 1 leaves its move
        // pending for step 6): the click, `Interp_GereFrame`.
        if self.moving.turn.is_none() {
            if self.click {
                self.sprite_clicks();
            }
            if self.click && self.mode == Mode::Warp {
                self.zone_click();
            }
            let (yaw, pitch) = self.camera.angles();
            self.with_script(|s, h| s.gere_frame(h, yaw, pitch));
            // The 2004 program's FUN_00476320(3) after `Interp_GereFrame`
            // (FUN_004520c0, @ 0x00443db6), in the same branch of its warp
            // frame FUN_00443cc0 (not turning, 0x006e7c2c = 0; 0x00719d91
            // = 0, @ 0x00443d8e..0x00443dd0): the light dialog's pass, then
            // the Gameboy in the hand opens it.
            if self.dialog2004.is_some() {
                self.light_dialog_2004();
            }
            if self.files.is_evolution_2004() {
                self.carte_hand_2004();
            }
            // The places' frame hook (@ 0x004c27d0).
            self.frame_hook();
            // The click scan (@ 0x004405b0) whenever no menu is open: a
            // screen the frame hook started, a dialog or a film a scan
            // started do not prevent it.
            if !matches!(self.mode, Mode::Inventory | Mode::Subjects) {
                self.click_scan();
            }
            if matches!(self.mode, Mode::Warp | Mode::Subjects) {
                self.place_sounds_frame();
            }
        }
        // 5. The flip of the drawn frame (@ 0x004400e5), unless the frame
        // started a video or a dialog (loop mode 4 or 5): the subtitle line
        // or the voice slots over the warp (@ 0x0040de60).
        if drawn && !self.flip_suppressed() {
            self.flip_texts();
        }
        // A cinematic or a dialog the scans started does not stop the
        // frame: its arrival block still runs (@ 0x004400ed), only a view
        // to enter waits for the warp.
        if !matches!(self.mode, Mode::Warp | Mode::Subjects) {
            self.click = false;
            self.clear_double_click_2004();
            self.right_clicked = false;
            if self.moving.pending && self.moving.next.is_none() {
                self.complete_move();
            }
            // `CLICZONE` = 0 @ 0x0044037e..0x00440388 whatever the mode:
            // no mode test between the flip and the frame's end.
            if let Some(s) = self.script.as_mut() {
                let k = s.keys.cliczone;
                s.vars[k] = 0;
            }
            return;
        }
        // 6. The click flags cleared (and the sprite hit with them).
        self.click = false;
        self.right_clicked = false;
        self.sprite_hit = None;
        if let Some(s) = self.script.as_mut() {
            s.click = false;
        }
        // 7. A pending move completes.
        if self.moving.pending {
            self.complete_move();
        }
        self.clear_double_click_2004();
        // 8. `CLICZONE` = 0.
        if let Some(s) = self.script.as_mut() {
            let k = s.keys.cliczone;
            s.vars[k] = 0;
        }
    }

    /// The warp's camera matrix as drawn. With `fix_smooth_turn` on the
    /// 2004 data, while the player looks around (no turn, no camera lock),
    /// the camera of the next look step (a copy of the look and the camera
    /// run one step, [`Look::frame`]) is blended with the current one by
    /// the step's elapsed part (`look_acc`, in 0..1): the turn is drawn
    /// continuously instead of in 1/25 s steps. The game's own camera is
    /// not changed. Otherwise the camera's matrix, as the original.
    /// Tests: [`Game::render_matrix`] and the camera's own matrix.
    #[doc(hidden)]
    pub fn test_matrices(&self) -> ([f32; 9], [f32; 9]) {
        (self.render_matrix(), self.camera.matrix())
    }

    fn render_matrix(&self) -> [f32; 9] {
        let smooth = self.fixes.smooth_turn
            && self.files.is_evolution_2004()
            && self.mode == Mode::Warp
            && self.moving.turn.is_none()
            && !self.puzzles.cam_lock
            && !self.harness_turns;
        let frac = self.look_acc;
        if !smooth || !(frac > 0.0 && frac < 1.0) {
            return self.camera.matrix();
        }
        let mut next = self.camera.clone();
        let mut look = self.look.clone();
        if self.ship.engaged() {
            let mut ship = self.ship.clone();
            look.frame(&mut crate::tangage::ShipCamera {
                cam: &mut next,
                ship: &mut ship,
            });
        } else {
            look.frame(&mut next);
        }
        let (a, mut b) = (self.camera.q, next.q);
        if a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0 {
            b = b.map(|x| -x);
        }
        let mut q = [0.0f32; 4];
        for k in 0..4 {
            q[k] = a[k] + (b[k] - a[k]) * frac;
        }
        let n = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        if n > 0.0 {
            q = q.map(|x| x / n);
        }
        let mut drawn = self.camera.clone();
        drawn.q = q;
        drawn.matrix()
    }

    /// @ 0x004317a0: `dt` since the last step (at most 0.5 s) × 25 into the
    /// accumulator; per whole tick, a turn step or the look's inertia and
    /// limits, and the 76° field of view (the sway in the interdimension);
    /// then the centre pick.
    fn warp_step(&mut self) {
        let dt = match self.look_last {
            Some(t) => (self.now - t).min(0.5),
            None => 0.0,
        };
        self.look_last = Some(self.now);
        // The script harness's turn ends at the frame after its start,
        // the camera as it was.
        if self.harness_turns && self.moving.turn.take().is_some() {
            self.moving.pending = true;
            return;
        }
        let fpu = self.camera.fpu;
        self.look_acc = fpu.f32(fpu.add(f64::from(self.look_acc), fpu.mul(dt, 25.0)));
        if let Some(s) = self.script.as_ref() {
            self.look.limit_x = s.vars[s.keys.limiteanglewarpx];
            if self.files.is_evolution_2004() {
                self.look.limit_x_range = Some((
                    s.var("LIMITEANGLEWARPXMIN").unwrap_or(0),
                    s.var("LIMITEANGLEWARPXMAX").unwrap_or(0),
                ));
            }
            self.look.limit_y = s.vars[s.keys.limiteanglewarpy];
        }
        let (w, h) = (self.width as u32, self.height as u32);
        // The 2004 program's turns inside the ship's node (FUN_00444920
        // and the camera node's own frame), while it is the camera's.
        let ship = self.files.is_evolution_2004() && self.ship.engaged();
        // The interdimension's byte 0x007592ac.
        let sway = self.puzzles.interdim.here && !self.files.is_evolution_2004();
        while self.look_acc >= 1.0 {
            self.look_acc -= 1.0;
            if let Some(turn) = self.moving.turn.as_mut() {
                // Not in the sway mode (@ 0x00431845).
                if !sway {
                    self.camera_fov = warp_fov(self.camera.fpu);
                    self.camera.set_fov(self.camera_fov, w, h);
                }
                let step = if ship {
                    let mut c = crate::tangage::ShipCamera {
                        cam: &mut self.camera,
                        ship: &mut self.ship,
                    };
                    turn.step(&mut c, &mut self.zoom, (w, h))
                } else {
                    turn.step(&mut self.camera, &mut self.zoom, (w, h))
                };
                if !step.going {
                    // @ 0x00431aee: the move pending, a target view or not
                    // (a re-alignment, a zone aim without one).
                    self.moving.turn = None;
                    self.moving.pending = true;
                    return;
                }
            } else if self.puzzles.cam_lock {
                // The rotations (@ 0x00440760 / @ 0x004407c0) do nothing
                // under the camera lock; the speeds still decay and the
                // limits are tested on the camera as it is.
                self.look.frame_locked(&self.camera);
                self.warp_tick_fov(sway, false);
            } else if ship {
                self.look.frame(&mut crate::tangage::ShipCamera {
                    cam: &mut self.camera,
                    ship: &mut self.ship,
                });
                self.camera_fov = warp_fov(self.camera.fpu);
                self.camera.set_fov(self.camera_fov, w, h);
            } else {
                self.look.frame(&mut self.camera);
                self.warp_tick_fov(sway, true);
            }
        }
        self.centre = self.pick_centre();
    }

    /// The end of a tick that does not turn: the 76° field of view, or in
    /// the interdimension the sway branch (@ 0x004319b7..0x00431a8e,
    /// [`crate::sway`]): its field of view and, unless the camera is
    /// locked (`turn` false), its wobble.
    fn warp_tick_fov(&mut self, sway: bool, turn: bool) {
        let (w, h) = (self.width as u32, self.height as u32);
        if sway {
            let deg = self.sway.tick(&mut self.camera, turn);
            self.camera_fov = dialog_fov(self.camera.fpu, deg);
        } else {
            self.camera_fov = warp_fov(self.camera.fpu);
        }
        self.camera.set_fov(self.camera_fov, w, h);
    }

    /// Tests: the sway's amplitude and phase.
    #[doc(hidden)]
    pub fn test_sway(&self) -> crate::sway::Sway {
        self.sway
    }

    /// The zone under the screen centre (@ 0x00463310 = *Atlantis II*'s
    /// pick).
    fn pick_centre(&self) -> Option<usize> {
        let view = self.place.wam.view(self.place.view?)?;
        let d = self
            .camera
            .ray(self.camera.cx, self.camera.cy)
            .map(f64::from);
        self.pick_zone(&view.zones, d)
    }

    /// The warp drawn into the screen (@ 0x00440690), then the cursor
    /// (@ 0x00440a30), the inventory's fade-out and the warp cursor
    /// (@ 0x00427c40).
    fn draw_warp(&mut self) -> bool {
        if !self.draw_warp_only() {
            return false;
        }
        // The inventory fading out after it closed (@ 0x00427c40): the
        // fade's step, then the items at the new alpha.
        if !self.inventory.open && self.inventory.alpha > 0.0 {
            self.inventory.fade_step(self.now);
            if self.files.is_evolution_2004() {
                self.draw_inventory_items_2004();
            } else {
                self.draw_inventory_items();
            }
        }
        // Then, neither the inventory nor the subject menu open
        // (@ 0x00427f38), the warp cursor a puzzle set (@ 0x00428870);
        // the 2004 program's followers first (FUN_00428940
        // @ 0x004290d0..: FUN_0043d000, FUN_00429ad0).
        if self.mode == Mode::Warp {
            if self.files.is_evolution_2004() {
                self.draw_followers_2004();
            }
            self.draw_warp_cursor();
        }
        true
    }

    /// The warp frame's test before its flip (@ 0x004400c4..0x004400d8):
    /// no flip once the frame started a video or a dialog (loop mode 4 or
    /// 5). The CD's program tests the dialog only (atlantis3-cd-fr-3379200
    /// @ 0x0043f840: `mode == 5`): a frame that started a video is
    /// flipped ([`atlantis3_data::Release::flips_after_video`]; the North
    /// American CD's program tests both, as GOG.com's).
    fn flip_suppressed(&self) -> bool {
        if self.release.flips_after_video() {
            self.mode == Mode::Dialog
        } else {
            matches!(self.mode, Mode::Intro | Mode::Video | Mode::Dialog)
        }
    }

    /// The warp frame without the overlays (@ 0x00440690) and the cursor
    /// (@ 0x00440a30); false when there is no cube.
    fn draw_warp_only(&mut self) -> bool {
        if self.flat_warp {
            // Tests: the harnesses' stub of @ 0x00440690.
            self.screen.clear();
            self.tr(|| "warp=flat".into());
            if std::mem::take(&mut self.anim_tick) || self.slots.evolution {
                self.slots.step(self.now, &mut self.rand);
            }
            return true;
        }
        if self.place.faces.any_empty() {
            return false;
        }
        let m = self.render_matrix();
        let proj = self.camera.projection();
        if self.slots.evolution {
            // FUN_00444e70 → FUN_00439fc0: the sounds before the sprites.
            self.anim_sounds_2004();
        } else {
            // The sprite pass @ 0x00440bf0 → 0x00439130 per shown slot.
            self.anim_sounds_a3();
        }
        let sprites = self.slots.slots.iter().any(|s| s.shown);
        self.render_cube(&m, proj, sprites);
        // The 2004 full-screen sprite (FUN_00444670 @ 0x00444772..
        // 0x004447f0): with a bank name, its sprite 0 at its own position
        // (x 0x80000000), alpha 1, over the view (a surface of the
        // destination's size and format, @ 0x004446a7..0x004446bf).
        if let Some((_, bank)) = &self.spr_plein_ecran {
            let (w, h) = (self.width, self.height);
            with_px!(&mut self.screen, s => {
                let mut t = Target::screen(s.as_mut_slice(), w, h);
                bank.draw(&mut t, None, 0, 0);
            });
        }
        // The sprite pass's hit test, against the frames just drawn
        // (0x0076e928 cleared @ 0x00440c07, set @ 0x00439a47 / 0x00439a5b).
        self.cursor_hit = self
            .centre_texel(&self.camera)
            .and_then(|(f, u, v)| self.slots.hit(f, u, v))
            .map(|(k, kind)| (self.slots.slots[k].click, kind));
        // The animations' step, once per 15 Hz tick (@ 0x00439c90); the
        // 2004 program's at the end of every warp draw (FUN_00444870
        // @ 0x00444917, FUN_0043b0a0: no 15 Hz gate).
        if std::mem::take(&mut self.anim_tick) || self.slots.evolution {
            // In a dialog (game mode 5) the step skips the hand-over: the
            // voixoff body's warp pass (@ 0x0046760e) runs it.
            let dialog = !self.slots.evolution && self.mode == Mode::Dialog;
            self.slots.step_in(self.now, &mut self.rand, dialog);
        }
        // The renderer leaves the control word 0x0e7f.
        self.camera.fpu = self.renderer.fpu;
        if let Some(s) = self.script.as_mut() {
            s.set_fpu(self.renderer.fpu);
        }
        if self.mode == Mode::Warp {
            self.draw_cursor();
        }
        true
    }

    /// The dialog's warp pass (0x00440690 into the body surface): the
    /// cube with the view's shown place animations drawn into a copy of
    /// its faces (`sprites`), through the dialog's renderer at the
    /// dialog's size.
    fn dialog_cube(&mut self, out: &mut Surface, sprites: bool) {
        if self.place.faces.any_empty() {
            return;
        }
        let m = self.camera.matrix();
        let proj = self.camera.projection();
        self.dialog_renderer.fpu = self.camera.fpu;
        let sprites = sprites && self.slots.slots.iter().any(|s| s.shown);
        let (renderer, slots, ticks) = (&mut self.dialog_renderer, &self.slots, self.ticks);
        match (&self.place.faces, &mut self.work, out) {
            (Faces::Rgb565(f), work, Surface::Rgb565(out)) => {
                if sprites {
                    if !matches!(work, Faces::Rgb565(_)) {
                        *work = Faces::Rgb565(Default::default());
                    }
                    let Faces::Rgb565(w) = work else {
                        unreachable!()
                    };
                    for (a, b) in w.iter_mut().zip(f) {
                        a.clone_from(b);
                    }
                    slots.draw(w, ticks);
                    renderer.render(w, &m, proj, out);
                } else {
                    renderer.render(f, &m, proj, out);
                }
            }
            (Faces::Xrgb8888(f), work, Surface::Xrgb8888(out)) => {
                if sprites {
                    if !matches!(work, Faces::Xrgb8888(_)) {
                        *work = Faces::Xrgb8888(Default::default());
                    }
                    let Faces::Xrgb8888(w) = work else {
                        unreachable!()
                    };
                    for (a, b) in w.iter_mut().zip(f) {
                        a.clone_from(b);
                    }
                    slots.draw(w, ticks);
                    renderer.render(w, &m, proj, out);
                } else {
                    renderer.render(f, &m, proj, out);
                }
            }
            _ => {}
        }
        self.camera.fpu = self.dialog_renderer.fpu;
    }

    /// The cube with the view's sprites drawn into a copy of its faces
    /// (`sprites`), or the bare faces, onto the screen. Faces of another
    /// format than the screen (a depth switch before the next view
    /// entry) are not drawn.
    fn render_cube(&mut self, m: &[f32; 9], proj: [f32; 4], sprites: bool) {
        let (renderer, slots, ticks) = (&mut self.renderer, &self.slots, self.ticks);
        match (&self.place.faces, &mut self.work, &mut self.screen) {
            (Faces::Rgb565(f), work, Surface::Rgb565(out)) => {
                if sprites {
                    if !matches!(work, Faces::Rgb565(_)) {
                        *work = Faces::Rgb565(Default::default());
                    }
                    let Faces::Rgb565(w) = work else {
                        unreachable!()
                    };
                    for (a, b) in w.iter_mut().zip(f) {
                        a.clone_from(b);
                    }
                    slots.draw(w, ticks);
                    renderer.render(w, m, proj, out);
                } else {
                    renderer.render(f, m, proj, out);
                }
            }
            (Faces::Xrgb8888(f), work, Surface::Xrgb8888(out)) => {
                if sprites {
                    if !matches!(work, Faces::Xrgb8888(_)) {
                        *work = Faces::Xrgb8888(Default::default());
                    }
                    let Faces::Xrgb8888(w) = work else {
                        unreachable!()
                    };
                    for (a, b) in w.iter_mut().zip(f) {
                        a.clone_from(b);
                    }
                    slots.draw(w, ticks);
                    renderer.render(w, m, proj, out);
                } else {
                    renderer.render(f, m, proj, out);
                }
            }
            _ => log::debug!("faces and screen of different formats: no cube drawn"),
        }
    }

    /// The cross (`Cursor`, @ 0x00440a6a..0x00440b6c): five pixels up and
    /// across through the centre, coloured by the zone or green over a
    /// place sprite.
    fn draw_cross(&mut self, zone_kind: Option<i32>, sprite: bool) {
        if !self.startup.config.cursor {
            return;
        }
        let argb = cross_colour(zone_kind, sprite);
        // Two lines of 0x004e9a00: the colour as the surface stores it
        // (RGB565 truncated; x8r8g8b8 the ARGB value, alpha included).
        let (cx, cy, w) = (self.width / 2, self.height / 2, self.width);
        with_px!(&mut self.screen, s => {
            let px = PagePixel::from_argb(argb);
            for k in 0..5 {
                s[(cy + k - 2) * w + cx] = px;
                s[cy * w + cx + k - 2] = px;
            }
        });
    }

    /// @ 0x00440a30 → @ 0x00428060: the cursor of the zone under the
    /// centre, centred on the screen's centre, animated at 15 frames a
    /// second of real time; none without a zone.
    fn draw_cursor(&mut self) {
        let zone_kind = self
            .centre
            .and_then(|i| self.place.wam.view(self.place.view?)?.zones.get(i))
            .map(|z| z.kind);
        let hit = self.cursor_hit;
        // The object in the hand first, centred on the screen (@ 0x00428500
        // called @ 0x00440a44, `<World>ObjetsEnMain.SPR`), then the cross
        // (@ 0x00440b1c / 0x00440b7b) and the zone's cursor over it; the
        // 2004 program's from its bag (FUN_00429780).
        if self.files.is_evolution_2004() {
            // The 2004 program's order as before: the cross, then its bag's
            // object.
            self.draw_cross(zone_kind, hit.is_some());
            self.draw_hand_2004();
        } else if let Some(sprite) = self
            .script
            .as_ref()
            .filter(|s| s.vars[s.keys.objetenmain] != 0 && s.cursor_objects)
            .map(|s| s.cursor_sprite)
        {
            self.world_banks();
            if let (Some(bank), Ok(i)) = (&self.objects_hand, usize::try_from(sprite)) {
                let (w, h) = (self.width, self.height);
                Self::aff_centre(
                    &mut self.screen,
                    w,
                    h,
                    bank,
                    i,
                    (w / 2) as i32,
                    (h / 2) as i32,
                    1.0,
                );
            }
        }
        if !self.files.is_evolution_2004() {
            self.draw_cross(zone_kind, hit.is_some());
        }
        // @ 0x00440b9f: the place sprite under the centre first (its
        // state's click kind, the cursor kind), else the zone (mode 0);
        // neither: no cursor.
        let Some((kind, mode)) = hit.or(zone_kind.map(|k| (k, 0))) else {
            return;
        };
        let range = if self.files.is_evolution_2004() {
            cursor_range_2004(kind, mode, self.cursor_range)
        } else {
            cursor_range(kind, mode, self.cursor_range)
        };
        if range.0 != self.cursor_range.0 {
            self.cursor_range = range;
            self.cursor_frame = range.0;
        }
        if kind < 1000 {
            if let Some(bank) = &self.interface {
                let idx = self.cursor_frame.max(0) as usize;
                if let Some(info) = bank.info(idx) {
                    let x = (self.width / 2) as i32 - info.w as i32 / 2;
                    let y = (self.height / 2) as i32 - info.h as i32 / 2;
                    let (w, h) = (self.width, self.height);
                    with_px!(&mut self.screen, s => {
                        let mut t = Target::screen(s.as_mut_slice(), w, h);
                        bank.draw(&mut t, Some(x), y, idx);
                    });
                }
            }
        }
        if self.now - self.cursor_time >= 1.0 / 15.0 {
            self.cursor_frame += 1;
            self.cursor_time = self.now;
            if self.cursor_frame >= self.cursor_range.1 {
                self.cursor_frame = self.cursor_range.0;
            }
        }
    }

    /// The place-sprite clicks of a warp frame: @ 0x004403e0 (click kind 1
    /// with an empty hand: the object taken — `CLICOBJET`, hidden, in the
    /// bag and in the hand; 3: `CLICOBJET`; 4: `CLICPERSO`), then
    /// @ 0x00440530 (kind 2, a character with subjects, an empty hand: the
    /// subject menu).
    fn sprite_clicks(&mut self) {
        let Some((id, kind)) = self.sprite_hit else {
            return;
        };
        let hand = self.object_in_hand();
        match kind {
            1 if hand == 0 => {
                let sprite = usize::try_from(id).map_or(0, |i| {
                    self.names.param_of(atlantis2_data::defnames::OBJETS, i)
                });
                self.with_script(|s, h| s.take_object(h, id, sprite as u8));
            }
            3 => self.set_script_var(|k| k.clicobjet, id),
            4 => self.set_script_var(|k| k.clicperso, id),
            // The 2004 program's FUN_004441a0 (@ 0x0044428a..0x004442c4):
            // 5 as 3, 6 as 4.
            5 if self.files.is_evolution_2004() => self.set_script_var(|k| k.clicobjet, id),
            6 if self.files.is_evolution_2004() => self.set_script_var(|k| k.clicperso, id),
            _ => {}
        }
        if kind == 2 && hand == 0 {
            let n = self.script.as_ref().map_or(0, |s| s.subjects.count(id));
            if n > 0 {
                self.open_subjects(id);
            }
        }
    }

    fn set_script_var(&mut self, key: impl Fn(&atlantis2_engine::script::Keys) -> usize, v: i32) {
        if let Some(s) = self.script.as_mut() {
            let k = key(&s.keys);
            s.vars[k] = v;
        }
    }

    /// The click scan (@ 0x004405b0), on a click with neither the subject
    /// menu nor the inventory open: `CLICPERSO` = the character of a kind
    /// 2 sprite hit, `CtrlScenarIN` and the timer scans, then `CLICPERSO`
    /// = `CLICOBJET` = 0, `SUJET` = −2, the click flags cleared.
    fn click_scan(&mut self) {
        if !self.click {
            return;
        }
        let character = self.sprite_hit.filter(|h| h.1 == 2).map(|h| h.0);
        if std::env::var_os("STORY_DEBUG").is_some() {
            eprintln!(
                "click scan: hit {:?} script click {:?}",
                self.sprite_hit,
                self.script.as_ref().map(|s| s.click)
            );
        }
        self.with_script(|s, h| s.click_scan(h, character));
        self.click = false;
        self.sprite_hit = None;
    }

    /// The zone click (@ 0x00420330): a move zone's departure scan, then
    /// the move; `CLICZONE` for the others.
    fn zone_click(&mut self) {
        let centre = self.centre;
        let Some(zone) = centre
            .and_then(|i| self.place.wam.view(self.place.view?)?.zones.get(i))
            .cloned()
        else {
            return;
        };
        if self.sprite_hit.is_some() {
            // A place sprite clicked this frame: `CLICZONE` = the zone's
            // value, whatever its type.
            self.set_script_var(|k| k.cliczone, zone.value);
            return;
        }
        let target = matches!(zone.kind, 1 | 2).then_some(zone.value);
        let go = self.with_script(|s, h| s.departure_scan(h, target));
        if !go {
            return;
        }
        if zone.kind > 2 && zone.kind < 88888 {
            if let Some(s) = self.script.as_mut() {
                let k = s.keys.cliczone;
                s.vars[k] = zone.value;
            }
            // The places' zone hook (@ 0x004c32c0).
            let name = zone.name.clone().unwrap_or_default();
            self.zone_hook(zone.kind, zone.value, &name);
        }
        // Type 2 (a link to another place, @ 0x00420440) is in no WAM of
        // the game.
        if zone.kind == 1 {
            self.move_setup(&zone);
        }
    }

    /// The move's set-up (@ 0x00420490, *Atlantis II*'s FUN_0049cc40).
    fn move_setup(&mut self, zone: &wam::Zone) {
        let fpu = self.camera.fpu;
        let target = zone.value as u32;
        let next = self.script.as_mut().and_then(|s| {
            let k = s.keys.nextvue;
            (s.vars[k] != 0).then(|| {
                s.vars[k] = 0;
                s.next_view
            })
        });
        self.moving.next = match next {
            Some(v) => v.and_then(|v| self.place.wam.view(v as u32)).map(|v| v.id),
            None => self.place.wam.view(target).map(|v| v.id),
        };
        let aim = || zone_aim_a3(fpu, &zone.points);
        if self.moving.next.is_none() {
            let (y, p) = aim();
            self.start_turn(y, p);
            return;
        }
        let dests: Vec<_> = self
            .place
            .view
            .and_then(|v| self.place.wam.view(v))
            .map(|v| {
                v.destinations
                    .iter()
                    .filter(|d| d.target == target)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let mut start = (999.0f32, 0.0f32);
        for d in &dests {
            if d.angles_as_given == 0 {
                start = if d.start_yaw <= 998.0 {
                    (d.start_yaw, d.start_pitch)
                } else {
                    aim()
                };
                self.moving.arrival = if d.end_yaw <= 998.0 {
                    (d.end_yaw, d.end_pitch)
                } else {
                    start
                };
                if !self.start_turn(start.0, start.1) {
                    self.moving.pending = true;
                }
            } else {
                start = (d.start_yaw, d.start_pitch);
                self.moving.arrival = (d.end_yaw, d.end_pitch);
                self.start_turn(start.0, start.1);
            }
        }
        if start.0 != 999.0 {
            return;
        }
        let (y, p) = aim();
        self.start_turn(y, p);
        self.moving.arrival = (y, p);
    }

    /// The turn's set-up (@ 0x004410b0); false when none is needed.
    fn start_turn(&mut self, yaw: f32, pitch: f32) -> bool {
        let (turn, turning) = Turn::new_a3(&self.camera, yaw, pitch, &self.zoom);
        // The script harness's turn always starts (its InitRecalage stub
        // returns 1) and ends at the next frame.
        let turning = turning || self.harness_turns;
        self.moving.turn = turning.then_some(turn);
        turning
    }

    /// The move's end (@ 0x0043ff20 @ 0x004401d4..): the new view entered
    /// at the arrival angles, then its travel video.
    fn complete_move(&mut self) {
        self.moving.pending = false;
        let Some(next) = self.moving.next.take() else {
            // No view to go to (@ 0x004400ed): `CtrlScenarIN`.
            self.with_script(|s, h| {
                s.ctrl_scenar_in(h);
            });
            return;
        };
        let old = self.place.view;
        let (yaw, pitch) = self.moving.arrival;
        self.with_script(|s, _| {
            s.arrive(next as i32);
            // `AtlWarp_EnterVue` keeps the view in the world's slot
            // (@ 0x0043fc5a).
            s.note_world_view(next as i32);
        });
        self.enter_view(next, yaw, pitch);
        if let Some(mut s) = self.script.take() {
            self.view_hook(&mut s);
            self.script = Some(s);
        }
        let dest = old.and_then(|old| {
            self.place
                .wam
                .places
                .iter()
                .flat_map(|p| p.views.iter())
                .filter(|v| v.id == old)
                .find_map(|v| v.destinations.iter().find(|d| d.target == next))
                .cloned()
        });
        if self.files.is_evolution_2004() {
            self.move_film_2004(old, next);
            return;
        }
        let world = self.world;
        let folder = WORLDS.get(world as usize).copied().unwrap_or("");
        // The transition sprites (@ 0x00435a90): per `id_spf` of the
        // destination whose entity the show table does not hide, the
        // entity's prefix and `%s%03d%03d.spr` (from view, to view).
        let spf: Vec<Bank> = match (&dest, old) {
            (Some(d), Some(old)) => d
                .sprites
                .iter()
                .filter_map(|name| {
                    if self.transition_hidden(name) {
                        return None;
                    }
                    let e = self
                        .place
                        .wam
                        .entities
                        .iter()
                        .find(|e| e.con_name.eq_ignore_ascii_case(name))?;
                    let path = crate::travel::transition_path(
                        self.startup.config.warp_res,
                        folder,
                        &e.prefix,
                        old,
                        next,
                    );
                    self.files
                        .read(&path)
                        .and_then(|d| Bank::parse(&d, self.screen.depth()).ok())
                })
                .collect(),
            _ => Vec::new(),
        };
        if let (Some(d), false) = (dest, self.double_click) {
            let hnm = crate::travel::hnm_folder(self.startup.config.warp_res);
            let path = format!("hnmtraj/{hnm}/{folder}/{}", d.video);
            // The sprites are there before the video starts, so that its
            // first frame has them.
            if self.files.size(&path).is_some() {
                self.start_video(&path, 15, true, Mode::Warp, spf);
            }
        }
    }

    /// Whether the show table hides the transition sprite's entity `name`
    /// (@ 0x0044b8b0; the 2004 program's FUN_004522b0): its
    /// `#PERSONNAGES#` id (kind 1), else its `#OBJETS#` id (kind 2), with
    /// a record not shown.
    pub(crate) fn transition_hidden(&self, name: &str) -> bool {
        self.script.as_ref().is_some_and(|s| {
            let id = self
                .names
                .id(atlantis2_data::defnames::PERSONNAGES, name.as_bytes())
                .map(|i| (i as i32, 1))
                .or_else(|_| {
                    self.names
                        .id(atlantis2_data::defnames::OBJETS, name.as_bytes())
                        .map(|i| (i as i32, 2))
                });
            id.is_ok_and(|(id, kind)| {
                s.shown
                    .iter()
                    .any(|r| r.id == id && r.kind == kind && !r.shown)
            })
        })
    }

    /// The 2004 program's move film (`AtlWarp_continue` FUN_00443cc0
    /// @ 0x00443fa0..0x004440bd): from a view, the transition sprites
    /// (FUN_004359b0(old, new)); the move's film name (FUN_00469380(old,
    /// new): the first view `old` of the WAM with a destination to `new`,
    /// its `+0x10` text); no double click and `binktraj\<name>`
    /// (FUN_00418740) existing → FUN_00402a70(film, "", 15, 1, 0): a
    /// travel film, no cine-in. No WAM's move film is on the CD
    /// (1,239 names; `binktraj\` holds the cintre's two `CINEMA` films and
    /// the labyrinth's `la*.bik`) [CONFIRMED-DATA].
    fn move_film_2004(&mut self, old: Option<u32>, next: u32) {
        let Some(old) = old else {
            return;
        };
        let Some(d) = crate::travel::destination(&self.place.wam, old, next).cloned() else {
            return;
        };
        if self.double_click || d.video.is_empty() {
            return;
        }
        let path = format!("binktraj/{}", d.video);
        if self.files.size(&path).is_some() {
            let spf = self.transition_banks_2004(old, next);
            self.film_begin_2004(&path, "", 15, true, false, spf);
        }
    }

    /// `AtlWarp_EnterVue` (@ 0x0043f840): the cube of the view loaded
    /// (`warp\Warp512\<world>\<name>`, frames to faces 1, 3, 0, 4, 5, 2),
    /// the camera turned to the arrival angles, the turn speeds stopped.
    fn enter_view(&mut self, id: u32, yaw: f32, pitch: f32) {
        let shown = self
            .script
            .as_ref()
            .map(|s| s.shown.clone())
            .unwrap_or_default();
        self.enter_view_shown(id, yaw, pitch, shown);
    }

    /// [`Game::enter_view`] with the script's show table (@ 0x0076b920)
    /// `shown`: a script's `VUE` enters the view with the script out of
    /// the game.
    fn enter_view_shown(
        &mut self,
        id: u32,
        yaw: f32,
        pitch: f32,
        shown: Vec<atlantis2_engine::script::Shown>,
    ) {
        if self.trace_views {
            self.tr(|| format!("view {id}"));
        }
        let Some(view) = self.place.wam.view(id) else {
            log::error!("{}: no view {id}", self.place.name);
            return;
        };
        let name = view.name.clone();
        let path = self.cube_path(&name);
        if self.place.cube != path {
            if let Some(faces) = self.read_cube(&name) {
                self.place.faces = faces;
            }
            self.place.cube = path.clone();
        }
        log::info!("view {id}: {path}");
        self.place.view = Some(id);
        self.place_sounds_enter(id);
        self.load_slots(id, shown);
        if self.files.is_evolution_2004() {
            // FUN_00442c80's camera code (`VUE`, the moves, `CHANGEWAM`:
            // its second argument 1; `VUEANGLES`: 0).
            let turn = !self.view_no_turn_2004;
            self.ship.enter(&mut self.camera, yaw, pitch, turn);
        } else {
            self.camera.enter(yaw, pitch);
        }
        self.look.stop();
        self.moving.turn = None;
        self.look_last = None;
        self.look_acc = 0.0;
        self.centre = self.pick_centre();
    }

    /// The in-game menu's `BT_BACK` view re-entry (@ 0x0043fd00, called
    /// with the angles of the last Escape press, @ 0x00454765): the cube
    /// of the current view read again into the six faces (@ 0x0042fd30,
    /// whatever they held: after the options' display switch, new heap
    /// blocks), the next entry's start angles (@ 0x00441610: 0x00756074 /
    /// 0x00756078) := those angles, the place sprites' slots cleared
    /// (@ 0x004384d0) and loaded again (@ 0x00438530), then the view hook
    /// (@ 0x004c2010) and the coffer's (@ 0x004c1650). Unlike the view
    /// entry 0x0043f840: the camera, the place sounds, the turn and the
    /// world's view are left as they are.
    pub(super) fn reenter_view(&mut self) {
        let Some(id) = self.place.view else {
            return;
        };
        if let Some(name) = self.place.wam.view(id).map(|v| v.name.clone()) {
            if let Some(faces) = self.read_cube(&name) {
                self.place.faces = faces;
            }
            self.place.cube = self.cube_path(&name);
        }
        let (yaw, pitch) = self.escape_angles;
        let shown = match self.script.as_mut() {
            Some(s) => {
                (s.start_x, s.start_y) = (yaw, pitch);
                s.shown.clone()
            }
            None => Vec::new(),
        };
        self.load_slots(id, shown);
        if self.files.is_evolution_2004() {
            // The 2004 re-entry FUN_00443a10 @ 0x00443c57.
            self.ship.reenter(&mut self.camera);
        }
        if let Some(mut s) = self.script.take() {
            self.view_hook(&mut s);
            self.script = Some(s);
        }
        self.centre = self.pick_centre();
    }

    /// The SPW slots of view `id` (@ 0x004384d0, then @ 0x00438530 per
    /// sprite of the view), `shown` the script's show table.
    fn load_slots(&mut self, id: u32, shown: Vec<atlantis2_engine::script::Shown>) {
        let world = self.world;
        let folder = WORLDS.get(world as usize).copied().unwrap_or("");
        // The builder's draws come from the game's one `rand()` (queued
        // values first: tests replaying the original's run).
        let (queue, rand) = (&mut self.rand_queue, &mut self.rand);
        let depth = self.screen.depth();
        let spw = crate::travel::spw_folder(self.startup.config.warp_res);
        self.slots = Slots::load_depth(
            &self.files,
            &mut self.spw_cache,
            &self.place.wam,
            id,
            folder,
            &mut || queue.pop_front().unwrap_or_else(|| rand.rand()),
            self.now,
            |id, kind| {
                shown
                    .iter()
                    .find(|r| r.id == id && r.kind == kind)
                    .map(|r| r.shown)
            },
            depth,
            spw,
        );
    }

    /// A sound file decoded (cached); `None` when missing or unreadable.
    fn sound(&mut self, path: &str) -> Option<Decoded> {
        if let Some(s) = self.sounds.get(path) {
            return s.clone();
        }
        let s = self
            .files
            .read(path)
            .and_then(|d| atlantis_codecs::decode_apc(&d).ok())
            .map(|a| (a.sample_rate, a.channels, Arc::new(a.samples)));
        if s.is_none() {
            log::warn!("{path}: not found or not APC");
        }
        self.sounds.insert(path.to_string(), s.clone());
        self.trim_sounds(path);
        s
    }

    /// Keeps the decoded sounds under [`SOUND_CACHE_BYTES`]: past it, the
    /// ones no channel holds any more are dropped (all but `keep`). The
    /// original holds no decoded copy of a finished sound (its music
    /// slots are freed on stop, 0x00433d30(0)); unbounded, a playthrough's
    /// music and voices grew this cache past 500 MB.
    fn trim_sounds(&mut self, keep: &str) {
        let bytes = |m: &HashMap<String, Option<Decoded>>| -> usize {
            m.values().flatten().map(|(_, _, pcm)| pcm.len() * 2).sum()
        };
        if bytes(&self.sounds) <= SOUND_CACHE_BYTES {
            return;
        }
        self.sounds.retain(|k, v| {
            k == keep
                || v.as_ref()
                    .is_none_or(|(_, _, pcm)| Arc::strong_count(pcm) > 1)
        });
    }

    /// A category's volume: `ftol(GlobalVolume · 0.01f · level)`
    /// (@ 0x00433bc8).
    fn level(&self, level: i32) -> i32 {
        let g = f64::from(self.startup.config.global_volume as f32) * f64::from(0.01f32);
        (g * f64::from(level)) as i32
    }

    /// The music track `path` played looped on its channel; false when the
    /// file is missing.
    fn play_music(&mut self, path: &str) -> bool {
        let Some((rate, ch, pcm)) = self.sound(path) else {
            return false;
        };
        let g = csm_gain(self.level(self.startup.config.music_volume));
        self.audio.play(CHANNEL_MUSIC, rate, ch, pcm, true, [g, g]);
        true
    }

    /// `AtlBruitages_InitWarp` (@ 0x00401f30): the listener at the view's
    /// `Warp` position of the place's `Coord` file (else 0), the active
    /// sounds forgotten (not stopped), then each of the view's `bruitage`
    /// records' ambient object added by name, its files loaded.
    fn place_sounds_enter(&mut self, view: u32) {
        self.listener = self.coord.warps.get(&view).copied().unwrap_or([0.0; 3]);
        self.place_sounds.clear();
        let Some(v) = self.place.wam.view(view) else {
            return;
        };
        let ids: Vec<u32> = v.sounds.iter().map(|b| b.ambient_id).collect();
        let all = sources(&self.place.wam);
        for id in ids {
            let Some(k) = self
                .place
                .wam
                .ambient_objects
                .iter()
                .position(|o| o.id == id)
            else {
                continue;
            };
            let name = self.place.wam.ambient_objects[k].name.clone();
            if self.place_sounds.contains_key(&name) {
                continue;
            }
            let Some(src) = all.iter().find(|s| s.id == id).cloned() else {
                continue;
            };
            for f in &src.files {
                self.sound(&format!("sfx/{f}"));
            }
            self.place_sounds.insert(name, src);
        }
    }

    /// Every place-sound channel stopped: the place sounds' part of the
    /// stop of every sound (@ 0x00433580 walks the whole sound map
    /// 0x00759340, where `AtlSound_LoadSfx` put the place sounds).
    pub(crate) fn place_sounds_stop(&mut self) {
        for ch in CHANNEL_PLACE..CHANNEL_VOICE {
            self.audio.stop(ch);
        }
    }

    /// The place sounds of a warp frame (@ 0x004024b0): in map order, each
    /// active source none of whose files plays (0x00402590: 0x00433780 on
    /// each file's name, the sound map holding one sound per name) draws
    /// one `rand()` and starts its first file at its position
    /// (0x00433280). So the objects of a view naming the same file share
    /// one voice, started by the first of them (CFuner's three torches,
    /// `2ta1_a.apc`, at `TorcheDroite`); a voice of the previous view goes
    /// on at its old position until it ends, and the new view's other
    /// files start at once on free channels. The gains follow the
    /// listener. The original hands the positions to DirectSound3D
    /// (minimum distance 100, rolloff 1, the listener facing the camera's
    /// −Z, heights dropped); here the gain is 100 / distance beyond 100
    /// and the side's share of the direction in the listener's frame pans
    /// it, DirectSound3D's own panning law being Windows'.
    fn place_sounds_frame(&mut self) {
        if self.files.is_evolution_2004() {
            self.place_sounds_frame_2004();
            return;
        }
        // The voices that ended free their channels.
        for (k, v) in self.place_voices.iter_mut().enumerate() {
            if v.is_some() && !self.audio.is_playing(CHANNEL_PLACE + k) {
                *v = None;
            }
        }
        let entries: Vec<Source> = self.place_sounds.values().cloned().collect();
        for src in &entries {
            let busy = src.files.iter().any(|f| {
                self.place_voices
                    .iter()
                    .flatten()
                    .any(|(v, _)| v.eq_ignore_ascii_case(f))
            });
            if busy {
                continue;
            }
            if !self.stub_rand {
                self.rand.rand();
            }
            let Some(first) = src.files.first() else {
                continue;
            };
            let Some(k) = self.place_voices.iter().position(Option::is_none) else {
                log::debug!("no free place channel for {first}");
                continue;
            };
            if let Some((rate, chans, pcm)) = self.sound(&format!("sfx/{first}")) {
                let gains = self.place_gains(src.pos);
                self.audio
                    .play(CHANNEL_PLACE + k, rate, chans, pcm, false, gains);
                self.place_voices[k] = Some((first.clone(), src.pos));
            }
        }
        for k in 0..self.place_voices.len() {
            if let Some((_, pos)) = self.place_voices[k] {
                let gains = self.place_gains(pos);
                self.audio.set_gain(CHANNEL_PLACE + k, gains);
            }
        }
        // The listener moved for the other 3D sounds too.
        self.sfx_3d_gains();
    }

    /// Tests: the place sounds playing, by channel: the file and the
    /// position it was started at.
    #[doc(hidden)]
    pub fn test_place_voices(&self) -> Vec<(usize, String, [f32; 3])> {
        self.place_voices
            .iter()
            .enumerate()
            .filter_map(|(k, v)| {
                let (f, p) = v.as_ref()?;
                self.audio
                    .is_playing(CHANNEL_PLACE + k)
                    .then(|| (CHANNEL_PLACE + k, f.clone(), *p))
            })
            .collect()
    }

    /// The left and right gains of a place sound at `pos` for the
    /// listener as the camera turns it.
    fn place_gains(&self, pos: [f32; 3]) -> [f32; 2] {
        let (yaw, pitch) = self.camera.angles();
        let (ps, pc) = (f64::from(pitch).sin(), f64::from(pitch).cos());
        let (ys, yc) = (f64::from(yaw).sin(), f64::from(yaw).cos());
        let front = [-pc * yc, ps, -pc * ys];
        let top = [ps * yc, pc, ps * ys];
        // Left-handed: right = top × front.
        let right = [
            top[1] * front[2] - top[2] * front[1],
            top[2] * front[0] - top[0] * front[2],
            top[0] * front[1] - top[1] * front[0],
        ];
        let base = csm_gain(self.level(self.startup.config.sfx_volume));
        let l = [
            f64::from(self.listener[0]),
            0.0,
            f64::from(self.listener[1]),
        ];
        let d = [f64::from(pos[0]) - l[0], 0.0, f64::from(pos[1]) - l[2]];
        let dist = (d[0] * d[0] + d[2] * d[2]).sqrt();
        let att = if dist > 100.0 { 100.0 / dist } else { 1.0 };
        let pan = if dist > 0.0 {
            (d[0] * right[0] + d[2] * right[2]) / dist
        } else {
            0.0
        };
        let g = base * att as f32;
        [
            g * (1.0 - pan).min(1.0) as f32,
            g * (1.0 + pan).min(1.0) as f32,
        ]
    }

    /// The 2004 program's place sounds as before: the k-th active source
    /// on the channel `CHANNEL_PLACE + k`, restarted when that channel is
    /// silent, its gain set to the source's.
    fn place_sounds_frame_2004(&mut self) {
        let entries: Vec<Source> = self.place_sounds.values().cloned().collect();
        for (k, src) in entries.iter().enumerate() {
            let ch = CHANNEL_PLACE + k;
            if ch >= CHANNEL_VOICE {
                break;
            }
            let gains = self.place_gains(src.pos);
            if !self.audio.is_playing(ch) {
                if !self.stub_rand {
                    self.rand.rand();
                }
                if let Some(first) = src.files.first() {
                    if let Some((rate, chans, pcm)) = self.sound(&format!("sfx/{first}")) {
                        self.audio.play(ch, rate, chans, pcm, false, gains);
                    }
                }
            } else {
                self.audio.set_gain(ch, gains);
            }
        }
    }

    /// The text of a save of the script's state (the writer @ 0x00459ee0).
    fn save_text(&self, s: &Script) -> Vec<u8> {
        use atlantis3_data::save::{PersoDialogs, SaveGame, Subject};
        if self.files.is_evolution_2004() {
            // The 2004 program's writer (FUN_0045f080).
            return self.save_text_2004(s);
        }
        let obj_name = |id: i32| {
            usize::try_from(id)
                .ok()
                .and_then(|i| self.names.name(atlantis2_data::defnames::OBJETS, i))
                .map(<[u8]>::to_vec)
                .unwrap_or_default()
        };
        let dialogs = s
            .subjects
            .characters()
            .map(|p| PersoDialogs {
                perso: p,
                subjects: (0..s.subjects.count(p).max(0) as usize)
                    .map(|i| {
                        let e = s.subjects.entry(p, i);
                        Subject {
                            etat: e.flag != 0,
                            id: e.index,
                            nb_sprite: e.value,
                        }
                    })
                    .collect(),
            })
            .collect();
        let q = self.saved_quaternion;
        let mut g = SaveGame {
            current_cd: self.current_cd,
            // The same writer for the script's quick saves (`SAVE=n`) and
            // the menu's (@ 0x00459ee0): the clock's date and time.
            date_and_time: pages::date_and_time_now(self.local_time()),
            wam: s.wam.clone(),
            monde: s.a3.world,
            vue: s.current_view.unwrap_or(0),
            chapitre: s.chapter,
            flags: Vec::new(),
            objects: s.bag.iter().map(|e| obj_name(e.id)).collect(),
            dialogs,
            quaternion: q.map(Some),
        };
        g.set_flags_from_table(&s.flags);
        g.write()
    }

    fn store_save(&mut self, name: &str, data: Vec<u8>) {
        log::info!("-- Debut de la sauvegarde -- {name}");
        if let Some(dir) = &self.save_dir {
            let _ = std::fs::create_dir_all(dir);
            if let Err(e) = std::fs::write(dir.join(name), &data) {
                log::warn!("{name}: {e}");
            }
        }
        self.saves_written.push(name.to_string());
        self.saves.insert(name.to_string(), data);
    }

    /// A save file kept by the app (the browser's storage), as if written
    /// in an earlier session: the menus and the scripts' loads see it.
    pub fn insert_save(&mut self, name: &str, data: Vec<u8>) {
        self.saves.insert(name.to_string(), data);
    }

    /// The save files written since the last call (name and bytes; the
    /// thumbnails under their `spr_<width>/` names), for an app that keeps
    /// them elsewhere than [`Game::save_dir`].
    pub fn take_written_saves(&mut self) -> Vec<(String, Vec<u8>)> {
        let names = std::mem::take(&mut self.saves_written);
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        for n in names {
            if out.iter().any(|(m, _)| *m == n) {
                continue;
            }
            if let Some(d) = self.saves.get(&n) {
                out.push((n, d.clone()));
            }
        }
        out
    }

    fn read_save(&self, name: &str) -> Option<Vec<u8>> {
        self.saves.get(name).cloned().or_else(|| {
            self.save_dir
                .as_ref()
                .and_then(|d| std::fs::read(d.join(name)).ok())
        })
    }

    /// A save's text by file name (tests).
    pub fn saved(&self, name: &str) -> Option<&[u8]> {
        self.saves.get(name).map(Vec::as_slice)
    }

    fn texts(&mut self) -> &crate::text::Texts {
        let lang = self.startup.text_language();
        self.texts
            .get_or_insert_with(|| crate::text::Texts::load(&self.files, &lang))
    }

    /// `AtlSubtitle_Set(GetTextFromDial(dialog, line), r, g, b, 0)`
    /// (@ 0x004655a0, @ 0x0040e290) as the C code calls it (the star
    /// room's tips). Logged `text <dialog> <line>`, `sub set r g b 0`.
    pub(crate) fn c_subtitle_set(&mut self, dialog: i32, line: i32, rgb: [u8; 3]) {
        self.tr(|| format!("text {dialog} {line}"));
        self.tr(|| format!("sub set {} {} {} 0", rgb[0], rgb[1], rgb[2]));
        let text = self.texts().dial(dialog, line).map(<[u8]>::to_vec);
        self.subtitle = text.map(|text| Subtitle {
            text,
            rgb,
            caption: false,
        });
    }

    /// `AtlSubtitle_Clear` (@ 0x0040e330) as the C code calls it. Logged
    /// `sub clear`.
    pub(crate) fn c_subtitle_clear(&mut self) {
        self.tr(|| "sub clear".into());
        self.subtitle = None;
    }

    /// The music volume set (@ 0x00434100): 0x007178e8 := v clamped to
    /// 0..=99, the music stream's gain from master × music at once.
    pub(crate) fn music_volume_set(&mut self, v: i32) {
        self.startup.config.music_volume = v.clamp(0, 99);
        let g = csm_gain(self.level(self.startup.config.music_volume));
        self.audio.set_gain(CHANNEL_MUSIC, [g, g]);
    }

    /// The music volume (@ 0x007178e8).
    pub(crate) fn music_level(&self) -> i32 {
        self.startup.config.music_volume
    }

    /// `AtlDial_MainInit` for world `monde` (its `rand()` draws included).
    fn load_dialogs(&mut self, monde: i32) {
        let folder = WORLDS.get(monde as usize).copied().unwrap_or("");
        let lang = self.startup.text_language();
        let mut stub = Rand::new(0);
        let rand = if self.stub_rand {
            &mut stub
        } else {
            &mut self.rand
        };
        let hnm = crate::travel::hnm_folder(self.startup.config.warp_res);
        self.dialogs = Some(crate::dialog::Dialogs::load_in(
            &self.files,
            hnm,
            folder,
            &lang,
            rand,
        ));
    }

    /// `AtlDial_start(n, voixoff)` (@ 0x0040cfe0).
    fn start_dialog(&mut self, n: i32, voixoff: bool) {
        // The subtitle line cleared, the voice slots stopped and freed
        // (@ 0x0040db90).
        self.subtitle = None;
        self.voices_clear();
        let saved_fov = self.camera_fov;
        if self.running.is_some() {
            log::warn!("AtlDial_Start({n}) : dialogue deja initialise");
            return;
        }
        if self.dialogs.is_none() {
            let w = self.world;
            self.load_dialogs(w);
        }
        let mut dialogs = self.dialogs.take().unwrap();
        // The body videos' folder as WarpRes is now (@ 0x00417280).
        dialogs.hnm = crate::travel::hnm_folder(self.startup.config.warp_res);
        let mut stub = Rand::new(0);
        let rand = if self.stub_rand {
            &mut stub
        } else {
            &mut self.rand
        };
        dialogs.open(n, voixoff, rand);
        if dialogs.count(n) == 0 {
            log::warn!("CDialogue::Open() : le dialogue {n} n'existe pas");
        }
        self.dialogs = Some(dialogs);
        // The dialog's body surface: the warp view for a 3D dialog (640 ×
        // 480 with WarpRes 512, 800 × 600 when the start-up's WarpRes was
        // 1024), the screen's size for a voice-over (@ 0x0040cfe0: `new
        // CDialogue(w, h, voixoff)`).
        let (sw, sh) = if voixoff {
            (self.width, self.height)
        } else {
            let view = self.startup.warp_view();
            if view != self.dialog_size() {
                self.dialog_renderer.resize(view.0, view.1);
                // The heads are made for the surface's size.
                self.heads.clear();
            }
            view
        };
        self.running = Some(crate::dialog::Running {
            dialog: n,
            voixoff,
            line: 0,
            last: String::new(),
            hidden: None,
            saved_fov,
            video: None,
            voice_end: None,
            voice_played: 0,
            voice_moved: f64::NEG_INFINITY,
            voice_calls: 0,
            head_frame: 0,
            lipsync: None,
            voice_start: 0.0,
            back: self.mode,
            surface: Surface::new(self.depth(), sw * sh),
        });
        self.look.stop();
        if self.next_line() {
            self.perform();
        }
        self.mode = Mode::Dialog;
        if !voixoff {
            self.dialog_camera();
        }
    }

    /// The current line's entry.
    fn dialog_entry(&self) -> Option<crate::dialog::Entry> {
        let r = self.running.as_ref()?;
        self.dialogs.as_ref()?.entry(r.dialog, r.line).cloned()
    }

    /// `NextReplique` (@ 0x00466890): the voice stopped, the next line's
    /// body video (reopened only when its path changed) and voice; false
    /// past the last line.
    fn next_line(&mut self) -> bool {
        self.audio.stop(CHANNEL_VOICE);
        self.ev(|| "Stop".into());
        let Some(r) = self.running.as_mut() else {
            return false;
        };
        r.voice_end = None;
        r.line += 1;
        let (n, line, voixoff) = (r.dialog, r.line, r.voixoff);
        let Some(d) = self.dialogs.as_ref() else {
            return false;
        };
        if line > d.count(n) {
            return false;
        }
        let Some(e) = d.entry(n, line).cloned() else {
            return false;
        };
        let lang = self.startup.voice_language();
        let voice = d.voice_path(&e, &lang);
        let video = d.video_path(&e);
        if !voixoff {
            let same = self
                .running
                .as_ref()
                .and_then(|r| r.video.as_ref())
                .is_some_and(|v| v.path.eq_ignore_ascii_case(&video));
            if !same {
                let depth = self.depth();
                let opened = self.files.read(&video).and_then(|data| {
                    crate::dialog::BodyVideo::open_depth(&video, Arc::from(data), depth)
                });
                let path = video.replace('/', "\\");
                self.ev(|| format!("VideoOpen({path})"));
                if let Some(r) = self.running.as_mut() {
                    r.video = opened;
                }
            }
        }
        // `LoadSfx(voice, 1, class 2)`: Global × 0.01 × VoicesVolume.
        let end = self.sound(&voice).map(|(rate, ch, pcm)| {
            let g = csm_gain(self.level(self.startup.config.voices_volume));
            let frames = pcm.len() as f64 / f64::from(ch.max(1));
            self.audio.play(CHANNEL_VOICE, rate, ch, pcm, false, [g, g]);
            self.now + frames / f64::from(rate.max(1))
        });
        // The line's lip-sync analyser (@ 0x00466890), not for a
        // voice-over.
        let lipsync = if voixoff {
            None
        } else {
            let perso = self
                .dialogs
                .as_ref()
                .and_then(|d| d.perso(&e.speaker))
                .cloned();
            match (perso, self.sound(&voice)) {
                (Some(p), Some((_, _, pcm))) => Some(crate::lipsync::LipSync::new(
                    atlantis2_engine::Fpu::Chop,
                    &pcm,
                    p.smooth,
                    p.stretch,
                    p.tab_weights,
                    crate::lipsync::gw08(atlantis2_engine::Fpu::Chop, p.global_weight),
                )),
                _ => None,
            }
        };
        let v = voice.replace('/', "\\");
        self.ev(|| format!("LoadSfx({v})"));
        self.ev(|| format!("Play({v})"));
        let now = self.now;
        if let Some(r) = self.running.as_mut() {
            r.voice_end = end;
            r.voice_played = 0;
            r.voice_moved = f64::NEG_INFINITY;
            r.voice_calls = 0;
            r.head_frame = 0;
            r.lipsync = lipsync;
            r.voice_start = now;
        }
        true
    }

    /// Whether the line's voice still plays (a missing voice never ends).
    ///
    /// The original asks the sound library (`CDialogue::Perform`
    /// @ 0x00467120: the voice loaded and no longer playing), so a line
    /// lasts until its last sample has been mixed, whenever the samples
    /// started. Here: while the voice's channel holds samples not yet
    /// played; when no output moves the channel on (none, or one that
    /// stopped), until the voice's length has passed on the game's clock
    /// and the channel has stood still for [`VOICE_STALL`].
    fn voice_playing(&mut self) -> bool {
        let model = self.voice_model;
        let now = self.now;
        let queued = self.audio.is_playing(CHANNEL_VOICE);
        let played = self.audio.played(CHANNEL_VOICE);
        let Some(r) = self.running.as_mut() else {
            return false;
        };
        let playing = match model {
            // Tests: a voice plays for this many `IsPlaying` calls.
            Some(n) => {
                r.voice_calls += 1;
                r.voice_calls <= n
            }
            None => match r.voice_end {
                None => true,
                // Every sample played, or the channel taken away.
                Some(_) if !queued => false,
                Some(end) => {
                    if let Some(p) = played.filter(|&p| p != r.voice_played) {
                        r.voice_played = p;
                        r.voice_moved = now;
                    }
                    now < end || now - r.voice_moved < VOICE_STALL
                }
            },
        };
        self.ev(|| format!("IsPlaying->{}", u8::from(playing)));
        playing
    }

    /// A dialog event for the tests' log.
    fn ev(&mut self, f: impl FnOnce() -> String) {
        if let Some(l) = self.dialog_events.as_mut() {
            l.push(f());
        }
    }

    /// `CDialogue::Perform` (@ 0x00467120), the 15 Hz step: the next line
    /// when the voice ended; the panorama into the dialog surface (at the
    /// screen for a voice-over), the body video over it; false at the end.
    fn perform(&mut self) -> bool {
        let has_voice = self
            .running
            .as_ref()
            .is_some_and(|r| r.voice_end.is_some() || self.voice_model.is_some());
        if has_voice && !self.voice_playing() && !self.next_line() {
            return false;
        }
        let Some(mut r) = self.running.take() else {
            return false;
        };
        if r.voixoff {
            // The panorama into the body surface at the screen's size
            // (@ 0x00467120: the warp frame @ 0x00440690(+0x360)); `Render`
            // copies it to the screen at every pass.
            self.draw_warp_only();
            r.surface.copy_from(&self.screen);
        } else {
            let (sw, sh) = self.dialog_size();
            // Viewport(640, 480) (@ 0x0043f760): centre and projection.
            let fov = self.camera_fov;
            (self.camera.cx, self.camera.cy) = ((sw / 2) as f32, (sh / 2) as f32);
            self.camera.set_fov(fov, sw as u32, sh as u32);
            if r.video.is_some() {
                // The warp pass into the body surface (0x00440690
                // @ 0x00467690): the sprite pass's sounds (stopped, a
                // dialog runs), the shown slots drawn into the faces, the
                // cube, then the 15 Hz step in game mode 5 (no hand-over).
                self.anim_sounds_a3();
                self.dialog_cube(&mut r.surface, true);
                if std::mem::take(&mut self.anim_tick) {
                    self.slots.step_in(self.now, &mut self.rand, true);
                }
            } else {
                // No video open: the original makes no warp pass
                // (@ 0x00467725) and the surface keeps what it held; what
                // a surface no video ever drew holds is not established,
                // so the bare panorama is drawn as before.
                self.dialog_cube(&mut r.surface, false);
            }
            match r.video.as_mut() {
                Some(v) => {
                    r.head_frame = v.draw_next(&mut r.surface, sw, sh);
                    let f = r.head_frame;
                    self.ev(|| format!("VideoFrame(#{f})"));
                }
                None => r.head_frame += 1,
            }
            let f = r.head_frame;
            self.ev(|| format!("HeadStep({f})"));
            self.running = Some(r);
            // The speaker's tick (@ 0x004790d0): the eyes, the pose.
            if let Some(e) = self.dialog_entry().filter(|_| self.dialog_heads) {
                let mut rand = std::mem::replace(&mut self.rand, Rand::new(0));
                if let Some(h) = self.head(&e.speaker, e.stand) {
                    h.eyes_a3(&mut rand);
                    h.pose(f);
                }
                self.rand = rand;
            }
            return true;
        }
        self.running = Some(r);
        true
    }

    /// The camera set-up for the current speaker (@ 0x0040b700): the field
    /// of view `[Focale<stand>][camera]`, then the pitch of the head's
    /// camera (`Orient` @ 0x00441630, the head `.db`'s camera record), or
    /// levelled without one (`Horizontalize` @ 0x004418a0); the yaw kept.
    /// Rhea's old couple, `dame` and `mons`, take their own branch first
    /// (@ 0x0040b7c2..0x0040b80a, 0x0040b8e3..0x0040b907): the field of
    /// view and the yaw Rhea's entry stored (`rhea::RheaCamera`),
    /// `SetFov`, `Horizontalize`, then `RunOneCommand("(AngleWarpXNow=%d)",
    /// now = 1)` with the yaw truncated (`_ftol`), run at once.
    fn dialog_camera(&mut self) {
        let Some(e) = self.dialog_entry() else { return };
        if let Some(k) = ["dame", "mons"].iter().position(|n| e.speaker == *n) {
            log::debug!("{} init", if k == 0 { "DAME" } else { "MONS" });
            let cam = self.puzzles.rhea.dialog_camera;
            let deg = cam.fov[k];
            self.camera_fov = dialog_fov(self.camera.fpu, deg);
            self.ev(|| format!("SetFov({:08x})", deg.to_bits()));
            self.ev(|| "Horizontalize".into());
            self.camera.horizontalize();
            let cmd = format!("(AngleWarpXNow={})", cam.yaw[k] as i32);
            self.ev(|| format!("RunOneCommand({cmd}, now=1)"));
            self.run_command_now(&cmd);
            log::debug!("---");
            return;
        }
        let Some(d) = self.dialogs.as_ref() else {
            return;
        };
        let deg = d.focale(&e);
        let head = d.head_camera(&e.speaker, e.stand, e.camera);
        self.camera_fov = dialog_fov(self.camera.fpu, deg);
        self.ev(|| format!("SetFov({:08x})", deg.to_bits()));
        match head {
            Some(q) => {
                self.ev(|| "Orient".into());
                self.camera.orient_to(q)
            }
            None => {
                self.ev(|| "Horizontalize".into());
                self.camera.horizontalize()
            }
        }
    }

    /// `AtlDial_Continue` (@ 0x0040d3e0), every frame of mode 5.
    fn dialog_frame(&mut self) {
        if std::mem::take(&mut self.dialog_tick) {
            if std::mem::take(&mut self.click) {
                self.double_click = false;
                if !self.next_line() {
                    self.close_dialog();
                    return;
                }
            }
            if !self.perform() {
                self.close_dialog();
                return;
            }
            let voixoff = self.running.as_ref().is_some_and(|r| r.voixoff);
            let Some(e) = self.dialog_entry() else {
                self.close_dialog();
                return;
            };
            let last = self
                .running
                .as_ref()
                .map(|r| r.last.clone())
                .unwrap_or_default();
            if !voixoff && e.speaker != last {
                self.show_hidden();
                if crate::dialog::Dialogs::is_player(&e.speaker) {
                    self.dialog_camera();
                    if let Some(r) = self.running.as_mut() {
                        r.last = e.speaker.clone();
                    }
                    self.ev(|| "Turn".into());
                    self.camera.yaw(std::f32::consts::PI);
                    self.perform();
                    return;
                }
                self.dialog_camera();
                if crate::dialog::Dialogs::is_player(&last)
                    && e.speaker != "dame"
                    && e.speaker != "mons"
                {
                    self.ev(|| "Turn".into());
                    self.camera.yaw(std::f32::consts::PI);
                }
                if let Some(r) = self.running.as_mut() {
                    r.last = e.speaker.clone();
                }
                // The speaker's place animations hidden while he speaks;
                // only the last one is remembered.
                let ids: Vec<String> = self
                    .dialogs
                    .as_ref()
                    .and_then(|d| d.perso(&e.speaker))
                    .map(|p| p.id_texts.clone())
                    .unwrap_or_default();
                for name in ids {
                    let Ok(id) = self
                        .names
                        .id(atlantis2_data::defnames::PERSONNAGES, name.as_bytes())
                    else {
                        continue;
                    };
                    let id = id as i32;
                    let state = self
                        .slots
                        .slots
                        .iter()
                        .find(|s| s.id == id && s.kind == 1 && s.shown)
                        .map_or(-1, |s| s.state.anim as i32);
                    if let Some(r) = self.running.as_mut() {
                        r.hidden = Some((id, state));
                    }
                    self.ev(|| format!("AnimHide({id})"));
                    // `AnimHide` is HIDEPERSO's 0x0045f610: the slots and
                    // the show table (id, 1) := 0 (@ 0x0045f688).
                    self.slots.hide(id, 1, self.now);
                    if let Some(s) = self.script.as_mut() {
                        s.show_row(id, false, 1);
                    }
                }
                self.perform();
                return;
            }
        }
        self.dialog_render();
    }

    /// The remembered place animation shown again (@ 0x0045f520).
    fn show_hidden(&mut self) {
        if let Some((id, state)) = self.running.as_mut().and_then(|r| r.hidden.take()) {
            if state != -1 {
                self.ev(|| format!("AnimShow({id})"));
                // SHOWPERSO's 0x0045f520: the slot and the show table
                // (id, 1) := 1 (@ 0x0045f5fb).
                self.slots.show(id, 1, state, self.now);
                if let Some(s) = self.script.as_mut() {
                    s.show_row(id, true, 1);
                }
            }
        }
    }

    /// `CDialogue::Render` (@ 0x00467c70) and the flip: the dialog surface
    /// stretched to the screen (a voice-over's, at the screen's size, copied
    /// as it is: @ 0x004ecc40 to the screen at every pass, the head
    /// @ 0x00469910 skipped), then the line's subtitle (`CDialogue::Display`
    /// @ 0x0046a0e0).
    fn dialog_render(&mut self) {
        self.ev(|| "Render".into());
        let Some(r) = self.running.as_ref() else {
            return;
        };
        if r.voixoff {
            let src = r.surface.clone();
            self.screen.copy_from(&src);
        } else {
            let (sw, sh) = self.dialog_size();
            let (w, h) = (self.width, self.height);
            // The body surface into the destination, then the head over it
            // with a Z buffer cleared to 0 (@ 0x00467c70), then the stretch.
            let mut dest = r.surface.clone();
            if self.dialog_heads {
                self.draw_head(&mut dest);
            }
            fn stretch<P: Copy>(
                dest: &[P],
                out: &mut [P],
                (sw, sh): (usize, usize),
                (w, h): (usize, usize),
            ) {
                for y in 0..h {
                    let sy = y * sh / h;
                    for x in 0..w {
                        out[y * w + x] = dest[sy * sw + x * sw / w];
                    }
                }
            }
            match (&dest, &mut self.screen) {
                (Surface::Rgb565(d), Surface::Rgb565(o)) => stretch(d, o, (sw, sh), (w, h)),
                (Surface::Xrgb8888(d), Surface::Xrgb8888(o)) => stretch(d, o, (sw, sh), (w, h)),
                _ => {}
            }
        }
        if self.startup.config.subtitle_on {
            if let Some(e) = self.dialog_entry() {
                let (w, h) = (self.width, self.height);
                self.texts();
                let t = self.texts.as_ref().unwrap();
                with_px!(&mut self.screen, s => t.print_shadowed(
                    s,
                    w,
                    h,
                    &e.text,
                    crate::text::DIALOG_SHADOW,
                    crate::text::DIALOG_TEXT,
                    0xffffff,
                ));
            }
        }
        // Then the subtitle line or the voice slots (@ 0x0040fff8).
        self.flip_texts();
    }

    /// The 3D dialogs' surface size (the warp view, [`Startup::warp_view`],
    /// taken at each dialog's open).
    fn dialog_size(&self) -> (usize, usize) {
        (self.dialog_renderer.width(), self.dialog_renderer.height())
    }

    /// The current speaker's head (`AddStand` @ 0x004782c0), loaded at its
    /// first use: `mesh\<mesh>s<stand>.db`, `map\Stand<stand>\<mesh>.tga`
    /// and its eye maps.
    fn head(&mut self, speaker: &str, stand: i32) -> Option<&mut atlantis2_engine::head::Head> {
        let mesh = self.dialogs.as_ref()?.perso(speaker)?.mesh.clone();
        let key = (mesh.clone(), stand);
        if !self.heads.contains_key(&key) {
            let files = &self.files;
            let tga = |n: String| {
                files
                    .read(&format!("map/Stand{stand}/{n}.tga"))
                    .and_then(|d| atlantis2_data::tga::Tga::parse(&d).ok())
            };
            let (sw, sh) = self.dialog_size();
            let head = files
                .read(&format!("mesh/{mesh}s{stand}.db"))
                .and_then(|d| atlantis3_data::db::parse(&d).ok())
                .and_then(|scene| {
                    let open = tga(mesh.clone())?;
                    atlantis2_engine::head::Head::new_a3(
                        atlantis2_engine::Fpu::Chop,
                        &scene,
                        &mesh,
                        sw,
                        sh,
                        open,
                        [
                            tga(format!("{mesh}yf")),
                            tga(format!("{mesh}ymf")),
                            tga(format!("{mesh}yd")),
                            tga(format!("{mesh}yg")),
                        ],
                    )
                    .map_err(|e| log::warn!("{mesh}s{stand}.db: {e}"))
                    .ok()
                });
            self.heads.insert(key.clone(), head);
        }
        self.heads.get_mut(&key)?.as_mut()
    }

    /// The lip-sync and the mouth (@ 0x00469870), then the head drawn over
    /// `dest` (@ 0x00469910) with the line's camera.
    fn draw_head(&mut self, dest: &mut Surface) {
        let Some(e) = self.dialog_entry() else { return };
        // On a 32-bit display the maps are loaded in x8r8g8b8 (@ 0x00418e70
        // in the display's format).
        let x888 = matches!(dest, Surface::Xrgb8888(_));
        let maps32 = if x888 {
            self.dialogs
                .as_ref()
                .and_then(|d| d.perso(&e.speaker))
                .map(|p| p.mesh.clone())
                .filter(|m| {
                    !self
                        .heads
                        .get(&(m.clone(), e.stand))
                        .and_then(|h| h.as_ref())
                        .is_some_and(|h| h.has_x888())
                })
                .and_then(|mesh| {
                    let tga = |n: String| {
                        self.files
                            .read(&format!("map/Stand{}/{n}.tga", e.stand))
                            .and_then(|d| atlantis2_data::tga::Tga32::parse(&d).ok())
                    };
                    Some((
                        tga(mesh.clone())?,
                        [
                            tga(format!("{mesh}yf")),
                            tga(format!("{mesh}ymf")),
                            tga(format!("{mesh}yd")),
                            tga(format!("{mesh}yg")),
                        ],
                    ))
                })
        } else {
            None
        };
        let fpu = atlantis2_engine::Fpu::Chop;
        let now = self.now;
        let weights = self.running.as_mut().and_then(|r| {
            let t = crate::lipsync::t_of(fpu, now - r.voice_start);
            r.lipsync.as_mut().and_then(|l| l.eval(t))
        });
        let humeur = self.startup.config.humeur;
        let (sw, sh) = self.dialog_size();
        let Some(h) = self.head(&e.speaker, e.stand) else {
            return;
        };
        if let Some((open, eyes)) = maps32 {
            h.set_x888_maps(open, eyes);
        }
        let mood = if humeur && e.speaker == "hero" {
            e.mood + 4
        } else {
            e.mood
        };
        let factors = weights.map_or([0.0; 9], |w| crate::lipsync::lerp_factors(fpu, &w));
        h.mouth_a3(mood, weights.as_ref(), &factors);
        let mut z = vec![0u32; sw * sh];
        let cam = e.camera.max(1) as usize;
        match dest {
            Surface::Rgb565(d) => h.display_a3(cam, d, &mut z, sw, sh),
            Surface::Xrgb8888(d) => h.display_a3_x888(cam, d, &mut z, sw, sh),
        };
    }

    /// `AtlDial_Close` (@ 0x0040e3b0): the hidden animation shown, the
    /// panorama turned back when a player spoke last, the field of view
    /// restored, the mode back, then `Interp_CloseInterrupt(0)`.
    fn close_dialog(&mut self) {
        self.audio.stop(CHANNEL_VOICE);
        self.show_hidden();
        let Some(r) = self.running.take() else { return };
        if !r.voixoff && crate::dialog::Dialogs::is_player(&r.last) {
            self.ev(|| "Turn".into());
            self.camera.yaw(std::f32::consts::PI);
        }
        self.camera_fov = r.saved_fov;
        let (w, h) = (self.width as u32, self.height as u32);
        (self.camera.cx, self.camera.cy) = ((w / 2) as f32, (h / 2) as f32);
        self.camera.set_fov(self.camera_fov, w, h);
        self.mode = r.back;
        self.click = false;
        self.look_last = None;
        self.ev(|| "CloseInterrupt".into());
        self.with_script(|s, h| s.close_interrupt(h));
    }

    fn not_ported(&mut self, what: &str) {
        if !self.not_ported.iter().any(|w| w == what) {
            log::warn!("not ported yet: {what}");
            self.not_ported.push(what.to_string());
        }
    }

    /// Enters a view directly at (yaw, pitch) radians (tests and the
    /// developers' example): as a move's arrival, without its script.
    pub fn enter_at(&mut self, view: u32, yaw: f32, pitch: f32) {
        self.mode = Mode::Warp;
        self.moving = Moving::default();
        self.enter_view(view, yaw, pitch);
    }

    /// Loads a place as `CHANGEWAM` does, without its script commands
    /// (tests).
    pub fn load_place(&mut self, wam: &str) -> bool {
        Host::load_wam(self, wam)
    }

    /// Runs a script command as `RunOneCommand` does (`(KEY=value)`).
    pub fn run_command(&mut self, command: &str) {
        self.with_script(|s, h| s.run_command(h, command.as_bytes()));
    }

    /// `RunOneCommand(command, now = 1)` (@ 0x00447840): never queued
    /// behind a waiting section. Under a script command (a dialog started
    /// by `DIAL`, the script borrowed) only `AngleWarpXNow` is met: its
    /// turn runs at once and the script's own copy of the angle (read by
    /// `INITRECALAGE`) is set before the next frame.
    fn run_command_now(&mut self, command: &str) {
        if let Some(mut s) = self.script.take() {
            s.run_command_now(self, command.as_bytes());
            self.script = Some(s);
            return;
        }
        let Some(v) = command
            .strip_prefix("(AngleWarpXNow=")
            .and_then(|r| r.strip_suffix(')'))
            .and_then(|v| v.parse::<i32>().ok())
        else {
            log::warn!("RunOneCommand({command}): no script");
            return;
        };
        let a = atlantis2_engine::script::a3::deg_to_rad_a3(self.camera.fpu, v);
        Host::turn_now(self, true, a);
        self.angle_x_now = Some(a);
    }

    /// Draws the warp (the place animations, then the cube) with a given
    /// camera matrix under the control word `fpu`, the projection being
    /// the camera's (tests: the goldens give the original's matrices).
    #[doc(hidden)]
    pub fn draw_with_matrix(&mut self, matrix: &[f32; 9], fpu: Fpu) -> &[u16] {
        self.draw_with_matrix_surface(matrix, fpu);
        self.screen()
    }

    /// [`Game::draw_with_matrix`] on either display (the harnesses'
    /// pre-fill: 0xf81f, or 0x5af81f5a at 32 bits).
    #[doc(hidden)]
    pub fn draw_with_matrix_surface(&mut self, matrix: &[f32; 9], fpu: Fpu) -> &Surface {
        self.renderer.fpu = fpu;
        let proj = self.camera.projection();
        match &mut self.screen {
            Surface::Rgb565(s) => s.fill(0xf81f),
            Surface::Xrgb8888(s) => s.fill(0x5af8_1f5a),
        }
        self.render_cube(matrix, proj, true);
        &self.screen
    }

    /// The faces after the sprite pass of the last draw (tests), on a
    /// 16-bit display.
    #[doc(hidden)]
    pub fn sprite_faces(&self) -> &[Vec<u16>; 6] {
        static NONE: [Vec<u16>; 6] = [const { Vec::new() }; 6];
        self.work.as_565().unwrap_or(&NONE)
    }

    /// The faces after the sprite pass of the last draw (tests), in the
    /// display's format.
    #[doc(hidden)]
    pub fn sprite_faces_px(&self) -> &Faces {
        &self.work
    }

    /// Whether a play that C code started (a slot not played by the clock
    /// at the view entry) still runs (tests: the player waits for it).
    #[doc(hidden)]
    pub fn driven_play_running(&self) -> bool {
        self.slots
            .slots
            .iter()
            .any(|s| s.driven && s.shown && s.mode == 1 && !s.ended)
    }

    /// Whether the view's cube was found and decoded.
    pub fn cube_loaded(&self) -> bool {
        !self.place.faces.any_empty()
    }

    /// The place animations of the view.
    pub fn slots(&self) -> &Slots {
        &self.slots
    }

    /// The frame of the first shown place-animation slot with this id, any
    /// kind (the 2004 program's lookups @ 0x0044bf1e, 0x0044cc14).
    fn shown_slot_frame(&self, id: i32) -> Option<i32> {
        self.slots
            .slots
            .iter()
            .find(|s| s.id == id && s.shown)
            .map(|s| s.frame)
    }

    /// Seeds `rand` (the original seeds it with the clock).
    pub fn seed(&mut self, seed: u32) {
        self.rand = Rand::new(seed);
    }

    /// The x87 control word the game's float code runs under (the
    /// process's, 0x027f, until the first warp frame leaves 0x0e7f).
    pub fn set_fpu(&mut self, fpu: Fpu) {
        self.camera.fpu = fpu;
        self.renderer.fpu = fpu;
        if let Some(s) = self.script.as_mut() {
            s.set_fpu(fpu);
        }
    }

    /// The world (`MONDE`) whose folders the views' cubes come from.
    pub fn set_world(&mut self, world: i32) {
        self.world = world;
        if let Some(s) = self.script.as_mut() {
            s.a3.world = world;
        }
    }

    /// A click on the centre zone as the warp frame handles it (the zone
    /// click and the move's set-up), without drawing (tests): (target view,
    /// turning, move pending).
    #[doc(hidden)]
    pub fn click_centre_now(&mut self) -> (Option<u32>, bool, bool) {
        self.click();
        self.centre = self.pick_centre();
        self.zone_click();
        self.click = false;
        if let Some(s) = self.script.as_mut() {
            s.click = false;
        }
        (
            self.moving.next,
            self.moving.turn.is_some(),
            self.moving.pending,
        )
    }

    /// One 25 Hz tick of a move's turn (tests): whether it goes on.
    #[doc(hidden)]
    pub fn turn_tick(&mut self) -> bool {
        let (w, h) = (self.width as u32, self.height as u32);
        let Some(turn) = self.moving.turn.as_mut() else {
            return false;
        };
        self.camera.set_fov(warp_fov(self.camera.fpu), w, h);
        let going = turn.step(&mut self.camera, &mut self.zoom, (w, h)).going;
        if !going {
            self.moving.turn = None;
            self.moving.pending = self.moving.next.is_some();
        }
        going
    }

    /// The camera put back as the warp's initialisation leaves it (the
    /// emulation goldens restore it before each view entry), keeping the
    /// control word.
    #[doc(hidden)]
    pub fn reset_camera(&mut self) {
        let fpu = self.camera.fpu;
        self.camera = Camera::new(Fpu::Double, self.width as u32, self.height as u32);
        self.camera.fpu = fpu;
    }

    /// The move's turn, if one runs (tests).
    #[doc(hidden)]
    pub fn turn_state(&self) -> Option<&Turn> {
        self.moving.turn.as_ref()
    }

    /// The arrival angles of the move set up (radians).
    #[doc(hidden)]
    pub fn move_arrival(&self) -> (f32, f32) {
        self.moving.arrival
    }

    /// The zone of the current view under screen point (sx, sy).
    pub fn pick_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let view = self.place.wam.view(self.place.view?)?;
        let d = self.camera.ray(sx, sy).map(f64::from);
        self.pick_zone(&view.zones, d)
    }

    /// The first zone of `zones` containing direction `d`. The 2004
    /// program's pick (atlantis4-cd-en-3022848 FUN_0046a4a0) takes only a
    /// zone whose type is below 1000: a disabled zone (type + 88888,
    /// `DISABLEZONE`) is passed over, and what lies behind it is clicked.
    /// Atlantis III's (@ 0x00463310) has no such test.
    fn pick_zone(&self, zones: &[wam::Zone], d: [f64; 3]) -> Option<usize> {
        if self.files.is_evolution_2004() {
            return zones.iter().position(|z| z.kind < 1000 && z.contains(d));
        }
        wam::pick(zones, d)
    }

    /// The `defnames.con` names.
    pub fn names(&self) -> &DefNames {
        &self.names
    }

    /// The script, mutable (tests and the developers' tools).
    #[doc(hidden)]
    pub fn script_mut(&mut self) -> Option<&mut Script> {
        self.script.as_deref_mut()
    }

    /// Turns the camera to the aim of the first zone of the current view
    /// that `pred` accepts (as the player turning to it); whether it is
    /// then under the centre.
    #[doc(hidden)]
    pub fn aim_at_zone(&mut self, pred: impl Fn(&wam::Zone) -> bool) -> bool {
        let Some((i, z)) = self
            .place
            .view
            .and_then(|v| self.place.wam.view(v))
            .and_then(|v| v.zones.iter().enumerate().find(|(_, z)| pred(z)))
            .map(|(i, z)| (i, z.clone()))
        else {
            return false;
        };
        let (yaw, pitch) = zone_aim_a3(self.camera.fpu, &z.points);
        self.aim_camera(yaw, pitch);
        self.look.stop();
        self.centre = self.pick_centre();
        self.centre == Some(i)
    }

    /// Points the camera at (yaw, pitch) (radians, the read-back angles'
    /// convention) for the tests' aims: with the 2004 ship's node in the
    /// way (its pitching on, or the camera still its child), by the turns
    /// the look makes (FUN_00444920 about the ship's Y, FUN_004449e0 about
    /// the camera's X), so the next look pass keeps them; else
    /// [`Camera::enter`].
    fn aim_camera(&mut self, yaw: f32, pitch: f32) {
        if !self.ship.engaged() {
            self.camera.enter(yaw, pitch);
            return;
        }
        for _ in 0..4 {
            let (y0, p0) = self.camera.angles();
            self.ship.pitch(&mut self.camera, p0);
            self.ship.yaw(&mut self.camera, y0 - yaw);
            self.ship.pitch(&mut self.camera, -pitch);
        }
    }

    /// [`Game::aim_at_zone`], then, when the zone's aim point is not under
    /// the centre (a concave zone, one in front of it, the ship's node
    /// turning the camera), the first orientation in 1° steps whose
    /// centre picks it (tests: a player turning until the cursor shows
    /// the zone).
    #[doc(hidden)]
    pub fn aim_at_zone_scan(&mut self, pred: impl Fn(&wam::Zone) -> bool) -> bool {
        if self.aim_at_zone(&pred) {
            return true;
        }
        let Some(i) = self
            .place
            .view
            .and_then(|v| self.place.wam.view(v))
            .and_then(|v| v.zones.iter().position(&pred))
        else {
            return false;
        };
        let fpu = self.camera.fpu;
        for pitch in (-120..=120).map(|p: i32| if p % 2 == 0 { p / 2 } else { -(p + 1) / 2 }) {
            for yaw in 0..360 {
                self.aim_camera(
                    atlantis2_engine::script::a3::deg_to_rad_a3(fpu, yaw),
                    atlantis2_engine::script::a3::deg_to_rad_a3(fpu, pitch),
                );
                if self.pick_centre() == Some(i) {
                    self.look.stop();
                    self.centre = Some(i);
                    return true;
                }
            }
        }
        false
    }

    /// The face pixel under `c`'s screen centre: *Atlantis III*'s
    /// (@ 0x0043a1a0, 512-pixel faces), or the 2004 program's
    /// (atlantis4-cd-en-3022848 FUN_0043b810, its 768-pixel faces' cameras:
    /// a pixel past 511 was out of every face, the sprites there could not
    /// be clicked).
    fn centre_texel(&self, c: &Camera) -> Option<(usize, i32, i32)> {
        if self.files.is_evolution_2004() {
            c.texel_face(c.cx, c.cy, face_size(&self.files) as u32)
        } else {
            c.texel_a3(c.cx, c.cy)
        }
    }

    /// The place sprite under the screen centre (the sprite pass's hit
    /// test @ 0x00439920): its entity id and click kind.
    pub fn sprite_under_centre(&self) -> Option<(i32, i32)> {
        let (face, u, v) = self.centre_texel(&self.camera)?;
        let (k, _) = self.slots.hit(face, u, v)?;
        let s = &self.slots.slots[k];
        Some((s.id, s.click))
    }

    /// Turns the camera (1° steps from the view's entry, as the player
    /// would) until the shown place sprite of entity `id` of kind `kind`
    /// (1 a character, 2 an object) is under the centre, then clicks:
    /// false when no orientation shows it there.
    #[doc(hidden)]
    pub fn click_sprite(&mut self, id: i32, kind: i32) -> bool {
        let fpu = self.camera.fpu;
        let mut found = None;
        'search: for pitch in
            (-120..=120).map(|p: i32| if p % 2 == 0 { p / 2 } else { -(p + 1) / 2 })
        {
            for yaw in 0..360 {
                let mut c = self.camera.clone();
                c.enter(
                    atlantis2_engine::script::a3::deg_to_rad_a3(fpu, yaw),
                    atlantis2_engine::script::a3::deg_to_rad_a3(fpu, pitch),
                );
                let hit = self
                    .centre_texel(&c)
                    .and_then(|(f, u, v)| self.slots.hit(f, u, v))
                    .map(|(k, _)| &self.slots.slots[k])
                    .filter(|s| s.id == id && s.kind == kind);
                if hit.is_some() {
                    found = Some(c);
                    break 'search;
                }
            }
        }
        let Some(c) = found else { return false };
        if self.ship.engaged() {
            let (yaw, pitch) = c.angles();
            self.aim_camera(yaw, pitch);
        } else {
            self.camera = c;
        }
        self.look.stop();
        self.centre = self.pick_centre();
        self.click();
        // The click is on that sprite (the hit record of the click's
        // frame), even if its play moves before the frame is drawn.
        self.sprite_hit = self.sprite_under_centre();
        true
    }

    /// Ends the video playing (a cinematic or a travel video) as its last
    /// frame would.
    #[doc(hidden)]
    pub fn finish_video(&mut self) {
        self.end_video();
    }

    /// Shows an object or a character as the scripts do, without a script
    /// line (tests: a puzzle's result).
    #[doc(hidden)]
    pub fn show_entity(&mut self, kind: i32, name: &str) {
        self.entity_unlogged(kind, name, true);
    }

    /// Hides an entity without the script's log (tests' puzzle results).
    pub fn hide_entity(&mut self, kind: i32, name: &str) {
        self.entity_unlogged(kind, name, false);
    }

    fn entity_unlogged(&mut self, kind: i32, name: &str, show: bool) {
        let key = match (kind == 1, show) {
            (true, true) => "SHOWPERSO",
            (true, false) => "HIDEPERSO",
            (false, true) => "SHOWOBJET",
            (false, false) => "HIDEOBJET",
        };
        let log = self.script.as_mut().and_then(|s| s.set_log.take());
        self.run_command(&format!("({key}={name})"));
        if let Some(s) = self.script.as_mut() {
            s.set_log = log;
        }
    }

    /// The quick save `n` written now (@ 0x0044c6d0), as `SAVE=n` does
    /// (tests: a story segment's checkpoint); its name.
    pub fn quick_save_now(&mut self, n: i32) -> String {
        let name = atlantis3_data::save::quick_save_name(self.player, n);
        if let Some(s) = self.script.take() {
            let data = self.save_text(&s);
            self.script = Some(s);
            self.store_save(&name, data);
        }
        name
    }

    /// `CtrlScenarIN` (@ 0x0044a2f0) now (tests' puzzle results).
    pub fn ctrl_scenar_in(&mut self) {
        self.with_script(|s, h| {
            s.ctrl_scenar_in(h);
        });
    }

    /// Writes a script variable by name (tests' puzzle results).
    pub fn set_var(&mut self, name: &str, v: i32) {
        if let Some(s) = self.script.as_mut() {
            if let Ok(k) = s
                .names
                .id(atlantis2_data::defnames::VARIABLES, name.as_bytes())
            {
                s.vars[k] = v;
            }
        }
    }
}

/// The script's view of a parsed save.
fn load_data(g: &atlantis3_data::save::SaveGame) -> atlantis2_engine::script::a3::LoadData {
    atlantis2_engine::script::a3::LoadData {
        current_cd: g.current_cd,
        wam: String::from_utf8_lossy(&g.wam).into_owned(),
        monde: g.monde,
        vue: g.vue,
        chapter: g.chapitre,
        flags: g.flags.clone(),
        objects: g.objects.clone(),
        subjects: g
            .dialogs
            .iter()
            .map(|p| {
                (
                    p.perso,
                    p.subjects
                        .iter()
                        .map(|s| (s.etat, s.id, s.nb_sprite))
                        .collect(),
                )
            })
            .collect(),
        camera: g.camera(),
    }
}

/// The camera's orientation as the save's `Quaternion0..3` (x, y, z, w):
/// the yaw about Y, then the pitch about X [INFERRED: the original's
/// quaternion @ 0x0077b678 is written by camera code not yet read; the
/// port keeps its own convention, read back by [`quaternion_angles`]].
pub fn angles_quaternion(yaw: f32, pitch: f32) -> [f32; 4] {
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    [cy * sp, sy * cp, -sy * sp, cy * cp]
}

/// The angles of [`angles_quaternion`].
pub fn quaternion_angles(q: [f32; 4]) -> (f32, f32) {
    let [x, y, z, w] = q;
    let yaw = (2.0 * (w * y + z * x)).atan2(1.0 - 2.0 * (x * x + y * y));
    let pitch = (2.0 * (w * x - y * z)).clamp(-1.0, 1.0).asin();
    (yaw, pitch)
}

/// `SetFov(deg)` (@ 0x004409f0): f32((f32 π · deg) · 1/180), the 1/180 a
/// double (`fmul qword [0x007004b0]`).
pub fn dialog_fov(fpu: Fpu, deg: f32) -> f32 {
    let pi = f64::from(f32::from_bits(0x4049_0fdb));
    fpu.f32(fpu.mul(fpu.mul(pi, f64::from(deg)), 1.0 / 180.0))
}

/// The six faces of a cube file (Hnm_Framer: `IX` frames in video mode;
/// frames → faces 1, 3, 0, 4, 5, 2 @ 0x00430745).
/// The faces of a view whose cube file is missing, as the loader
/// (@ 0x0042fd30) leaves them when its exists test (@ 0x004191e0) fails:
/// each face filled with its debug colour (0x004e8e90: x8r8g8b8
/// 0xff000080, 0xff800000, 0xff000040, 0xff008000, 0xff400040,
/// 0xff004000 for faces 0..5), then six `<2 letters><ft|bk|up|dn|rt|lf>
/// <rest>.tga` faces tried in the same folder (@ 0x00418e70, none in the
/// game: no `warp\` TGA exists), with no log line. It happens once in a
/// game: chapter 0's boot state (`CFuner.wam` view 4 with world 1, at
/// start-up) asks for `warp\Warp512\hoggar\cf0004.hnm`, which is in
/// `ldm\`; the boot state is never drawn.
/// The cube faces' size: 512 (*Atlantis III*), 768 (*Atlantis
/// Evolution*'s 2004 program: every `warp\*.jp6` of its CD).
pub(crate) fn face_size(files: &A3Files) -> usize {
    if files.is_evolution_2004() {
        768
    } else {
        atlantis2_engine::warp::FACE_SIZE
    }
}

/// The six faces of a 2004 panorama (`jp6`,
/// `atlantis3_data::evolution2004_jp6`) in the display's format `depth`:
/// each face's JPEG decoded to r8g8b8 (the loader @ 0x0042d8b0 decodes
/// into a surface of format 0x94), then copied into the face in the
/// display's format by @ 0x004b5120 → 0x004b5080 → 0x004b3bb0, the same
/// instructions as *Atlantis III*'s surface copy (atlantis3-gog-fr-3473408
/// @ 0x004ecc40 → 0x004ecba0 → 0x004eb6d0): x8r8g8b8 as it is, RGB565 with
/// each channel truncated as its 32 → 16 path does ([`crate::menu`]'s
/// conversion) [the 24-bit source branch of that copy is not checked
/// separately].
pub(crate) fn faces_of_jp6(data: &[u8], depth: Depth) -> Result<Faces, String> {
    use atlantis3_data::evolution2004_jp6::Jp6;
    let jp6 = Jp6::parse(data).map_err(|e| format!("{e:?}"))?;
    let mut rgb: [Vec<u32>; 6] = Default::default();
    for (slot, face) in jp6.faces.iter().enumerate() {
        let jpeg = face.jpeg().ok_or("a face without JPG")?;
        let img = atlantis4_data::jpeg::decode(jpeg).map_err(|e| format!("{e:?}"))?;
        let n = img.channels as usize;
        if n < 3 || img.width != u32::from(jp6.width) || img.height != u32::from(jp6.height) {
            return Err(format!("face {slot}: {}x{}x{n}", img.width, img.height));
        }
        rgb[slot] = img
            .pixels
            .chunks(n)
            .map(|c| 0xff00_0000 | u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]))
            .collect();
    }
    Ok(match depth {
        Depth::Xrgb8888 => {
            Faces::Xrgb8888(rgb.map(|f| f.into_iter().map(|c| c & 0x00ff_ffff).collect()))
        }
        Depth::Rgb565 => {
            Faces::Rgb565(rgb.map(|f| f.into_iter().map(<u16 as PagePixel>::from_argb).collect()))
        }
    })
}

fn missing_cube(files: &A3Files, dir: &str, name: &str, depth: Depth) -> Faces {
    const DEBUG: [u32; 6] = [
        0xff00_0080,
        0xff80_0000,
        0xff00_0040,
        0xff00_8000,
        0xff40_0040,
        0xff00_4000,
    ];
    let stem = name.split_once('.').map_or(name, |(s, _)| s);
    let cut = stem.len().min(2);
    for side in ["ft", "bk", "up", "dn", "rt", "lf"] {
        let tga = format!("{dir}/{}{side}{}.tga", &stem[..cut], &stem[cut..]);
        if files.size(&tga).is_some() {
            log::warn!("{tga}: the cube's TGA faces are not ported");
        }
    }
    log::debug!("{dir}/{name}: not found (debug colours)");
    let n = face_size(files);
    match depth {
        Depth::Rgb565 => {
            Faces::Rgb565(DEBUG.map(|c| vec![<u16 as PagePixel>::from_argb(c); n * n]))
        }
        Depth::Xrgb8888 => Faces::Xrgb8888(DEBUG.map(|c| vec![c; n * n])),
    }
}

/// The faces of a cube file in the display's format `depth`.
fn faces_of(hnm: &[u8], depth: Depth) -> Result<Faces, atlantis_codecs::DecodeError> {
    Ok(match depth {
        Depth::Rgb565 => Faces::Rgb565(faces_from_hnm_px(hnm)?),
        Depth::Xrgb8888 => Faces::Xrgb8888(faces_from_hnm_px(hnm)?),
    })
}

pub fn faces_from_hnm(hnm: &[u8]) -> Result<[Vec<u16>; 6], atlantis_codecs::DecodeError> {
    faces_from_hnm_px(hnm)
}

/// The six faces of a cube file in the display's pixel format: `u16`
/// RGB565, or `u32` x8r8g8b8 on a 32-bit display (the warp init makes the
/// faces in the display's format, `CHnmStream::Open` gets its bits
/// @ 0x0040efc0 and the decoder writes them through its 32-bit colour
/// writer @ 0x006a349d).
pub fn faces_from_hnm_px<P: atlantis_codecs::HnmPixel>(
    hnm: &[u8],
) -> Result<[Vec<P>; 6], atlantis_codecs::DecodeError> {
    use atlantis_codecs::{DecodeError, HnmVideo, SoundRule};
    let mut video: HnmVideo<&[u8], P> = HnmVideo::open(hnm, Vec::new(), SoundRule::Flags)?;
    if video.width() != 512 || video.height() != 512 {
        return Err(DecodeError::InvalidFileHeader);
    }
    let mut faces: [Vec<P>; 6] = Default::default();
    for &face in &FRAME_TO_FACE {
        let frame = video.next_frame().ok_or(DecodeError::NoVideo)??;
        faces[face] = frame.to_vec();
    }
    Ok(faces)
}

/// A video frame in a black W x ftol(W · 0.75) surface at y = (that height
/// − h) / 2 (@ 0x004211aa..0x00421205), the surface stretched to the
/// screen (DirectDraw's `Blt`, the driver's scaler; here the nearest
/// pixel).
pub fn stretch_video<P: Copy + Default>(
    frame: &[P],
    w: usize,
    h: usize,
    out: &mut [P],
    sw: usize,
    sh: usize,
) {
    let surf_h = (w as f32 * 0.75) as usize;
    let top = (surf_h as i64 - h as i64) / 2;
    for y in 0..sh {
        let sy = (y * surf_h / sh) as i64 - top;
        let row = &mut out[y * sw..(y + 1) * sw];
        if sy < 0 || sy >= h as i64 {
            row.fill(P::default());
            continue;
        }
        let src = &frame[sy as usize * w..(sy as usize + 1) * w];
        for (x, px) in row.iter_mut().enumerate() {
            *px = src[x * w / sw];
        }
    }
}

/// A video frame to the screen: the move's transition sprites over a
/// travel video first (@ 0x00421fe8, in the video's space), then the
/// stretch ([`stretch_video`]).
#[allow(clippy::too_many_arguments)]
fn video_frame<P: atlantis3_data::spr::Pixel + Default>(
    frame: &[P],
    w: usize,
    h: usize,
    spf: &[Bank],
    shown: u32,
    out: &mut [P],
    sw: usize,
    sh: usize,
) {
    if spf.is_empty() {
        stretch_video(frame, w, h, out, sw, sh);
    } else {
        let mut f = frame.to_vec();
        crate::travel::draw_transition_sprites(&mut f, w, h, spf, shown);
        stretch_video(&f, w, h, out, sw, sh);
    }
}

impl Host for Game {
    fn read_chapter(&mut self, chapter: i32) -> Option<Vec<u8>> {
        self.files.read(&format!("scenar/chapi{chapter:03}.con"))
    }

    fn load_wam(&mut self, name: &str) -> bool {
        let Some(data) = self.files.read(&format!("wam/{name}")) else {
            log::error!("Can't load WAM {name}");
            return false;
        };
        match Wam::parse(&data) {
            Ok(mut w) => {
                w.apply_defnames(&self.names);
                let coord_name = Coord::file_name(name);
                self.coord = self
                    .files
                    .read(&format!("scenar/{coord_name}"))
                    .and_then(|d| Coord::parse(&d).ok())
                    .unwrap_or_default();
                self.place = Place {
                    wam: w,
                    name: name.to_string(),
                    view: None,
                    faces: Default::default(),
                    cube: String::new(),
                };
                // The 2004 program's `CHANGEWAM` (FUN_00441a50 @ 0x00441bcd
                // → FUN_00422920): the zone table cleared.
                self.inv2004.zone_table.clear();
                // The Land of the Dead's map banks (@ 0x004c372b), the
                // jewel case's (@ 0x004c367e).
                if name.eq_ignore_ascii_case("ldmorts.wam") {
                    self.carte_reload_banks();
                }
                // The scarab case's (@ 0x004c3730, @ 0x004c3785).
                if name.eq_ignore_ascii_case("ldmorts.wam")
                    || name.eq_ignore_ascii_case("cfuner.wam")
                {
                    self.scarab_reload_banks();
                }
                if name.eq_ignore_ascii_case("jardin.wam") {
                    self.ecrin_reload_banks();
                }
                // The game boy's (@ 0x004c34e0 → @ 0x0041fd80).
                if name.eq_ignore_ascii_case("tourmagi.wam") {
                    self.gboy_reload_banks();
                }
                // Every WAM's: the skull's and the remote's (@ 0x004c3794,
                // @ 0x004c3799). Not the 2004 program's: neither
                // `GrandCrane` nor `Telecommande.spr` is in
                // atlantis4-cd-en-3022848, and its CDs have neither file.
                if !self.files.is_evolution_2004() {
                    self.crane_reload_banks();
                    self.tele_reload_banks();
                }
                true
            }
            Err(e) => {
                log::error!("{name}: {e:?}");
                false
            }
        }
    }

    fn has_view(&mut self, view: i32) -> bool {
        u32::try_from(view)
            .ok()
            .and_then(|v| self.place.wam.view(v))
            .is_some()
    }

    fn enter_view(&mut self, view: i32, yaw: f32, pitch: f32) {
        Game::enter_view(self, view as u32, yaw, pitch);
    }

    fn enter_view_with_script(&mut self, view: i32, yaw: f32, pitch: f32, script: &mut Script) {
        // The slots' loader reads the show table (@ 0x004388d9..0x0043892e)
        // the script's commands wrote before the `VUE`.
        Game::enter_view_shown(self, view as u32, yaw, pitch, script.shown.clone());
        self.view_hook(script);
    }

    /// `ANGLEWARPXNOW` / `ANGLEWARPYNOW` (*Atlantis II*'s FUN_0045ad40 /
    /// FUN_0045ada0, the same camera code): the yaw set about the root's
    /// Y (the pitch dropped), or a pitch from the current orientation.
    fn turn_now(&mut self, yaw: bool, angle: f32) {
        // @ 0x00440820 / @ 0x00440880 return at once under the camera lock
        // (0x0077b8ac).
        if !self.puzzles.cam_lock {
            if yaw && self.files.is_evolution_2004() && self.ship.engaged() {
                // The 2004 FUN_00444a40: relative to the ship while the
                // pitching is on.
                self.ship.set_yaw(&mut self.camera, angle);
            } else if yaw {
                self.camera.set_yaw(angle);
            } else if self.files.is_evolution_2004() && self.ship.engaged() {
                // FUN_00444b00 with the camera node under the ship.
                self.ship.set_pitch(&mut self.camera, angle);
            } else {
                self.camera.pitch_from_here(angle);
            }
        }
        self.look.stop();
        self.centre = self.pick_centre();
    }

    fn dial_2004(&mut self, line: &[u8]) {
        Game::dial_2004(self, line);
    }

    fn player_name_2004(&mut self, name: &str) -> Option<i32> {
        Game::player_name_2004(self, name)
    }

    fn perso_frame_2004(&mut self, id: i32) -> i32 {
        // @ 0x0044cc14..0x0044cc4a: slot −4 (id) and +0x28 (shown), any
        // kind; the frame +0x08 (table 0x006ea3b4, 0x4a0 bytes a slot).
        self.shown_slot_frame(id).unwrap_or(0)
    }

    /// The `NUMFRAMEPERSO` / `NUMFRAMEOBJET` conditions of the 2004
    /// program's `CondValue` (atlantis4-cd-en-3022848
    /// @ 0x0044be70..0x0044bf77): the frame (+0x08) of the first slot of
    /// the table 0x006ea3b4 (count 0x006ffc1c) whose id (−4) is NAME's and
    /// that is shown (+0x28 = 1), any kind; none → the script's −1 (a
    /// character) or 0 (an object). Without it every `numframeperso<…`
    /// held and every `numframeperso>…` failed (the spaceport guards'
    /// captures on arrival, issue #9). *Atlantis III*'s scripts have no
    /// such condition: its program keeps the default.
    fn anim_frame(&mut self, id: i32) -> Option<i32> {
        if !self.files.is_evolution_2004() {
            return None;
        }
        self.shown_slot_frame(id)
    }

    fn play_voice_2004(&mut self, values: [i32; 5]) {
        let [d, l, r, g, b] = values;
        self.play_voice_c(d, l, r, g, b);
    }

    fn tangage_warp_2004(&mut self, v: i32, n: [i32; 6]) {
        if v == 0 {
            self.ship.stop();
            return;
        }
        // @ 0x004503f3: (n1, n2, n3) as floats (FILD), normalised
        // (FUN_004539b0), then FUN_00445450(axis, n4, n5, n6).
        let fpu = self.camera.fpu;
        let axis = crate::tangage::normalize_axis(fpu, [n[0] as f32, n[1] as f32, n[2] as f32]);
        self.ship.set(fpu, axis, n[3], n[4], n[5]);
    }

    fn quick_save(&mut self, n: i32, script: &Script) {
        let name = atlantis3_data::save::quick_save_name(self.player, n);
        let data = self.save_text(script);
        self.store_save(&name, data);
    }

    fn quick_load(&mut self, n: i32, script: &mut Script) {
        let name = atlantis3_data::save::quick_save_name(self.player, n);
        match self.read_save(&name) {
            Some(d) => {
                let save = atlantis3_data::save::SaveGame::parse(&d);
                let data = load_data(&save);
                // The puzzles' one-shot rebuilds (@ 0x00459e70).
                self.puzzles.after_load();
                script.load_a3(self, &data);
                self.after_load_hook_with(script);
            }
            None => log::warn!("Load: {name} not found"),
        }
    }

    /// `INITRECALAGE` (@ 0x0044922d): the move's turn set-up (@ 0x004410b0)
    /// toward the script's angles, without a view to go to.
    fn init_recalage(&mut self, yaw: f32, pitch: f32) -> bool {
        self.moving.next = None;
        self.start_turn(yaw, pitch)
    }

    /// The turn of a move or a re-alignment runs (@ 0x00756080).
    fn recalage_running(&self) -> bool {
        self.moving.turn.is_some()
    }

    fn set_camera_quaternion(&mut self, q: [f32; 4]) {
        // 0x00441040 writes the save's quaternion too.
        self.saved_quaternion = q;
        let (yaw, pitch) = quaternion_angles(q);
        self.camera.enter(yaw, pitch);
        self.look.stop();
    }

    fn anim(&mut self, op: AnimOp) {
        match op {
            AnimOp::Show { kind, id, number } => self.slot_show(id, kind, number),
            AnimOp::Hide { kind, id } => self.slot_hide(id, kind),
            AnimOp::Play { kind, id, number } => {
                self.tr_entity(kind, id, |e| format!("anim {e} {number} {kind} 2"));
                self.slots.play(id, kind, number);
            }
            AnimOp::GotoFrame { kind: 1, id, frame } if self.slots.evolution => {
                self.slots.goto_frame_perso_2004(id, frame, self.now);
            }
            AnimOp::GotoFrame { id, frame, .. } => self.slots.goto_frame(id, frame),
            AnimOp::TheFrame { id, on, .. } => self.slots.set_animated(id, on),
            AnimOp::Continue { id, .. } => self.slots.continue_anim(id),
            AnimOp::Stop { id, number } => self.slots.stop_anim(id, number),
            // `ADDFRAMEPERSO` / `ADDFRAMEOBJET` (@ 0x00449ba6 / 0x00449bfa):
            // the frame-list add of that id, whatever the section.
            AnimOp::AddFrame { id, frames, .. } => {
                self.add_frame(id, frames);
            }
            // `SUPFRAMEPERSO` / `SUPFRAMEOBJET` (@ 0x00449c4d / 0x00449ca1).
            AnimOp::SubFrame { id, frame, .. } => {
                self.sub_frame(id, frame);
            }
            _ => self.not_ported("the animation command ChangeAnimGotoPerso"),
        }
    }

    fn anim_cut(&mut self, kind: i32, id: i32, number: i32) {
        self.tr_entity(kind, id, |e| format!("anim {e} {number} {kind} 1"));
    }

    fn scenar_in_called(&mut self) {
        self.tr(|| "scan".into());
    }

    /// `PLAYVOICE=d,l,r,g,b` (@ 0x0040da70).
    fn play_voice(&mut self, values: [i32; 5]) {
        let [d, l, r, g, b] = values;
        self.play_voice_c(d, l, r, g, b);
    }

    fn wam_commands(&mut self, wam: &str, flags: &[i32]) -> Vec<String> {
        crate::wam_setup::commands(wam, flags)
    }

    fn play_cinema_2004(&mut self, line: &[u8]) -> bool {
        self.cinema_2004(line)
    }

    fn play_cinema(&mut self, n: i32, fps: i32) -> bool {
        // `CINEMA` clears the double-click byte (@ 0x00448322).
        self.double_click = false;
        let world = self.world;
        let folder = WORLDS.get(world as usize).copied().unwrap_or("");
        let (video, subtitles) = atlantis3_data::cine_txt::cinema_names(n as u32);
        if self.stub_cinemas {
            self.tr(|| format!("cinema {}", video.to_ascii_lowercase()));
            return true;
        }
        // The cue file decides the folder (@ 0x00420f3c..0x00421089).
        let localised = self.files.size(&format!("hnm/{subtitles}")).is_some();
        let lang = self.startup.voice_language();
        let hnm = crate::travel::hnm_folder(self.startup.config.warp_res);
        let path = if localised {
            format!("loc/hnm/{hnm}/{lang}/{folder}/{video}")
        } else {
            format!("hnm/{hnm}/{folder}/{video}")
        };
        let back = self.mode;
        let started = self.start_video(&path, fps.max(0) as u32, false, back, Vec::new());
        if started {
            // `AtlHnm_start`, once CryoMovie opened the film: both music
            // slots stopped before its playback (@ 0x0042121b:
            // 0x00433d30(0)); the track's name is kept for its restart at
            // the film's end (@ 0x004220cf → 0x00433d00).
            self.audio.stop(CHANNEL_MUSIC);
            // The cue file and the caption file (`AtlHnm_Start`
            // @ 0x00420f68, @ 0x00420faf).
            let cues = self
                .files
                .read(&format!("hnm/{subtitles}"))
                .map(|d| atlantis3_data::cine_txt::CueFile::parse(&d).cues)
                .unwrap_or_default();
            let text_lang = self.startup.text_language();
            let caption = self
                .files
                .read(&format!("loc/text/{text_lang}/{subtitles}"))
                .and_then(|d| atlantis3_data::cine_txt::Caption::parse(&d))
                .map(crate::caption::CaptionFade::new);
            if let Some(v) = self.video.as_mut() {
                v.cues = cues.into_iter().map(|c| (c, false, false)).collect();
                v.caption = caption;
            }
        }
        started
    }

    /// `STARTMUSIK=n` (@ 0x0044c3b0): `music\<world>\Muzik0<n>.apc`,
    /// looped, unless it plays already. The original cross-fades two
    /// slots by ±5 a 15 Hz tick; here the new track starts at once.
    fn start_music(&mut self, list: &str) -> bool {
        let n = list
            .split([' ', '\t', ',', ';', '(', ')'])
            .find(|w| !w.is_empty())
            .unwrap_or("");
        let world = self.world;
        let folder = WORLDS.get(world as usize).copied().unwrap_or("");
        let path = format!("music/{folder}/Muzik0{n}.apc");
        if self.music.as_deref() == Some(path.as_str()) && self.audio.is_playing(CHANNEL_MUSIC) {
            return false;
        }
        // The last track that started (0x00759328, written only on
        // 0x00433930's success path @ 0x00433ca0..0x00433ca5): a missing
        // file leaves it, and the film's end (0x00433d00) restarts it.
        if self.play_music(&path) {
            self.music = Some(path);
        }
        false
    }

    /// `STOPMUSIK` (@ 0x004491eb): the music faded out (here stopped); the
    /// last track's name is kept (0x0044c610 → 0x00433d30(1) only sets the
    /// slots' fade flags).
    fn stop_music(&mut self) {
        self.audio.stop(CHANNEL_MUSIC);
    }

    /// `PLAYSOUND=n` (@ 0x00448eb9): `sfx\soundNNN.apc` loaded as an
    /// effect (`LoadSfx(name, 0, 1)` @ 0x004329e0), then played
    /// (@ 0x00433140) whatever the load gave.
    fn new_sound(&mut self, apc: &str) {
        let name = format!("sfx\\{apc}");
        self.sfx_load(&name, 0, 1);
        self.sfx_play(&name);
    }

    /// `EXIT=1` (@ 0x00449cc4): the credits page (loop mode 6, page 9).
    fn exit_credits(&mut self) {
        self.start_credits();
    }

    /// The 2004 program's `CREDITS=` (atlantis4-cd-en-3022848
    /// @ 0x004504d5..0x004504e6): loop mode 7 and the credits page
    /// (FUN_0045cc20, page 9 `i_credit`).
    fn credits(&mut self) {
        self.start_credits();
    }

    fn dial_start_a3(&mut self, n: i32, voixoff: bool) -> DialStart {
        self.start_dialog(n, voixoff);
        DialStart::Started
    }

    /// `MONDE=n` (@ 0x0044bb30): the dialogs freed and loaded again for
    /// the world (`Dial_Free`, `Dial_Init`).
    fn start_music_2004(&mut self, value: &str) {
        self.with_music_2004(|m, b| m.start_musik_value(b, value));
    }

    fn stop_music_2004(&mut self, value: &str) {
        self.with_music_2004(|m, b| m.stop_musik_value(b, value));
    }

    fn fade_music_2004(&mut self, value: &str) {
        self.with_music_2004(|m, b| m.fade_musik_value(b, value));
    }

    /// The 2004 program's `CHANGECD=n` (@ 0x0045091a..0x00450920): the
    /// disc folder switched (`Menu_TestChangeCD`), then the disc's banks
    /// (FUN_00452310, [`Game::disc_banks_2004`]).
    /// The CD's program's `CHANGECD=mask` (atlantis3-cd-fr-3379200
    /// @ 0x004497c9 → `Menu_TestChangeCD` @ 0x004578d0): `CurrentCD` :=
    /// the mask when it is not 0 (@ 0x00457903), the disc it asks for
    /// becomes the current one ([`atlantis3_data::discs::CdSource`]).
    fn change_cd_a3(&mut self, mask: i32) {
        log::info!("Menu_TestChangeCD : {mask}");
        if mask != 0 {
            self.current_cd = mask;
        }
        self.files.change_cd(mask);
    }

    fn change_cd_2004(&mut self, n: i32) {
        log::info!("Menu_TestChangeCD : {n}");
        match u32::try_from(n) {
            Ok(n) => self.files.set_disc(n),
            Err(_) => log::warn!("CHANGECD={n}: no such disc"),
        }
        self.disc_banks_2004(n);
    }

    fn play_sound_2004(&mut self, name: &str) {
        self.play_sound_2004_name(name);
    }

    fn followers_2004(&mut self, op: atlantis2_engine::script::FollowerOp, name: &str) {
        self.followers_op_2004(op, name);
    }

    fn puzzle_2004(&mut self, op: atlantis2_engine::script::PuzzleOp, name: &str) {
        self.puzzle_op_2004(op, name, None);
    }

    fn puzzle_2004_with_script(
        &mut self,
        op: atlantis2_engine::script::PuzzleOp,
        name: &str,
        script: &mut Script,
    ) {
        self.puzzle_op_2004(op, name, Some(script));
    }

    fn zone_by_name_2004(&mut self, name: &str, on: bool) {
        self.zone_toggle_2004(name, on);
    }

    fn disable_warp_2004(&mut self, disable: bool) {
        self.disable_warp_2004(disable);
    }

    fn spr_plein_ecran_open_2004(&self) -> bool {
        self.spr_plein_ecran.is_some()
    }

    fn spr_plein_ecran_2004(&mut self, name: Option<&str>) {
        // A bank open is closed first (FUN_00436970 @ 0x00450617 /
        // 0x00450750), then `spr\<name>` opened (FUN_00436790: a missing
        // file logs `AtlSpr_OpenBank : le fichier .. n'existe pas` and
        // leaves the name empty).
        self.spr_plein_ecran = None;
        let Some(name) = name else {
            return;
        };
        let path = format!("spr/{name}");
        match self
            .files
            .read(&path)
            .and_then(|d| Bank::parse(&d, self.screen.depth()).ok())
        {
            Some(b) => self.spr_plein_ecran = Some((name.to_string(), b)),
            None => log::warn!("AtlSpr_OpenBank : le fichier {path} n'existe pas"),
        }
    }

    fn view_turn_2004(&mut self, turn: bool) {
        self.view_no_turn_2004 = !turn;
    }

    fn change_click_kind_2004(&mut self, id: i32, kind: i32, click: i32) {
        // FUN_00466690: each slot of (id, kind): its state record's +0x18
        // (the WAM's, kept for the next view entries) and its own +0x18.
        for k in 0..self.slots.slots.len() {
            let s = &mut self.slots.slots[k];
            if s.id != id || s.kind != kind {
                continue;
            }
            s.click = click;
            s.state.click = click;
            let (e, r) = s.rec;
            if let Some(w) = self
                .place
                .wam
                .entities
                .get_mut(e)
                .and_then(|e| e.states.get_mut(r))
                .and_then(|w| w.get_mut(6))
            {
                *w = click as u32;
            }
        }
    }

    fn stop_sound_2004(&mut self, name: &str) {
        self.stop_sound_2004_name(name);
    }

    /// `MONDE=n` (@ 0x00449eab..0x00449ed8): both music slots stopped at
    /// once (`Sound_Stop(0)` 0x00433d30; the last track's name 0x00759328
    /// is kept) and the subtitle line cleared (0x0040e330), then the world's
    /// banks and dialogs (0x0044bb30, 0x0040cb00, 0x0040b9c0).
    fn set_monde(&mut self, monde: i32) -> bool {
        self.audio.stop(CHANNEL_MUSIC);
        self.subtitle = None;
        // Kept here too: the script is out of `self` while it runs.
        self.world = monde;
        self.load_dialogs(monde);
        true
    }
}

/// The cross's colour (@ 0x00440a56..0x00440aaf, ARGB): white, blue on a
/// type-1 zone, red on type 2, magenta on 3..999, and green over a place
/// sprite the player can click (@ 0x0076e928 ≠ 0), whatever the zone.
pub fn cross_colour(zone_kind: Option<i32>, sprite: bool) -> u32 {
    if sprite {
        return 0xff00_ff00;
    }
    match zone_kind {
        Some(1) => 0xff00_00ff,
        Some(2) => 0xffff_0000,
        Some(3..=999) => 0xffff_00ff,
        _ => 0xffff_ffff,
    }
}

/// The cursor's frame range in `spr\Interface.spr` (@ 0x00428060..0x004280f1;
/// start, end exclusive) for `kind` in `mode`: mode 0 (a zone, `kind` its
/// type) 1..13 on a move, 25..40 on 3 and above, else `current`; mode 1
/// (an object sprite, `kind` its state's click kind) 13..25 up to 2, else
/// 25..40; mode 2 (a character sprite) 25..40.
pub fn cursor_range(kind: i32, mode: i32, current: (i32, i32)) -> (i32, i32) {
    match mode {
        0 => match kind {
            1 | 2 => (1, 13),
            k if k >= 3 => (25, 40),
            _ => current,
        },
        1 if kind <= 2 => (13, 25),
        _ => (25, 40),
    }
}

/// The 2004 program's cursor frame range (FUN_00444cb0 → FUN_00429260 →
/// FUN_00429290 @ 0x00429290..0x004292e4; start, end exclusive) in its
/// own `spr\Interface.spr` (60,605 bytes; the CD's `interface_.SPR` is
/// *Atlantis III*'s bank, never named): mode 0 (a zone) 1..9 on a move
/// (types 1, 2), 10..22 on 3 and above, else `current`; mode 1 (an
/// object sprite) 10..22 whatever its click kind; mode 2 (a character
/// sprite) 23..28 for click kind 2, 10..22 for 4 and 6, else `current`.
/// Frames 1..8 are the move cursor, 10..21 the action cursor, 23..27 the
/// talk cursor, 29 the free pointer.
pub fn cursor_range_2004(kind: i32, mode: i32, current: (i32, i32)) -> (i32, i32) {
    match (mode, kind) {
        (0, 1 | 2) => (1, 9),
        (0, k) if k > 2 => (10, 22),
        (0, _) => current,
        (1, _) => (10, 22),
        (_, 2) => (23, 28),
        (_, 4 | 6) => (10, 22),
        _ => current,
    }
}

/// The free pointer's frame in `spr\Interface.spr`: #40 (@ 0x00427f80's
/// callers), the 2004 program's #29 (every `AtlInterfaceJeu_SetCurseur`
/// call of FUN_00429180 pushes 0x1d, e.g. @ 0x004286c2 at the inventory's
/// opening).
pub fn pointer_frame(evolution_2004: bool) -> usize {
    if evolution_2004 {
        29
    } else {
        40
    }
}

/// The intro's videos and their rates for a `Langue` value (@ 0x00459360,
/// exact compares): `usa` plays `intro_usa.hnm` instead of `intro.hnm`;
/// every language but `rus` plays that one at 15 frames a second, then
/// `ger`, `ita`, `cze` their `intro_<l>.hnm`, `gre` `intro_gre1.hnm` and
/// `intro_gre2.hnm`; `rus` plays `intro_rus1.hnm`, `intro_rus2.hnm` (at
/// 25) and `intro.hnm`. GOG.com's four languages (`fra`, `gbr`, `ger`,
/// `esp`) ship only `intro.hnm`.
pub fn intro_videos(langue: &[u8]) -> Vec<(&'static str, u32)> {
    let mut out = Vec::new();
    if langue != b"rus" {
        out.push((
            if langue == b"usa" {
                "intro_usa.hnm"
            } else {
                "intro.hnm"
            },
            15,
        ));
    }
    match langue {
        b"ger" => out.push(("intro_ger.hnm", 15)),
        b"ita" => out.push(("intro_ita.hnm", 15)),
        b"cze" => out.push(("intro_cze.hnm", 15)),
        b"gre" => out.extend([("intro_gre1.hnm", 15), ("intro_gre2.hnm", 15)]),
        b"rus" => out.extend([
            ("intro_rus1.hnm", 15),
            ("intro_rus2.hnm", 25),
            ("intro.hnm", 15),
        ]),
        _ => {}
    }
    out
}

/// The CD's program's intro (atlantis3-cd-fr-3379200 @ 0x00458c40):
/// `intro.hnm`, then `intro_ger.hnm` for `ger`, `intro_gre1.hnm` and
/// `intro_gre2.hnm` for `gre`, all at 15 frames a second.
pub fn intro_videos_cd(langue: &[u8]) -> Vec<(&'static str, u32)> {
    let mut out = vec![("intro.hnm", 15)];
    match langue {
        b"ger" => out.push(("intro_ger.hnm", 15)),
        b"gre" => out.extend([("intro_gre1.hnm", 15), ("intro_gre2.hnm", 15)]),
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The decoded sounds stay under the cache's bound: the music of
    /// several worlds decoded in turn (about 40 MB of samples a track)
    /// does not pile up.
    #[test]
    fn the_decoded_sounds_stay_bounded() {
        let Some(dir) = atlantis3_data::testing::install_dir() else {
            return;
        };
        let mut g = Game::new(atlantis3_data::A3Files::open_dir(&dir).unwrap().0).unwrap();
        let mut largest = 0;
        let mut decoded = 0;
        for w in ["hoggar", "bagdad", "paleo"] {
            for n in ["muzik04", "muzik05", "muzik06"] {
                if let Some((_, _, pcm)) = g.sound(&format!("music/{w}/{n}.APC")) {
                    largest = largest.max(pcm.len() * 2);
                    decoded += pcm.len() * 2;
                }
            }
        }
        let kept: usize = g
            .sounds
            .values()
            .flatten()
            .map(|(_, _, p)| p.len() * 2)
            .sum();
        assert!(decoded > SOUND_CACHE_BYTES, "{decoded}");
        assert!(kept <= SOUND_CACHE_BYTES + largest, "{kept}");
    }

    #[test]
    fn intro_videos_of_the_cd() {
        let names = |l: &[u8]| -> Vec<&str> { intro_videos_cd(l).iter().map(|v| v.0).collect() };
        for l in [&b"fra"[..], b"usa", b"rus", b"ita"] {
            assert_eq!(names(l), ["intro.hnm"], "{l:?}");
        }
        assert_eq!(names(b"ger"), ["intro.hnm", "intro_ger.hnm"]);
        assert_eq!(
            names(b"gre"),
            ["intro.hnm", "intro_gre1.hnm", "intro_gre2.hnm"]
        );
    }

    #[test]
    fn intro_videos_by_language() {
        let names = |l: &[u8]| -> Vec<&str> { intro_videos(l).iter().map(|v| v.0).collect() };
        for l in [&b"fra"[..], b"gbr", b"esp", b"", b"GER"] {
            assert_eq!(intro_videos(l), [("intro.hnm", 15)], "{l:?}");
        }
        assert_eq!(names(b"ger"), ["intro.hnm", "intro_ger.hnm"]);
        assert_eq!(names(b"usa"), ["intro_usa.hnm"]);
        assert_eq!(
            names(b"gre"),
            ["intro.hnm", "intro_gre1.hnm", "intro_gre2.hnm"]
        );
        assert_eq!(
            intro_videos(b"rus"),
            [
                ("intro_rus1.hnm", 15),
                ("intro_rus2.hnm", 25),
                ("intro.hnm", 15)
            ]
        );
    }

    #[test]
    fn the_save_quaternion_gives_the_angles_back() {
        for (y, p) in [(0.0f32, 0.0f32), (1.9, 0.17), (-2.6, -0.3), (3.0, 1.2)] {
            let (y2, p2) = quaternion_angles(angles_quaternion(y, p));
            assert!(
                (y - y2).abs() < 1e-5 && (p - p2).abs() < 1e-5,
                "{y} {p} {y2} {p2}"
            );
        }
        assert_eq!(angles_quaternion(0.0, 0.0), [0.0, 0.0, -0.0, 1.0]);
    }
}
