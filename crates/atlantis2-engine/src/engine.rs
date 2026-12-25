//! The game, as far as it goes: a new game opens on its first view; the
//! player looks around, the place animations play, and a click on a move
//! zone walks to the next view as the original does (turn, transition
//! video, arrival); a dialog can be played over the view.
//!
//! Time follows the original: the frame dispatcher (@ 0x0049ce20) runs as
//! often as frames are drawn ([`Engine::pass`]), and a 15 Hz task
//! ([`Engine::tick`], @ 0x0040caa0) paces the videos, the place animations
//! and the cursor. The turn of a move is counted in frames.

use atlantis2_data::con::NewGame;
use atlantis2_data::defnames::{self, DefNames};
use atlantis2_data::dialog::{FontTxt, World};
use atlantis2_data::messages::ObjectNames;
use atlantis2_data::spr::{SprBank, SprDll, Target};
use atlantis2_data::spw::{FaceBox, Spw};
use atlantis2_data::wam::{self, View, WamError, Zone};
use atlantis2_data::{A2Files, Folder, Wam};
use atlantis_codecs::{DecodeError, HnmVideo};

use crate::anim::{restore, Anim, Texel};
use crate::bag::{Bar, Overlays, Rod, UiDraw};
use crate::camera::{deg_to_rad, zone_aim, Camera, WARP_FOV};
use crate::crt::Rand;
use crate::dialog::{Dialog, DialogError, DialogScript, FrameContext, TickContext};
use crate::enhancements::Enhancements;
use crate::fpu::Fpu;
use crate::look::{Look, DEFAULT_LIMIT_Y, NO_LIMIT};
use crate::menu::Menu;
pub use crate::script::HandBank;
use crate::script::{BagEntry, Script};
use crate::sound::{MusicVolume, Voices};
use crate::subjects::SubjectMenu;
use crate::subtitle::SubtitleFont;
use crate::turn::{Turn, Zoom};
use crate::warp::{faces_from_hnm, Renderer, Variant};

mod blackbird;
mod canoe;
pub use canoe::{CANOE_INIT, CANOE_QUIT};
mod chest;
mod cross;
mod figurines;
mod grids;
pub use grids::{
    grid_cursor_frame, grid_list_draw, grid_step, may_lay, may_take, GridList, GridOp, Grids,
    GRID_CLICKS, GRID_ENTRIES, GRID_LEAVES, GRID_SOLUTIONS, GRID_START, GRID_VIEWS, MARBLES_MODE,
};
mod hd;
pub use figurines::FIGURINE_TARGETS;
mod display;
mod dragon;
mod host;
mod labyrinth;
pub use labyrinth::{
    soul_cell, soul_drops, soul_open, soul_random, soul_visible, Hood, SOULS_MODE,
};
mod media;
mod menus;
mod ogham;
pub use ogham::{ogham_click, OghamClick, OGHAM_START, OGHAM_TARGET};
mod places;
mod puzzles;
pub use puzzles::{
    chest_mode_cleared, chinese_click_hooks, chinese_entry_hooks, irish_click_hook,
    irish_entry_hook, irish_plain_value_zone, mandala_hook_applies, ported_place, MANDALAS,
    SKULL_OBJECTS, SKULL_START,
};
mod octopus;
pub use octopus::{
    octopus_between, octopus_data, octopus_degrees, octopus_random, octopus_sector, Octopus,
    OctopusData, Record, Shake, BLOW, BODY_DEATH, HERO_DEAD, OCTOPUS_CURSOR, OCTOPUS_DEAD,
    OCTOPUS_ENTRY, OCTOPUS_MODE, OCTOPUS_QUIT, OCTOPUS_TICK, RECORDS, SHOT, TENTACLE_DEATH,
};
mod saves;
mod shamballa;
pub use shamballa::{
    atlantis_entry_hooks, fireflies_place, firefly_order_byte, shamballa_click_hooks,
    FIREFLIES_CLICK, FIREFLIES_MOVE_END, FIREFLY_MANDALA,
};
mod subjects;
mod turtle;
pub use turtle::RING_MODE;
mod ui;
pub mod web;
mod wheels;
pub use wheels::{DISC_WHEEL, WHEELS_FIRST, WHEELS_SECOND, WHEEL_DISC};
mod stars;
pub use stars::{STARS_CLICK, STARS_ENTRY, STARS_WIN, STAR_HOLES, STAR_HOLE_COUNT};
mod xibalba;
mod yucatan;
pub use yucatan::{
    yucatan_click_hooks, yucatan_entry_hooks, MAYA_GRID_VIEWS, STATUE_BRANCH, STATUE_VIEW, WEB_MODE,
};

pub use blackbird::Blackbird;
pub use dragon::Dragon;
pub use saves::SaveError;
pub use subjects::subjects_bank_name;

/// The 15 Hz task's period (the dialogs' sequencer, the music fades, the
/// animations, the videos): `1.0 / 15.0` stored as a float
/// (@ 0x0040cb78..0x0040cba1, then widened into the task's double
/// @ 0x0040cbf6..0x0040cc04), 0.0666666701436…, a little over 1/15 s.
pub const TICK: f64 = (1.0f32 / 15.0f32) as f64;

/// The time between two of the port's passes, seconds: a frame of the VGA
/// 640 x 480 mode at 60 Hz (800 x 525 pixels at 25.175 MHz, 59.94 frames a
/// second). In full screen, its default, the original shows its frames
/// with a flip that waits for the vertical blank (`Flip(NULL, DDFLIP_WAIT)`
/// on a chain of one back buffer, @ 0x0058fdec..0x0058fdf1, the chain made
/// @ 0x0058f86c..0x0058f8b2, the mode set with the display's default rate
/// @ 0x0058f81b..0x0058f82a): one pass a refresh of the screen. The port
/// runs its passes as on a 60 Hz screen, at this standard timing; the
/// 15 Hz task is then due every 4th pass (the scheduler's golden).
pub const PASS: f64 = 800.0 * 525.0 / 25_175_000.0;

/// Why the engine cannot show a view.
#[derive(Debug)]
pub enum EngineError {
    /// `scenar\chapi000.con` is missing or does not say where to start.
    NoStart,
    NoWam(String),
    BadWam(String, WamError),
    NoView(String, u32),
    /// The view's warp file is on no disc found.
    NoWarp(String),
    BadWarp(String, DecodeError),
    /// A fatal error of the chapter scripts (the original stops there).
    Script(String),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::NoStart => write!(f, "scenar\\chapi000.con missing or without a start"),
            EngineError::NoWam(w) => write!(f, "wam\\{w} not found"),
            EngineError::BadWam(w, e) => write!(f, "wam\\{w}: {e}"),
            EngineError::NoView(w, v) => write!(f, "{w} has no view {v}"),
            EngineError::NoWarp(n) => write!(f, "datas_a2\\warp\\{n} not found on the discs"),
            EngineError::BadWarp(n, e) => write!(f, "datas_a2\\warp\\{n}: {e}"),
            EngineError::Script(e) => write!(f, "script: {e}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// What the engine did, for tests and logs ([`Engine::trace`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A left click reached the game (and whether it was a double click).
    Click { double: bool },
    /// `CtrlScenarOUT`, the departure scan (`DEPARTVUE` = the target).
    DepartScan(ScanVars),
    /// The click scan (@ 0x0045a870).
    ClickScan(ScanVars),
    /// The arrival scan of `Interp_GereFrame` (`ARRIVEEVUE` = the view).
    ArrivalScan(ScanVars),
    /// The turn set-up towards (yaw, pitch), radians.
    TurnSetup { yaw: f32, pitch: f32, turning: bool },
    /// A view entered (@ 0x00459fe0).
    Enter { view: u32 },
    /// A view made current whose entry was skipped by `NextWarpInvalide`
    /// = 1 (@ 0x0045a01a): no panorama, camera, animations nor sounds.
    EnterSkipped { view: u32 },
    /// An SPW slot loaded, or a file not found.
    SpwLoad { name: String, found: bool },
    /// `AtlHnm_start` on a transition: the file, and its frame count when
    /// it opened.
    VideoStart { name: String, frames: Option<u32> },
    /// A video frame shown.
    VideoFrame(u32),
    /// The video loop ended.
    VideoEnd,
    /// An object taken from the panorama (`CLICOBJET`).
    Take { id: i32 },
    /// A click on a zone the puzzle hooks take (@ 0x0049b910): the zone's
    /// index in the view, and `CLICZONE` as the hook finds it.
    PuzzleHook { zone: usize, cliczone: i32 },
    /// The zone click FUN_0049ca80 done on the zone of index `zone`:
    /// `CLICZONE` as it leaves it (the click scan may not follow: a film a
    /// hook's scan started drops the click).
    ZoneClick { zone: usize, cliczone: i32 },
    /// A puzzle hook the port does not have: the original's function,
    /// which would have run here. Every hook a player reaches is ported;
    /// this is the dispatchers' fallback.
    PuzzleNotPorted { function: u32 },
    /// A command the octopus fight runs (`RunOneCommand`, FUN_00481800,
    /// from its tick FUN_0049aaa0).
    OctopusCommand(&'static str),
    /// The scan (`CtrlScenarIN`, FUN_00483c90) after the fight's
    /// `chapter=` commands.
    OctopusScan,
    /// The octopus fight's quit FUN_0049aef0 entered (it acts in the mode 6
    /// only): from the fight's tick and the puzzle reset of a load.
    OctopusQuit,
    /// The warp module's camera reset FUN_0045b4b0 (from the octopus
    /// fight's entry and quit).
    CameraReset,
    /// A puzzle function the port has, run: the original's function (a
    /// hook, or the wheels' check FUN_0048d310).
    PuzzleRan { function: u32 },
    /// The fireflies' click ran its `(NewSound=300)` (FUN_00495210
    /// @ 0x004952b5): `sound300.apc` is on no disc, the command plays
    /// nothing; noted so that the click can be followed.
    FireflySound,
    /// A labyrinth soul's passage started (`(NewSound=220)`) or ended
    /// (`(NewSound=221)`, a sound on no disc) in slot `slot`
    /// (FUN_0048eb30).
    SoulPassage { slot: usize, start: bool },
    /// Brigid's cross laid on the zone of value `value` (FUN_00494190).
    CrossLaid { value: i32 },
    /// Brigid's cross taken back from the zone of value `value`.
    CrossTaken { value: i32 },
    /// A star (`star`, its object index) laid on hole `hole` of the star
    /// map (FUN_00494e80).
    StarLaid { hole: i32, star: i32 },
    /// A star taken back from hole `hole` of the star map.
    StarTaken { hole: i32, star: i32 },
    /// A move to another place (a type-2 zone, @ 0x0040fc60): its file,
    /// the view, and whether it waits for the turn (deferred) or is made
    /// at once.
    LinkMove {
        wam: String,
        view: u32,
        deferred: bool,
    },
    /// Frame `frame` of transition sprite bank `bank` drawn over the
    /// video's frame of that number (FUN_0047c200; an empty sprite draws
    /// nothing and is left out).
    SpfDraw { bank: usize, frame: u32 },
    /// A transition sprite bank loaded (`datas_a2\spf\`, @ 0x0047c100), or
    /// not found.
    SpfLoad { name: String, found: bool },
    /// A place sound started (@ 0x0047b4d0): its slot (voice 3 + slot) and
    /// file.
    PlaceSound { slot: usize, name: String },
    /// The scripts asked for a place of a world the port does not have
    /// yet (`changewam`): refused, the game stays where it is.
    WorldNotPorted(String),
    /// A `/set` line of the chapter scripts ran: the chapter and the line
    /// number in its file.
    Set { chapter: i32, line: usize },
    /// `AtlWam_Load` (`changewam`).
    Wam(String),
    /// `Interp_SetMonde` (`monde`).
    Monde(i32),
    /// A dialog started (`AtlDial_start`), or could not.
    DialogStart { number: u32, started: bool },
    /// A dialog line began.
    DialogLine(String),
    /// The dialog loop ended (@ 0x004808a0).
    DialogEnd,
    /// A music opened (`muzik%02d.apc`) at a mark (0 its start).
    Music { music: i32, mark: i32 },
    /// The music stopped (`stopmusik`'s fade done).
    MusicStop,
    /// A sound started on voice 2 (a film's track, `NEWSOUND`,
    /// `TrajSound`, the blackbird game's songs and answers).
    Sound(String),
    /// A sound decoded into the sound table (@ 0x0047a530 then
    /// @ 0x0047aad0, a name not loaded yet): its entry, −1 when the file
    /// could not be read.
    SoundLoaded { name: String, entry: i32 },
    /// `ViewBigSpr` (@ 0x0048c9d0): the picture viewer opened on that
    /// bank of `spr\`, found or not.
    Picture { name: String, found: bool },
    /// A click closed the picture viewer (@ 0x0048ca50).
    PictureEnd,
    /// `MESSAGE_CLIC` (@ 0x00476790): the message viewer opened on that
    /// id, found in `Messages.txt` or not.
    Message { id: String, found: bool },
    /// A click or the time closed the message viewer (@ 0x00476860).
    MessageEnd,
    /// The fatal error reporter ran (FUN_00480cd0): the emergency save,
    /// then the program asked to end ([`Engine::quit`]).
    Fatal(String),
    /// The right button opened or closed the bag bar.
    Bag { open: bool },
    /// An object picked from the bag bar.
    BagPick { id: i32 },
    /// A click on a character opened its subject menu (@ 0x0045a7c0).
    SubjectMenu { character: i32, count: i32 },
    /// The subject menu answered: a subject's value, or none (closed).
    Subject { character: i32, value: Option<i32> },
}

/// The script variables a scan sees.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanVars {
    pub departvue: i32,
    pub arriveevue: u32,
    pub cliczone: i32,
    pub clicperso: i32,
    pub clicobjet: i32,
}

/// A draw at the screen centre (FUN_0045af10), in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CentreDraw {
    /// `AtlSpr_Aff` (@ 0x0047bc40) of a sprite with its hot spot at
    /// (x, y).
    Sprite {
        bank: CursorBank,
        frame: i32,
        x: i32,
        y: i32,
    },
    /// A line (@ 0x004c4620) from one point to another, ARGB.
    Line {
        from: (i32, i32),
        to: (i32, i32),
        argb: u32,
    },
    /// The octopus fight's crosshair (FUN_0049a9a0): `AtlSpr_Aff` of
    /// `viseur.spr`'s frame `frame` with its hot spot at (x, y).
    Crosshair { frame: i32, x: i32, y: i32 },
}

/// The loop types of the dispatcher (@ 0x006d8520) the engine has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopType {
    /// 0: the panorama.
    Warp,
    /// 1: a video (`AtlMain_loop_HNM` @ 0x0040c060).
    Video,
    /// 2: a dialog (@ 0x004616f0).
    Dialog,
    /// 5: the menus (@ 0x00486eb0).
    Menu,
    /// 10: a message over the frozen panorama (`MESSAGE_CLIC`,
    /// @ 0x00476860, [`crate::message`]) until a click or two seconds.
    Message,
    /// 11: a full-screen picture (`ViewBigSpr`, @ 0x0048ca50) until a
    /// click.
    Picture,
    /// 9: the canoe puzzle (@ 0x0049c060, `crate::canoe`).
    Canoe,
}

/// The script variables the navigation sets (`defnames.con` names).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vars {
    pub vue: u32,
    pub last_vue: u32,
    pub arrivee_vue: u32,
    pub cliczone: i32,
    pub clicobjet: i32,
    pub clicperso: i32,
    pub objet_en_main: i32,
}

/// The bank of the cursor's (bank, frame) pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorBank {
    /// `spr\interfac.spr` (@ 0x006719fc).
    Interface,
    /// The world's objects bank (@ 0x00671ef4): set by a take
    /// (@ 0x0045a650) until the next cursor choice.
    Objects,
    /// The counting grids' marbles (`spr\sprboul.spr` @ 0x006d2694): the
    /// hand pair's only (FUN_00493660).
    Puzzle,
    /// The menus' pointer (`spr\Menu\curseur.spr` @ 0x006d1744): the
    /// main, CD and player menus' start sets the pair to (it, 0)
    /// (FUN_0047bef0 @ 0x004869d5, 0x00486aa8, 0x00486b95) and their stop
    /// does not put the game's back (FUN_00489040): the pair stays until
    /// the game sets it again (the next cursor choice, the bag bar's
    /// opening...), and a save from the menus records its frame 0.
    Menu,
}

/// The cursor (@ 0x00474500): a range of `interfac.spr` frames played on
/// the 15 Hz flag @ 0x00656a54, and the (bank, frame) pair drawn at the
/// screen centre (@ 0x00673fa0 / 0x005def58).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    /// @ 0x00671a00: the range's first frame, −1 none.
    pub start: i32,
    /// @ 0x006719e8: one past its last frame.
    pub end: i32,
    /// @ 0x006719f0: the frame shown next.
    pub frame: i32,
    /// The frame drawn, `None` when hidden.
    pub shown: Option<i32>,
    /// The bank of the frame drawn.
    pub bank: CursorBank,
}

impl Default for Cursor {
    fn default() -> Cursor {
        Cursor {
            start: -1,
            end: 0,
            frame: 0,
            shown: None,
            bank: CursorBank::Interface,
        }
    }
}

impl Cursor {
    /// FUN_00474500(zone type, sprite state): moves (types 1, 2) frames
    /// 1..12, sprite state 1 frames 13..24, state 2 and zones 3.. frames
    /// 25..39; a range restarts only when it changes; types ≥ 1000 show
    /// nothing; one frame on per 15 Hz flag.
    fn choose(&mut self, kind: i32, state: i32, flag: &mut bool) {
        if (kind == 1 || kind == 2) && self.start != 1 {
            (self.start, self.end, self.frame) = (1, 13, 1);
        } else {
            let wide = if state == 1 {
                if self.start != 13 {
                    (self.start, self.end, self.frame) = (13, 25, 13);
                    false
                } else {
                    !(kind < 3 || self.start == 25)
                }
            } else if state != 2 || self.start == 25 {
                !(kind < 3 || self.start == 25)
            } else {
                true
            };
            if wide {
                (self.start, self.end, self.frame) = (25, 40, 25);
            }
        }
        self.shown = (kind <= 999).then_some(self.frame);
        self.bank = CursorBank::Interface;
        if *flag {
            *flag = false;
            self.frame += 1;
        }
        if self.frame == self.end {
            self.frame = self.start;
        }
    }

    /// FUN_0047bf80: no cursor (and the range forgotten).
    fn hide(&mut self) {
        self.shown = None;
        self.start = -1;
    }
}

/// A video playing (a transition, a film, the intro).
struct Video {
    /// Read whole, or by parts in the web build ([`crate::film_file`]).
    hnm: HnmVideo<atlantis_codecs::HnmData>,
    name: String,
    /// The loop type it returns to (@ 0x00616890).
    prev: LoopType,
    /// The tick counter when the last frame was shown (@ 0x006569dc).
    tick: u32,
    end: bool,
    /// The frame counter of the frame shown (@ 0x00616884 before its
    /// increment): the transition sprites' frame.
    shown: u32,
}

/// The engine.
pub struct Engine {
    files: A2Files,
    wam: Wam,
    wam_name: String,
    names: DefNames,
    view: u32,
    /// The view's faces as loaded, and the faces drawn on (with the
    /// sprites).
    faces: [Vec<u16>; 6],
    work: [Vec<u16>; 6],
    renderer: Renderer,
    /// The screen's size and, at 800 x 600, the surface the frame is
    /// drawn on (`crate::display`, `engine/display.rs`).
    display: crate::display::Display,
    /// The HD mode's view and state (`engine/hd.rs`).
    hd: hd::HdState,
    pub camera: Camera,
    pub look: Look,
    /// The sprite library the 50 % sprites are drawn with (the bag bar's,
    /// the canoe's pointed tile): `spr_p6.dll`, the one the original loads
    /// on a Pentium II (@ 0x0059cb93), by default; `spr_p5.dll` the one of
    /// a Pentium or an AMD K6.
    pub spr_dll: SprDll,
    /// The place animations.
    pub anim: Anim,
    pub loop_type: LoopType,
    turn: Option<Turn>,
    /// The zoom of a move (`ZoomStart`, @ 0x005db850..0x005db858).
    pub zoom: Zoom,
    /// The next warp frame skips its draw (@ 0x005db84d = 0, set by the
    /// end of a zoom, FUN_0045b680; the frame sets it back).
    draw_skip: bool,
    move_pending: bool,
    next_view: Option<u32>,
    /// The arrival angles (@ 0x005e2f30 / 0x005e2f34), radians.
    arrival: (f32, f32),
    /// A load's "init after load" waiting for the CD page (the flag
    /// @ 0x005dcf74 = 0 with a disc change pending): the save it restores.
    after_load: Option<Box<atlantis2_data::save::SaveData>>,
    /// The host's real-time clock ([`Engine::set_time_source`]).
    time_source: Option<Box<dyn Fn() -> f64 + Send>>,
    /// The zone under the centre (@ 0x006d85e0) as (view, index): the
    /// pointer stays on the old view's zone after a move until the next
    /// pick.
    centre_zone: Option<(u32, usize)>,
    /// The view whose zone list the centre pick reads (@ 0x006d85dc):
    /// set by a view's entry (@ 0x0045a092, after the `NextWarpInvalide`
    /// test), so an entry that variable skips, or FUN_0040fe50 alone,
    /// leaves the old view's; none after a place's load (`AtlWam_Load`
    /// @ 0x0040ff9d). Its other writer is the start-up's clear
    /// (@ 0x0049d8c4).
    pick_view: Option<u32>,
    sprite_hit: Option<usize>,
    /// Whether the draw finds the sprites under the centre. False
    /// reproduces the harness of the moves golden, which stubs the draw.
    pub sprite_picks: bool,
    /// The texel under the screen centre the sprite pick uses, instead of
    /// the camera's: the tests against the original set it as its harness
    /// does.
    pub forced_centre: Option<Texel>,
    /// What the last pass drew at the screen centre.
    pub centre_draws: Vec<CentreDraw>,
    /// The sprite cursor state of the last draw (@ 0x006c2df4).
    sprite_state: i32,
    /// Input flags: a click (@ 0x006569c9) and a double click
    /// (@ 0x006569cb), and the time of the last click (@ 0x006569a8).
    click: bool,
    double: bool,
    last_click: Option<f64>,
    /// Escape held: the key state (@ 0x006e2b6c, written by the input
    /// poll @ 0x0058ea8e) of the key that the key table (@ 0x006e3174)
    /// names for code 1, which the credits read (@ 0x00472378).
    escape_down: bool,
    /// The 15 Hz counter (@ 0x006569d8) and the flags it sets for the
    /// SPW step (@ 0x00656a4c) and the cursor (@ 0x00656a54).
    pub ticks: u32,
    spw_flag: bool,
    cursor_flag: bool,
    /// The frame dispatcher's 15 Hz flag (@ 0x00656a50): set by every
    /// tick (@ 0x0040cace), cleared after every pass of the dispatcher
    /// (@ 0x0049ce56 .. 0x0049cf29); the turtle ring's tick reads and
    /// clears it (@ 0x0049c41f..0x0049c433).
    pub frame_flag: bool,
    /// Whether any SPW was ever loaded (@ 0x006c2df8).
    spw_loaded: bool,
    /// The labyrinth entry's counts: the candidate states (@ 0x006d18d8)
    /// and the souls loaded (@ 0x006d18e0), as the last entry left them.
    pub souls_candidates: i32,
    pub souls_loaded: i32,
    video: Option<Video>,
    /// The start-up intro: playing (@ 0x006d85f1) and the number of its
    /// next file (@ 0x006d85f4).
    intro_playing: bool,
    intro_next: u32,
    pub vars: Vars,
    pub cursor: Cursor,
    cursor_bank: Option<SprBank>,
    /// The world's objects bank (`spr\obj*.spr`, @ 0x00671ef4).
    objects_bank: Option<SprBank>,
    /// The world's subjects bank (`spr\suj*.spr`, @ 0x006cfb5c), loaded by
    /// `/set(monde=N)` only.
    subjects_bank: Option<SprBank>,
    /// The subject menu of a character.
    pub subject_menu: SubjectMenu,
    /// The centre marker option (@ 0x005db84c, on by default).
    pub centre_marker: bool,
    /// The ids of the objects taken by a click, in order.
    pub bag: Vec<i32>,
    /// Without the scripts, the bag's entries those takes make (with the
    /// scripts the bag is theirs).
    own_bag: Vec<BagEntry>,
    /// `MONDE` when the scripts do not run.
    monde: i32,
    /// The bag bar, the overlays of the special objects, the dowsing rod.
    pub bar: Bar,
    pub overlays: Overlays,
    pub rod: Rod,
    /// The mouse pointer (@ 0x006569c0 / 0x006569bc), in screen pixels:
    /// drawn and read while the bar is open.
    pub pointer: (i32, i32),
    /// The click's companion flag (@ 0x006569a0): set by the right button,
    /// cleared with the click at the end of each warp frame.
    pub click_aux: i32,
    /// What the last pass drew over the panorama and the centre: the
    /// rod, the overlays, the bar and the pointer.
    pub ui_draws: Vec<UiDraw>,
    /// `Messages.txt`'s object names, the popup font of the bar.
    object_names: ObjectNames,
    popup_font: Option<SubtitleFont>,
    /// The object in hand: its id and sprite in the world's objects bank
    /// (the pair @ 0x00673f68 / 0x00673f94, drawn under the cursor).
    pub hand: Option<(i32, i32)>,
    /// The hand pair's frame when its bank is the counting grids' marbles
    /// (`engine/grids.rs`).
    pub hand_puzzle: Option<i32>,
    /// Record [`Event`]s into [`Engine::events`].
    pub trace: bool,
    pub events: Vec<Event>,
    /// The world's dialog scripts (loaded with the world, @ 0x0047fe50).
    dial_script: Option<DialogScript>,
    dialog: Option<Dialog>,
    /// The loop type a dialog returns to (@ 0x006cf2b4).
    dialog_prev_loop: LoopType,
    /// The music's volume and fades.
    pub music: MusicVolume,
    /// Brigid's cross slot's id (@ 0x006d26b8), kept by the view 2
    /// entry hook (`DefName_GetIdName(1, "CROIXBRIGIT_SPRITE")`).
    cross_sprite: i32,
    /// The star map's object id (@ 0x006d26ec), kept by the view 121
    /// entry hook (`DefName_GetIdName(1, "Etoiles_Puz")`; 0 before any).
    pub stars_sprite: i32,
    /// The blackbird songs of Ireland (`engine/blackbird.rs`), never reset
    /// nor saved.
    pub blackbird: Blackbird,
    /// The slots of the six figurines of the miniature garden as their
    /// entry last found them (@ 0x006d18b8..0x006d18cc; 0 before any),
    /// used by their click in view 6 (`engine/figurines.rs`).
    pub figurine_slots: [usize; 6],
    /// The script variables while the interpreter runs a `vue=` line (it
    /// is out of the engine then), for the view entry's puzzle set-up.
    lent_vars: Option<Vec<i32>>,
    /// The skull puzzle's state (@ 0x005e1a4c, save entry 30): seven
    /// digits and a 0, one per frame of `CRANE_SPRITE`'s list; only a load
    /// changes it besides the puzzle's click (no new game resets it).
    pub skull: [u8; 8],
    /// `CRANE_SPRITE`'s id as the skull's view entry last looked it up
    /// (@ 0x006d26a8; 0 before any).
    pub skull_sprite: i32,
    /// The animation records of `RoueK1..5` as the wheels' view entry
    /// last found them (@ 0x006d189c..0x006d18ac), for their clicks.
    pub wheel_slots: [usize; 5],
    /// The Ogham stones' 15 bytes (@ 0x005e20dc, the save's entry 31):
    /// set at start-up, written by the puzzle's clicks and by a load, not
    /// by a new game.
    pub ogham: [u8; 15],
    /// The Ogham sprite's id as the view entry found it (@ 0x006d2768),
    /// for the clicks.
    ogham_sprite: i32,
    /// The pearl and dragon puzzle's state (`engine/dragon.rs`), never
    /// reset nor saved.
    pub dragon: Dragon,
    /// The Maya counting grids' state besides the save's entries 20-25
    /// (`engine/grids.rs`): the marbles in hand, their bank, the sounds.
    pub grids: Grids,
    /// The spider's web of Xibalba (`engine/web.rs`): the module's
    /// words, never saved; its models as loaded (the original reads the
    /// files again at each load) and its Z buffer.
    pub web: web::Web,
    /// The octopus fight of Atlantis (`engine/octopus.rs`): the module's
    /// words, never saved.
    pub octopus: Octopus,
    /// The warp module's hit shake (@ 0x006617bc, 0x006617c0,
    /// 0x006611c8), run by the octopus fight.
    pub shake: Shake,
    web_models: std::collections::HashMap<web::Slot, std::sync::Arc<crate::atl3d::Model>>,
    web_z: Vec<u32>,
    /// Where the port may differ from the original (default: the bug
    /// fixes on).
    pub enhancements: Enhancements,
    voices: Voices,
    /// The C runtime's `rand`: one state for the whole game (the dialogs,
    /// the place animations and sounds, the music, the puzzles), as the
    /// original's single thread has ([`Engine::seed_rand`]). A new engine
    /// starts from `srand(0)`, the tests' fixed seed.
    pub rand: Rand,
    font: Option<SubtitleFont>,
    /// The subtitles option (@ 0x005df970, on by default).
    pub subtitles: bool,
    /// The dialog voice volume, 0..127 (@ 0x005df974).
    pub voice_volume: i32,
    /// The effects volume, 0..127 (@ 0x005dd2bc).
    pub fx_volume: i32,
    /// The scheduler's clock (seconds), its next tick and the time of the
    /// last one (the 15 Hz task's previous run, @ 0x00656a10).
    clock: f64,
    next_tick: f64,
    /// The 15 Hz task is due in this pass: it runs after the frame
    /// ([`Engine::set_clock`]).
    tick_due: bool,
    /// The time of the scheduler's pass (the `now` its due task's next
    /// time is counted from); it stands during a music copy.
    pass_time: f64,
    last_tick: f64,
    zbuf: Vec<u32>,
    /// The CON interpreter when the scripts run the game
    /// ([`Engine::boot`]); taken out while it runs, so that the engine is
    /// its [`crate::script::Host`].
    con: Option<Box<Script>>,
    /// The music player's files and choices (the fades are in `music`).
    player: Player,
    /// The picture of `ViewBigSpr` (@ 0x006d1874).
    picture: Option<SprBank>,
    /// `loc\Messages.txt` as `AtlMessage_MainInit` reads it (@ 0x00476590)
    /// and the shown message: its id (@ 0x0067202c) and its end tick
    /// (@ 0x00672020, 0 for none).
    messages: Vec<u8>,
    message: Option<(Vec<u8>, i32)>,
    /// `AtlFT_Big_Default`, the message's font.
    big_font: Option<SubtitleFont>,
    /// The canoe puzzle in loop type 9, the loop type it left
    /// (@ 0x006d84c4) and Escape pressed in it (the key code 1,
    /// @ 0x00672014).
    canoe: Option<Box<crate::canoe::Canoe>>,
    canoe_prev_loop: LoopType,
    canoe_escape: bool,
    /// The sound table's handle of voice 2's sounds (@ 0x00673f34, 0 at
    /// start): the last `NEWSOUND` (FUN_0047a290), film's or intro's track
    /// (FUN_0047a320) or move's `TrajSound` (FUN_0047a350) loaded, −1 for
    /// a file that could not be read. One handle for all three, in the
    /// table the place sounds and the puzzles share: a track loaded over a
    /// `NEWSOUND` that still plays leaves the `NEWSOUND`'s entry loaded
    /// for good, and a `NEWSOUND` while voice 2 plays frees the entry the
    /// handle names, whoever loaded it (`sound_glue.txt`'s `.table` rows).
    /// A video plays it on voice 2 when it starts while
    /// `video_owns_voice2` is set, and frees it at its end; a video that
    /// does not open keeps both for the next one (FUN_0040bf60 touches
    /// neither).
    sound_handle: i32,
    /// A `NEWSOUND` plays (@ 0x00673f38): the dispatcher frees the
    /// handle's entry once voice 2 is silent (FUN_0047a2f0 @ 0x0049ce37).
    newsound_on: bool,
    /// Voice 2 belongs to the video (@ 0x006d168d): set by a film's or an
    /// intro's track that loaded (FUN_0047a320) and by any `TrajSound`
    /// taken by a move, even one that did not load (FUN_0047a350). Only
    /// then does a video start play `sound_handle` and its end stop voice 2
    /// (FUN_0040bae0): a `NEWSOUND` still playing on voice 2 goes on
    /// through a video without a sound of its own.
    video_owns_voice2: bool,
    /// `TrajSound`'s file name (@ 0x00673198), until the end of a video
    /// that owned voice 2 (FUN_0047a380 from FUN_0040bae0).
    traj_sound: Option<String>,
    /// The transition sprites (@ 0x00673f40, count @ 0x00673fa4), drawn
    /// over the video's frames.
    spf: Vec<SprBank>,
    /// A deferred change of place (@ 0x00659180 / 0x00659184): its file
    /// and view, made when the move completes; and the view it leaves
    /// (@ 0x00659188).
    deferred_wam: Option<(String, u32)>,
    deferred_old: u32,
    /// The place sounds and their decoded files.
    pub place: crate::place_sound::PlaceSounds,
    place_pcm: places::PlacePcm,
    /// The scripts asked for a place the port does not have
    /// ([`Engine::refuse_place`]), handled once they are back.
    refused_place: Option<String>,
    /// The video end asks the next warp draw for the music at 100 %
    /// (@ 0x00656999, FUN_0040bb90); a new music before it cancels the
    /// request (FUN_0040bb80 from FUN_0047a200).
    music_after_video: bool,
    /// The place animation hidden while its character speaks
    /// (@ 0x006c2e78): the slot and the names it was found for.
    hidden: Option<(Option<usize>, Vec<String>)>,
    /// A dialog played over a film (`cinema=N,M`, FUN_004801a0).
    film_dialog: Option<Dialog>,
    /// The menus (`AtlMenu_MainInit` @ 0x00485c00), taken out while a
    /// menu frame runs so that the engine can be its host.
    menu: Option<Box<Menu>>,
    /// The loop type a menu returns to (@ 0x006d16e0).
    menu_prev_loop: LoopType,
    /// The player number (@ 0x005dcf70): the saves' file names.
    pub player_number: u8,
    /// The folder of the saves (`save\` in it) and `atlant2.cfg`, when
    /// they are kept on disk ([`Engine::set_data_dir`]).
    data_dir: Option<std::path::PathBuf>,
    /// The HD view's renderer outside the engine (the browser's graphics
    /// card, see [`crate::hd::CubeRenderer`]); with `view_check`, its
    /// pictures are compared with the engine's (logged) and the engine's
    /// are shown.
    pub cube_renderer: Option<Box<dyn crate::hd::CubeRenderer>>,
    pub view_check: bool,
    /// Where the saves, `atlant2.cfg` and the music copies are kept (the
    /// data folder's files, or the browser's storage); none: nothing is
    /// read or written.
    store: Option<std::rc::Rc<dyn crate::store::SaveStore>>,
    /// The time a save is stamped with (`GetLocalTime`).
    pub wall_clock: fn() -> atlantis2_data::save::SystemTime,
    /// The load page's text of a save's time: the user's locale's short
    /// date and time (`GetDateFormatA(LOCALE_USER_DEFAULT,
    /// DATE_SHORTDATE)`, `GetTimeFormatA(LOCALE_USER_DEFAULT, 0)`,
    /// FUN_0046f830 @ 0x0046f928, 0x0046f94c); by default
    /// [`crate::menu::date_time`], a French system's.
    pub date_text: fn(&atlantis2_data::save::SystemTime) -> Vec<u8>,
    /// The saved entries Native keeps as bytes (the dowsing rod, the
    /// puzzles, the dialog flag): those of the last load, written back by
    /// the next save.
    save_extra: atlantis2_data::save::SaveData,
    /// The options of `atlant2.cfg` the engine does not use itself (the
    /// screen size of the options page, full screen).
    pub cfg_extra: atlantis2_data::save::Cfg,
    /// The menus asked the program to end.
    quit_requested: bool,
    /// The fatal error reporter (FUN_00480cd0) has run: the emergency
    /// save is written and the program asked to end
    /// ([`Engine::check_fatal`]); and a fatal error found by the host
    /// while a script line runs, for the script to stop on
    /// ([`crate::script::Host::take_fatal`]).
    fatal_reported: bool,
    pending_fatal: Option<String>,
    /// The music copies and the media pages (`engine/media.rs`).
    pub media: media::Media,
    /// The left button held (@ 0x006569ca): set by every press, cleared
    /// by every release (FUN_0040c510, FUN_0040c660), whatever the loop
    /// type; the menus' buttons animate only while it is clear.
    button_held: bool,
}

/// The music player's own state (@ 0x00673f30, 0x006725a0..0x006725c4):
/// what plays and what the next open does.
#[derive(Clone, Debug, Default)]
struct Player {
    /// `current_music` (@ 0x00673f30), 0 none.
    current: i32,
    /// The mark the next open goes to (−1 a random one, @ 0x006725a0).
    mark: i32,
    /// The streamer: the file, the ring's write offset, the mark played,
    /// the loops left.
    stream: crate::music::Stream,
    /// The `startmusik` list (`Interp_MusikScript` @ 0x006d0444).
    list: Vec<u8>,
}

/// The world's objects bank `/set(monde=N)` loads (@ 0x00484df0).
pub fn objects_bank_name(monde: i32) -> Option<&'static str> {
    Some(match monde {
        1 => "objeire.spr",
        2 | 6 => "objyuc.spr",
        3 => "objchine.spr",
        4 => "objshamb.spr",
        5 => "objtibet.spr",
        _ => return None,
    })
}

/// The world's objects bank, logged when missing.
fn load_objects_bank(files: &A2Files, monde: i32) -> Option<SprBank> {
    objects_bank_name(monde).and_then(|n| {
        let bank = files
            .read(Folder::Spr, n)
            .and_then(|d| SprBank::parse(&d).ok());
        if bank.is_none() {
            log::warn!("spr\\{n} missing or unreadable: no object in hand");
        }
        bank
    })
}

/// ARGB to RGB565.
fn rgb565(argb: u32) -> u16 {
    let (r, g, b) = ((argb >> 16) & 0xff, (argb >> 8) & 0xff, argb & 0xff);
    (((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)) as u16
}

impl Engine {
    /// A new game (menu action 10 for a player without a save, @ 0x00486eb0):
    /// chapter 0's `/INIT` chooses the world's disc, the place, the view
    /// and its angles (Tibet, `tibet.wam`, view 2, yaw −90°, pitch 0). The
    /// opening cinematic it then plays, and the rest of the script, are not
    /// run yet: the view is shown at once.
    ///
    /// `variant` is the CPU's cube renderer, `fpu` the x87 control word the
    /// process starts with. With `warpPII` the first frame changes it to
    /// 0x0e7f for good: the first view is entered under `fpu` and every
    /// later turn, entry and frame runs under 0x0e7f, as in the original:
    /// no assembly routine runs before the first view, and its Direct3D
    /// start-up leaves 0x027f's arithmetic, `Fpu::default()` (measured on
    /// Windows 11 and 98 SE with Direct3D's RGB software device; a
    /// hardware device was not tried, see [`Fpu`]).
    pub fn new_game(
        mut files: A2Files,
        variant: Variant,
        fpu: Fpu,
        width: u32,
        height: u32,
    ) -> Result<Engine, EngineError> {
        let text = files
            .read(Folder::Scenar, "chapi000.con")
            .ok_or(EngineError::NoStart)?;
        let text: String = text.iter().map(|&b| char::from(b)).collect();
        let start = NewGame::from_chapter0(&text).ok_or(EngineError::NoStart)?;
        log::info!(
            "new game: MONDE {}, {} view {} at ({}, {})",
            start.monde,
            start.wam,
            start.view,
            start.yaw_deg,
            start.pitch_deg
        );
        files.set_monde(start.monde);
        let mut engine = Engine::blank(files, variant, fpu, width, height, start.monde);
        engine.load_world_texts(start.monde);
        let mut wam = load_wam(&engine.files, &start.wam)?;
        wam.apply_defnames(&engine.names);
        engine.wam = wam;
        engine.wam_name = start.wam.clone();
        engine.place_sounds_reset();
        engine.arrival = (
            deg_to_rad(engine.camera.fpu, start.yaw_deg),
            deg_to_rad(engine.camera.fpu, start.pitch_deg),
        );
        engine.enter_view(start.view, engine.arrival.0, engine.arrival.1)?;
        // `/set(vue=N)` ends with the per-view reset.
        engine.per_view_reset();
        Ok(engine)
    }

    /// The game run by the chapter scripts, as the original's start-up
    /// (@ 0x0049d680): the script tables, chapter 0 loaded. Nothing is
    /// shown until [`Engine::start_new_game`] (the menu's new game); the
    /// original's start-up ends with the player menu
    /// ([`Engine::open_player_menu`]) and the intro
    /// ([`Engine::start_intro`]), which the caller starts. The arguments
    /// are [`Engine::new_game`]'s.
    pub fn boot(
        files: A2Files,
        variant: Variant,
        fpu: Fpu,
        width: u32,
        height: u32,
    ) -> Result<Engine, EngineError> {
        let defnames = files
            .read(Folder::Scenar, "defnames.con")
            .ok_or(EngineError::NoStart)?;
        let script = Script::new(&defnames).map_err(EngineError::Script)?;
        // The bag's start-up (@ 0x00474810) loads the Irish objects bank
        // before any world is set.
        let mut engine = Engine::blank(files, variant, fpu, width, height, 1);
        // The start angles of the next view entry are one state with the
        // script's (−9° and 26° in the data section).
        engine.arrival = (script.start_x, script.start_y);
        engine.con = Some(Box::new(script));
        if engine.with_script(|s, h| s.boot(h)) != Some(true) {
            return Err(engine.script_error().unwrap_or(EngineError::NoStart));
        }
        Ok(engine)
    }

    /// The menu's new game (@ 0x00488f12): chapter 0's `/INIT`, which
    /// chooses the world, the place and the first view, then plays the
    /// opening cinematic; its last lines (the music) run when the film
    /// ends, and from then on the warp frames run the scans
    /// ([`crate::script`]).
    pub fn start_new_game(&mut self) -> Result<(), EngineError> {
        self.with_script(|s, h| s.new_game(h));
        match self.script_error() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// The scripts' fatal error, if one stopped them.
    fn script_error(&self) -> Option<EngineError> {
        self.con
            .as_ref()
            .and_then(|s| s.fatal.clone())
            .map(EngineError::Script)
    }

    /// The engine before any place is loaded: the sprite banks of the
    /// interface and of world `monde`'s objects, the sound, no view.
    fn blank(
        files: A2Files,
        variant: Variant,
        fpu: Fpu,
        width: u32,
        height: u32,
        monde: i32,
    ) -> Engine {
        let names = match files.read(Folder::Scenar, "defnames.con") {
            Some(d) => DefNames::parse(&d).unwrap_or_else(|e| {
                log::warn!("{e}");
                DefNames::default()
            }),
            None => {
                log::warn!("scenar\\defnames.con not found");
                DefNames::default()
            }
        };
        let cursor_bank = files
            .read(Folder::Spr, "interfac.spr")
            .and_then(|d| SprBank::parse(&d).ok());
        if cursor_bank.is_none() {
            log::warn!("spr\\interfac.spr missing or unreadable: no cursor");
        }
        let objects_bank = load_objects_bank(&files, monde);
        // The bag's start-up (@ 0x00474810) reads the object names (a
        // missing file is fatal there).
        let messages = files.read(Folder::Loc, "Messages.txt").unwrap_or_default();
        let object_names = if messages.is_empty() {
            log::warn!("loc\\Messages.txt not found: no object names");
            ObjectNames::default()
        } else {
            ObjectNames::parse(&messages)
        };
        let camera = Camera::new(fpu, width, height);
        // The listener table of the place sounds, in the executable, at
        // its build's addresses.
        let build = files.build();
        let place = crate::place_sound::PlaceSounds::new(
            files
                .read_exe()
                .map(|exe| crate::place_sound::Listeners::from_exe(&exe, &build.place_sounds))
                .unwrap_or_default(),
        );
        let mut anim = Anim::new();
        anim.cheval = names.id(defnames::OBJETS, b"CHEVAL").ok().map(|i| i as i32);
        let media = media::Media::all_made();
        Engine {
            media,
            button_held: false,
            files,
            wam: Wam::default(),
            wam_name: String::new(),
            names,
            view: 0,
            faces: Default::default(),
            work: Default::default(),
            renderer: Renderer::new(variant, fpu, width as usize, height as usize),
            display: crate::display::Display::new(width as usize, height as usize),
            hd: Default::default(),
            camera,
            look: Look::default(),
            spr_dll: SprDll::default(),
            anim,
            loop_type: LoopType::Warp,
            turn: None,
            zoom: Zoom::default(),
            draw_skip: false,
            move_pending: false,
            next_view: None,
            arrival: (0.0, 0.0),
            after_load: None,
            time_source: None,
            centre_zone: None,
            pick_view: None,
            sprite_hit: None,
            sprite_picks: true,
            forced_centre: None,
            centre_draws: Vec::new(),
            sprite_state: 0,
            click: false,
            double: false,
            last_click: None,
            escape_down: false,
            ticks: 0,
            spw_flag: false,
            frame_flag: false,
            cursor_flag: false,
            spw_loaded: false,
            souls_candidates: 0,
            souls_loaded: 0,
            video: None,
            intro_playing: false,
            intro_next: 0,
            vars: Vars::default(),
            cursor: Cursor::default(),
            cursor_bank,
            objects_bank,
            subjects_bank: None,
            subject_menu: SubjectMenu::default(),
            centre_marker: true,
            bag: Vec::new(),
            own_bag: Vec::new(),
            monde,
            bar: Bar::default(),
            overlays: Overlays::new(),
            rod: Rod::default(),
            pointer: (0, 0),
            click_aux: 0,
            ui_draws: Vec::new(),
            object_names,
            popup_font: None,
            hand: None,
            hand_puzzle: None,
            trace: false,
            events: Vec::new(),
            dial_script: None,
            dialog: None,
            dialog_prev_loop: LoopType::Warp,
            // No music plays until a script starts one: the fades only run
            // then, as `FUN_004770c0` is refused while stopped.
            music: MusicVolume::new(fpu, crate::sound::DEFAULT_MUSIC_VOLUME, 0, 0),
            cross_sprite: 0,
            stars_sprite: 0,
            blackbird: Blackbird::default(),
            figurine_slots: [0; 6],
            lent_vars: None,
            skull: puzzles::SKULL_START,
            skull_sprite: 0,
            wheel_slots: [0; 5],
            ogham: OGHAM_START,
            ogham_sprite: 0,
            dragon: Dragon::default(),
            grids: Grids::default(),
            web: web::Web::default(),
            octopus: Octopus::default(),
            shake: Shake::default(),
            web_models: std::collections::HashMap::new(),
            web_z: Vec::new(),
            enhancements: Enhancements::default(),
            voices: Voices::new(),
            rand: Rand::new(0),
            font: None,
            subtitles: true,
            voice_volume: crate::sound::DEFAULT_VOICE_VOLUME,
            fx_volume: crate::sound::DEFAULT_FX_VOLUME,
            clock: 0.0,
            next_tick: 0.0,
            tick_due: false,
            pass_time: 0.0,
            last_tick: 0.0,
            zbuf: vec![0; (width * height) as usize],
            con: None,
            player: Player::default(),
            picture: None,
            messages,
            message: None,
            big_font: None,
            canoe: None,
            canoe_prev_loop: LoopType::Warp,
            canoe_escape: false,
            sound_handle: 0,
            newsound_on: false,
            video_owns_voice2: false,
            traj_sound: None,
            spf: Vec::new(),
            deferred_wam: None,
            deferred_old: 0,
            place,
            place_pcm: places::PlacePcm::new(),
            refused_place: None,
            music_after_video: false,
            hidden: None,
            film_dialog: None,
            menu: None,
            menu_prev_loop: LoopType::Warp,
            player_number: 0,
            data_dir: None,
            store: None,
            cube_renderer: None,
            view_check: false,
            wall_clock: atlantis2_data::save::SystemTime::default,
            date_text: crate::menu::date_time,
            save_extra: grids::save_extra_at_start(),
            cfg_extra: atlantis2_data::save::Cfg::default(),
            quit_requested: false,
            fatal_reported: false,
            pending_fatal: None,
        }
    }

    /// The per-view reset (@ 0x00483ce0), run by `/set(vue=N)` and in the
    /// arrival frame: `CLICPERSO`, `CLICZONE`, `CLICOBJET` = 0, `VUE` = the
    /// current view, the limits back to ±70° in pitch and none in yaw,
    /// `OBJETENMAIN` = 0 and the hand emptied (@ 0x0047c0c0(0, 0)), the
    /// click flag cleared. `CHAPTER`'s copy, `ABORTDEPART`, `SACADOS` and
    /// `flag` are script state not ported.
    fn per_view_reset(&mut self) {
        self.vars.clicperso = 0;
        self.vars.cliczone = 0;
        self.vars.clicobjet = 0;
        self.vars.vue = self.view;
        self.look.limit_y = DEFAULT_LIMIT_Y;
        self.look.limit_x = NO_LIMIT;
        self.vars.objet_en_main = 0;
        self.hand = None;
        self.hand_puzzle = None;
        self.click = false;
    }

    fn event(&mut self, e: Event) {
        if self.trace {
            self.events.push(e);
        }
    }

    /// Enters a view of the current place (@ 0x00459fe0): loads its cube,
    /// orients the camera to the arrival angles (radians), stops the turn,
    /// sets the 76° field of view and loads the view's place animations.
    /// The view's limits are reset later, by the per-view reset
    /// ([`Engine::per_view_reset`]).
    pub fn enter_view(&mut self, id: u32, yaw: f32, pitch: f32) -> Result<(), EngineError> {
        let view = self
            .wam
            .view(id)
            .ok_or_else(|| EngineError::NoView(self.wam_name.clone(), id))?;
        let name = view.name.clone();
        // `NextWarpInvalide` = 1 (@ 0x0045a01a): the entry is skipped and
        // the variable becomes 2, under which the warp frames draw nothing
        // (the screen frozen) until a `vue=` or a move to another place
        // clears it. The view is current all the same (its caller made it
        // so), with the old panorama, camera, animations and sounds.
        let invalid = self
            .con
            .as_ref()
            .is_some_and(|s| s.vars[s.keys.next_warp_invalide] == 1);
        if invalid {
            // The picks keep the old view's zone list (@ 0x006d85dc is set
            // only past this test, @ 0x0045a092).
            self.set_script_var(|k| k.next_warp_invalide, 2);
            self.view = id;
            self.vars.vue = id;
            self.event(Event::EnterSkipped { view: id });
            return Ok(());
        }
        // FUN_0045a290: FUN_00476e10 at its start (@ 0x0045a297), then
        // FUN_0040cf20 after the header (@ 0x0040cfeb) and after each of
        // the six faces (@ 0x0040d000 .. 0x0040d04f).
        self.music_pump();
        let (hnm, disc) = self
            .files
            .read_with_disc(Folder::Warp, &name)
            .ok_or_else(|| EngineError::NoWarp(name.clone()))?;
        for _ in 0..7 {
            self.music_pump();
        }
        self.faces = faces_from_hnm(&hnm).map_err(|e| EngineError::BadWarp(name.clone(), e))?;
        self.work = self.faces.clone();
        log::info!("view {id}: warp {name} (disc {disc})");
        self.view = id;
        self.vars.vue = id;
        // @ 0x0045a092: the zone list the picks read.
        self.pick_view = Some(id);
        self.event(Event::Enter { view: id });
        self.camera.enter(yaw, pitch);
        let (w, h) = (self.renderer.width() as u32, self.renderer.height() as u32);
        self.camera.set_fov(WARP_FOV, w, h);
        self.look.stop();
        self.load_animations(id);
        // FUN_0049bd50: the puzzles' set-up of the view.
        self.entry_hooks();
        // FUN_0047ad30: the place sounds of the view.
        self.place_sounds_enter();
        // A slot hidden for a speaker is gone with the old view's slots.
        if let Some((slot, _)) = self.hidden.as_mut() {
            *slot = None;
        }
        self.turn = None;
        Ok(())
    }

    /// The SPW slots of the view (@ 0x00459fe0's loop): every state of
    /// every entity, in file order, shown in this view.
    fn load_animations(&mut self, view: u32) {
        self.anim.clear();
        let mut loads = Vec::new();
        for (ei, e) in self.wam.entities.iter().enumerate() {
            for (si, s) in e
                .state_records()
                .enumerate()
                .filter(|(_, s)| s.view == view)
            {
                let sprite = if e.kind == 2 {
                    self.names.param(defnames::OBJETS, e.con_name.as_bytes())
                } else {
                    0
                };
                loads.push((
                    e.spw_name(&s),
                    e.kind as i32,
                    e.index as i32,
                    sprite,
                    s,
                    (ei, si),
                ));
            }
        }
        for (name, kind, id, sprite, s, record) in loads {
            // FUN_00476e10 (@ 0x0045a242), before each load.
            self.music_pump();
            let spw = self
                .files
                .read(Folder::Spw, &name)
                .and_then(|d| Spw::parse(d).ok());
            self.event(Event::SpwLoad {
                name: name.clone(),
                found: spw.is_some(),
            });
            match spw {
                Some(spw) => {
                    self.spw_loaded = true;
                    let Some(n) = self.spw_load(&name, spw, kind, id, sprite, s) else {
                        continue;
                    };
                    if let Some(slot) = self.anim.slots.get_mut(n) {
                        slot.record = Some(record);
                    }
                    let next = self.next_state_record(record);
                    self.anim.set_next(n, next);
                    // The horse's frame kept across views (@ 0x0047c764):
                    // a slot whose id is `CHEVAL`'s object index, whatever
                    // its kind, starts at `FRAMECHEVAL`.
                    if Some(id) == self.anim.cheval {
                        let frame = self
                            .con
                            .as_deref()
                            .and_then(|c| c.var("FRAMECHEVAL"))
                            .unwrap_or(0);
                        if let Some(slot) = self.anim.slots.last_mut().filter(|s| s.id == id) {
                            slot.frame = frame;
                        }
                    }
                }
                None => log::warn!("Can't load SPW {name}"),
            }
        }
        // FUN_0047c820 (@ 0x0045a267): the chains to the next states'
        // slots.
        self.anim.link_chains();
    }

    /// FUN_004123b0 at a slot's load: the record (entity, state) of the
    /// next state of WAM record `(entity, state)`, if it has one.
    pub(crate) fn next_state_record(&self, (ei, si): (usize, usize)) -> Option<(usize, usize)> {
        let e = self.wam.entities.get(ei)?;
        let states: Vec<_> = e.state_records().collect();
        crate::anim::next_state(&states, states.get(si)?).map(|k| (ei, k))
    }

    /// A mouse move, in mickeys (relative pointer motion): the pointer,
    /// the turn speeds and the zone under the centre (the motion callback
    /// @ 0x0040c420).
    pub fn mouse_motion(&mut self, dx: i32, dy: i32) {
        if self.hold_input(media::Input::Motion(dx, dy)) {
            return;
        }
        self.move_pointer(dx, dy);
        self.look.mouse(self.camera.fpu, dx, dy);
        self.motion_pick();
    }

    /// The end of the motion callback (@ 0x0040c4df..0x0040c500): the
    /// zone under the screen centre picked again from the camera as it
    /// is, in every loop type and whatever is open (the warp frame's pick
    /// is skipped under the bag bar, the subject menu, a dialog or an
    /// overlay; this one is not).
    fn motion_pick(&mut self) {
        self.centre_zone = self.pick_centre();
    }

    /// A move of the system pointer by (dx, dy) screen pixels where the
    /// pointer is the system's (the menus: [`Engine::pointer`] places
    /// it): the turn speeds gain it and the zone under the centre is
    /// picked again, as the motion callback (@ 0x0040c420) does on every
    /// move whatever the loop type. The menu frame
    /// runs no decay, so the speeds are kept across a menu and the view
    /// swings on when it closes.
    pub fn pointer_moved(&mut self, dx: i32, dy: i32) {
        if self.hold_input(media::Input::PointerMoved(dx, dy)) {
            return;
        }
        self.look.mouse(self.camera.fpu, dx, dy);
        self.motion_pick();
    }

    /// A left button press at `now` seconds (the input callback
    /// @ 0x0040c510): a click, and a double click when it follows the
    /// previous one by less than 0.2 s, in every loop (the callback tests
    /// the loop type only for the right button).
    /// During a dialog the click goes to it: the next line (the dialog's
    /// tick reads and clears the flag, @ 0x004801d0).
    pub fn click(&mut self, now: f64) {
        if self.hold_input(media::Input::Click(now)) {
            return;
        }
        self.double = self.last_click.is_some_and(|t| now - t < 0.2);
        self.last_click = Some(now);
        let double = self.double;
        self.event(Event::Click { double });
        self.button_held = true;
        if self.loop_type == LoopType::Menu {
            if let Some(m) = self.menu.as_mut() {
                m.input.click = true;
            }
            return;
        }
        if let Some(d) = self.dialog.as_mut() {
            d.click();
            return;
        }
        self.click = true;
    }

    /// The 15 Hz task (@ 0x0040caa0) at the current clock: the counter and
    /// the flags of the animations and the cursor, the music fade step, in
    /// the dialog loop the dialog's tick and end, then the script clocks.
    pub fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        self.anim.counter = self.ticks;
        self.spw_flag = true;
        self.cursor_flag = true;
        self.frame_flag = true;
        if let Some(m) = self.menu.as_mut() {
            m.tick_flag = true;
        }
        let t = self.clock;
        self.fade_step();
        // The dialog's step and end come before the script clocks
        // (@ 0x0040caeb, 0x0040caf4, then 0x0040caf9..0x0040cb4e): a
        // section resumed by the dialog's end sees the clocks of the
        // previous tick.
        self.dialog_tick(t);
        let last = self.last_tick;
        self.last_tick = t;
        if let Some(s) = self.con.as_mut() {
            s.tick(t, last);
        }
    }

    /// In the dialog loop, the dialog's tick (@ 0x004801d0) and its end
    /// (@ 0x004808a0) when it has no line left.
    fn dialog_tick(&mut self, t: f64) {
        if self.loop_type != LoopType::Dialog {
            return;
        }
        // The tick's first call: the music state machine (the thunk
        // @ 0x0047a280, called @ 0x004801e8).
        self.music_frame();
        // The field of view takes the screen's size, not the logical one
        // (@ 0x004803e5): see `crate::display`.
        let screen = self.fov_screen();
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        let line = d.current();
        let mut ctx = TickContext {
            files: &self.files,
            camera: &mut self.camera,
            voices: &self.voices,
            voice_volume: self.voice_volume,
            master: self.music.master,
            clock: t,
            screen,
            now: self.time_source.as_deref().map(|f| f as &dyn Fn() -> f64),
        };
        let going = d.tick(&mut ctx);
        if going {
            if d.current() != line {
                if let Some(l) = d.current_line() {
                    let id = l.id.clone();
                    self.event(Event::DialogLine(id));
                }
            }
            self.sync_hidden();
        } else {
            self.end_dialog();
        }
    }

    /// The start-up's seed, for a game played: the original calls
    /// `srand(time(0))` in the dialog object's static constructor
    /// (atlantis2-cd-fr-2199552 @ 0x0045daf6), then, before any `rand`
    /// call, `srand(GetTickCount())` in the SPW set-up of the start-up
    /// FUN_0049d680 (FUN_0047d740, @ 0x0047d7aa), which is the seed that
    /// counts; the front end gives its clock as `tick_count` (a run that
    /// wants its draws again gives the same). Each music start seeds it
    /// again with the 15 Hz count (@ 0x00477459, `music_open`).
    pub fn seed_rand(&mut self, tick_count: u32) {
        self.rand = Rand::new(tick_count);
    }

    /// The music's volume and fade, its arithmetic under the process's
    /// current x87 control word (the camera's).
    pub(crate) fn music_mut(&mut self) -> &mut crate::sound::MusicVolume {
        self.music.set_fpu(self.camera.fpu);
        &mut self.music
    }

    /// The music fade step (@ 0x00476e80) at the clock, its volume given to
    /// the music voice. The end of a music switch's fade (the next state
    /// 1 or 2) first stops the old music with FUN_004778f0
    /// (@ 0x00476f4b..0x00476f52: voice 0 stopped, the file closed and the
    /// buffer freed), so the same pass's refill finds no file
    /// (FUN_00477590 @ 0x004775ab..0x004775be) and the new music opens on
    /// the next pass.
    fn fade_step(&mut self) {
        let clock = self.clock;
        let m = self.music_mut();
        let switching = m.state == 3 && matches!(m.next, 1 | 2);
        if let Some(att) = m.step(clock) {
            self.voices.set_attenuation(crate::sound::VOICE_MUSIC, att);
        }
        if switching && self.music.state != 3 {
            self.voices.stop(crate::sound::VOICE_MUSIC);
            self.player.stream.close();
        }
    }

    /// The scheduler's clock, seconds.
    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// Moves the clock to `now` without the scheduler: for the harnesses
    /// that run the 15 Hz task themselves ([`Engine::tick`]), as the
    /// original's emulated runs the goldens come from do.
    pub fn set_time(&mut self, now: f64) {
        self.clock = now;
    }

    /// Moves the clock to `now` (seconds: the scheduler's time of a pass,
    /// @ 0x00584a0a..0x00584a1a) and finds whether the 15 Hz task is due in
    /// this pass, as the scheduler FUN_00584a00 does: due when `now` is past
    /// its next time (strictly, @ 0x00584a2e..0x00584a41), run at most once
    /// a pass, its next time then `now` + its period (the smaller of that
    /// and its end, DBL_MAX, @ 0x00584ad0..0x00584af0; the sum under the
    /// x87 control word in force after the run). No catch-up: a late pass
    /// delays every later tick. Its first run is the first pass after the
    /// start (FUN_00584960: next time = the start).
    ///
    /// The due task runs after the pass's frame ([`Engine::pass`]), as in
    /// the original: the frame task's next time is the previous pass's
    /// time, earlier in the time-ordered queue than a due 15 Hz task's, so
    /// the frame dispatcher runs first (the scheduler's golden: `F` before
    /// `T` in every pass). A tick still pending when the clock moves on (a
    /// pass without a frame) runs first, at its own pass's time.
    ///
    /// A music copy is a loop inside the task that started it
    /// (`CopyMusikToDrive` @ 0x00479480: the please-wait page's frame and
    /// the flip per half block, no scheduler call; `engine/media.rs`):
    /// its passes do not reach the scheduler. The pass that started it
    /// goes on after its last frame (a 15 Hz task due in that pass runs
    /// then), its next time counted from that pass's time.
    /// A real-time clock (seconds, any origin) for what the original
    /// times within a tick with FUN_004c3440 (a dialog line's start,
    /// read after its video and voice are loaded, @ 0x00460fa5). Without
    /// one (the tests) no time passes within a tick.
    pub fn set_time_source(&mut self, now: Option<Box<dyn Fn() -> f64 + Send>>) {
        self.time_source = now;
    }

    pub fn set_clock(&mut self, now: f64) {
        if self.copying() {
            self.clock = now;
            return;
        }
        self.run_due_tick();
        self.clock = now;
        self.pass_time = now;
        self.tick_due = now > self.next_tick;
    }

    /// The 15 Hz task when it is due in this pass, then its next time;
    /// held during a music copy.
    pub(crate) fn run_due_tick(&mut self) {
        if self.copying() {
            return;
        }
        if std::mem::take(&mut self.tick_due) {
            self.tick();
            self.next_tick = self.camera.fpu.add(self.pass_time, TICK);
        }
    }

    /// The world's dialog texts (`MONDE`'s world change, @ 0x0047fe50) and
    /// the subtitle font (`AtlFont_MainInit` @ 0x00404140).
    fn load_world_texts(&mut self, monde: i32) {
        self.dial_script = World::of_monde(monde).and_then(|w| {
            DialogScript::load(&self.files, w, self.camera.fpu)
                .map_err(|e| log::warn!("dialog scripts: {e}"))
                .ok()
        });
        if self.font.is_none() {
            let font_txt = self
                .files
                .read(Folder::Loc, "Font.txt")
                .map(|d| FontTxt::parse(&d));
            let load = |id: &str| SubtitleFont::load(&self.files, font_txt.as_ref()?, id);
            self.font = load("AtlFT_Dialog");
            self.popup_font = load("AtlFT_POPUP");
            self.big_font = load("AtlFT_Big_Default");
            if self.font.is_none() {
                log::warn!("loc\\Font.txt or its font missing: no subtitles");
            }
        }
    }

    /// `/set(dial=N)`: `AtlDial_start` (@ 0x0047ff60), a running dialog
    /// stopped first; the loop type 2 (the previous one kept); the views'
    /// angles are saved; then the music fades to 16 % (`SetVariables`
    /// @ 0x004818f0, at 0x004826ce: after the start, whether it worked or
    /// not; a failed start first resets the dialog flag and asks for
    /// 100 %, @ 0x00480098).
    pub fn start_dialog(&mut self, number: u32) -> Result<(), DialogError> {
        if self.dialog.is_some() {
            log::warn!("SetVariables : AtlDial_start : a dialog is running");
            self.stop_dialog();
        }
        let out = self.dial_open(number);
        self.music_mut().set_percent(16);
        out
    }

    /// `AtlDial_start` (@ 0x0047ff60) itself: the dialog loop, or the
    /// failure's reset (the music asked back to 100 %).
    pub(crate) fn dial_open(&mut self, number: u32) -> Result<(), DialogError> {
        self.music.in_dialog = true;
        // Without the world's dialog scripts the initialisation fails as a
        // missing dialog does (@ 0x00480098): the same reset follows.
        let result = match self.dial_script.as_ref() {
            Some(script) => Dialog::initialise(
                number,
                script,
                &self.files,
                &mut self.rand,
                self.renderer.variant,
                self.camera.fpu,
            ),
            None => Err(DialogError::NoFile("the world's dialog scripts".into())),
        };
        let out = match result {
            Ok(mut d) => {
                let (y, p) = self.camera.angles();
                d.saved_yaw = y;
                d.saved_pitch = p;
                self.dialog = Some(d);
                if self.loop_type != LoopType::Dialog {
                    self.dialog_prev_loop = self.loop_type;
                }
                self.set_loop_type(LoopType::Dialog);
                self.dialog_mode(number);
                Ok(())
            }
            Err(e) => {
                self.music.in_dialog = false;
                self.music_mut().set_percent(100);
                // AtlDial_start set the loop type 2, then the previous one
                // back (@ 0x0047ff7a, 0x0047ffd6): the camera set again
                // for it (centre and 76°, FUN_00402960).
                self.set_loop_type(self.loop_type);
                Err(e)
            }
        };
        self.event(Event::DialogStart {
            number,
            started: out.is_ok(),
        });
        out
    }

    /// The end of the dialog (@ 0x004808a0): the music back to 100 %, the
    /// previous loop type back, then the script section the dialog
    /// interrupted goes on (`CLICPERSO` = 0, `SUJET` = −2 first).
    /// The click flag @ 0x006569c9 is the game's: a click no dialog tick
    /// has taken (Escape, which ends the dialog from the key callback
    /// @ 0x0047635c, before the next tick) is left set, and the next warp
    /// frame takes it as a click on the world (0x004808a0 does not clear
    /// it; only the script section it resumes may, by its own lines).
    pub fn end_dialog(&mut self) {
        if self.dialog.as_mut().is_some_and(|d| d.take_click()) {
            self.click = true;
        }
        let running = self.dialog.is_some();
        self.stop_dialog();
        if running {
            self.with_script(|s, h| s.dialog_ended(h));
        }
    }

    /// The end of the dialog without the script's part (the host's part
    /// of a dialog stopped by another `dial`, whose script part the
    /// script runs itself).
    pub(crate) fn stop_dialog(&mut self) {
        // The screen's size (@ 0x0048096e).
        let screen = self.fov_screen();
        if let Some(mut d) = self.dialog.take() {
            d.end(&mut self.camera, &self.voices, screen);
            self.set_loop_type(self.dialog_prev_loop);
            self.event(Event::DialogEnd);
        }
        self.sync_hidden();
        self.music.in_dialog = false;
        self.music_mut().set_percent(100);
    }

    /// The running dialog.
    pub fn dialog(&self) -> Option<&Dialog> {
        self.dialog.as_ref()
    }

    /// The dialog played over a film (`cinema=N,M`), while it plays.
    pub fn film_dialog(&self) -> Option<&Dialog> {
        self.film_dialog.as_ref()
    }

    pub fn dialog_mut(&mut self) -> Option<&mut Dialog> {
        self.dialog.as_mut()
    }

    /// The world's dialog scripts.
    pub fn script(&self) -> Option<&DialogScript> {
        self.dial_script.as_ref()
    }

    /// The subtitle font.
    pub fn subtitle_font(&self) -> Option<&SubtitleFont> {
        self.font.as_ref()
    }

    /// The `startmusik` list the music player draws the next track from
    /// at the end of one (`Interp_MusikScript` @ 0x006d0444).
    pub fn music_list(&self) -> &[u8] {
        &self.player.list
    }

    /// The sound voices, for the sound output to mix.
    pub fn voices(&self) -> &Voices {
        &self.voices
    }

    /// [`Engine::pass`] on the surface the frame is drawn on (the logical
    /// size, [`Engine::width`] x [`Engine::height`]).
    pub(crate) fn pass_surface(&mut self, mut out: Option<&mut [u16]>) {
        self.centre_draws.clear();
        self.ui_draws.clear();
        self.hd_pass_start();
        // A music copy holds the game under the please-wait page
        // (`engine/media.rs`).
        if self.copying() {
            self.copy_pass(out.as_deref_mut());
            self.hd_pass_end(out.as_deref());
            self.frame_flag = false;
            return;
        }
        // A disc asked for and not found: the CD page.
        self.open_cd_page();
        // The music state machine (@ 0x00476fc0, called @ 0x0049ce32),
        // then the end of a `NEWSOUND` (@ 0x0049ce37).
        self.music_frame();
        self.new_sound_end();
        match self.loop_type {
            LoopType::Warp => self.warp_pass(out.as_deref_mut()),
            LoopType::Video => self.video_pass(out.as_deref_mut()),
            LoopType::Dialog => self.dialog_pass(out.as_deref_mut()),
            LoopType::Menu => self.menu_pass(out.as_deref_mut()),
            LoopType::Message => self.message_pass(out.as_deref_mut()),
            LoopType::Picture => self.picture_pass(out.as_deref_mut()),
            LoopType::Canoe => self.canoe_pass(out.as_deref_mut()),
        }
        self.hd_pass_end(out.as_deref());
        // Every case of the dispatcher ends with the 15 Hz flag cleared
        // (@ 0x0049ce56 .. 0x0049cf29).
        self.frame_flag = false;
        self.check_fatal();
    }

    /// `AtlSpw_load` (FUN_0047c4e0): a slot for an entity state of the
    /// view (the place animations' and the souls' loads), its index
    /// returned. A full table (0x22 slots) is the original's fatal error
    /// (@ 0x0047c566..0x0047c575, `AtlSpw_load(): n>MAX_SPW_VISIBLES for
    /// :%s`): the reporter's emergency save and quit, and no slot (the
    /// load returns @ 0x0047c583). The shipped views never fill it.
    pub fn spw_load(
        &mut self,
        name: &str,
        spw: atlantis2_data::spw::Spw,
        kind: i32,
        id: i32,
        object_sprite: i32,
        state: atlantis2_data::wam::EntityState,
    ) -> Option<usize> {
        if self.anim.slots.len() >= crate::anim::MAX_SLOTS {
            self.engine_fatal(format!("AtlSpw_load(): n>MAX_SPW_VISIBLES for :{name}"));
            return None;
        }
        let n = self.anim.slots.len();
        self.anim.load(name, spw, kind, id, object_sprite, state);
        Some(n)
    }

    /// A fatal error found by the engine (a caller of FUN_00480cd0
    /// outside the interpreter): recorded on the scripts, which stop on
    /// it, for [`Engine::check_fatal`]; while a script line runs (the
    /// interpreter is out), kept for that line to stop on
    /// ([`crate::script::Host::take_fatal`]).
    pub(crate) fn engine_fatal(&mut self, msg: String) {
        match self.con.as_mut() {
            Some(s) => {
                s.fail(msg);
                self.check_fatal();
            }
            None => {
                log::error!("{msg}");
                self.pending_fatal.get_or_insert(msg);
            }
        }
    }

    /// The fatal error reporter FUN_00480cd0 (atlantis2-cd-fr-2199552
    /// @ 0x00480cd0) once the scripts recorded a fatal error (theirs, or a
    /// puzzle's, which they stop on): the message logged; when a view is
    /// current (@ 0x006d85d4 ≠ 0, @ 0x00480dc8..0x00480dd1: the scripts'
    /// current view, which a place load forgets, so a deferred place
    /// change to a view the new file lacks only quits) the emergency
    /// save, player 9 slot 8
    /// (`save\ATL09_08.SAV`, @ 0x00480dd3..0x00480ddc, a player the menu
    /// never lists); then the game quits (FUN_0049d960 → FUN_005853e0(0),
    /// whose exit hook writes `atlant2.cfg`: the front end's quit). Once.
    pub(crate) fn check_fatal(&mut self) {
        if self.fatal_reported {
            return;
        }
        let Some(msg) = self.con.as_ref().and_then(|s| s.fatal.clone()) else {
            return;
        };
        self.fatal_reported = true;
        log::error!("fatal error: {msg}: emergency save and quit");
        if self.con.as_ref().is_some_and(|s| s.current_view.is_some()) {
            self.player_number = 9;
            self.save_slot(8);
        }
        self.quit_requested = true;
        self.event(Event::Fatal(msg));
    }

    /// `ViewBigSpr` (FUN_0048c9d0): loop type 11 (the previous one is not
    /// kept: the end goes back to the panorama); a bank still loaded is
    /// freed with the original's warning; the bank named by the value up
    /// to `)`, a CR or 63 characters, loaded from `spr\` (FUN_0047ba80).
    /// The section goes on at once.
    pub(crate) fn open_picture(&mut self, value: &str) {
        self.set_loop_type(LoopType::Picture);
        if self.picture.take().is_some() {
            log::warn!("ViewBigSpr_Start() : bank non NULL");
        }
        let name: String = value
            .chars()
            .take_while(|&c| !matches!(c, ')' | '\r' | '\0'))
            .take(63)
            .collect();
        self.picture = self.load_bank(name.as_bytes());
        let found = self.picture.is_some();
        self.event(Event::Picture { name, found });
    }

    /// The picture loop (FUN_0048ca50): the panorama as FUN_0045a930
    /// draws it (the cube and the place animations, their step), frame 0
    /// of the picture at the screen centre (`AtlSpr_Aff` mode 0, its hot
    /// spot there), the flip; a click goes back to the panorama (loop type
    /// 0), the bank freed, the click cleared, the turn speeds stopped
    /// (FUN_0040c680).
    fn picture_pass(&mut self, out: Option<&mut [u16]>) {
        if let Some(out) = out {
            let (w, h) = (self.renderer.width(), self.renderer.height());
            self.draw_scene(out);
            if let Some(bank) = &self.picture {
                bank.draw(
                    &mut Target::screen(out, w, h),
                    Some(w as i32 / 2),
                    h as i32 / 2,
                    0,
                );
            }
        } else if self.renderer.variant == Variant::PII && !self.faces[0].is_empty() {
            self.camera.fpu = Fpu::Chop;
            self.renderer.fpu = Fpu::Chop;
        }
        self.anim_tick();
        if self.click {
            self.set_loop_type(LoopType::Warp);
            self.picture = None;
            self.click = false;
            self.look.stop();
            self.event(Event::PictureEnd);
        }
    }

    /// `MESSAGE_CLIC` (FUN_00476790 with 0, from SetVariables
    /// @ 0x004839f2): only from the panorama, which becomes loop type 10
    /// (its camera set again, FUN_00402960(1)); the id kept, the end at
    /// tick + 30 (`ftol(2.0 × 15.0 + tick)`). In loop type 10 the click is
    /// dropped instead; other loop types ignore it. The section goes on
    /// at once.
    pub(crate) fn open_message(&mut self, value: &[u8]) {
        match self.loop_type {
            LoopType::Warp => {}
            LoopType::Message => {
                self.click = false;
                return;
            }
            _ => return,
        }
        self.set_loop_type(LoopType::Message);
        let id = crate::message::id_of(value);
        let end = (f64::from(2.0f32 * 15.0f32) + f64::from(self.ticks as i32)) as i32;
        let (found, _) = crate::message::lookup(&self.messages, &id);
        self.event(Event::Message {
            id: String::from_utf8_lossy(&id).into_owned(),
            found,
        });
        self.message = Some((id, end));
    }

    /// The message loop (FUN_00476860): the panorama as FUN_0045a930
    /// draws it (the place animations drawn and stepped, the web in its
    /// mode; no turn), the text over it ([`crate::message`]), the flip;
    /// then a click, or a tick past the end, goes back to the panorama
    /// (loop type 0): the click cleared, the turn speeds stopped
    /// (FUN_0040c680).
    fn message_pass(&mut self, mut out: Option<&mut [u16]>) {
        self.dialog_scene(out.as_deref_mut());
        if let (Some(out), Some((id, _)), Some(font)) =
            (out, self.message.as_ref(), self.big_font.as_ref())
        {
            let (w, h) = (self.renderer.width(), self.renderer.height());
            let (found, text) = crate::message::lookup(&self.messages, id);
            let calls =
                crate::message::layout(&text, found, |b| font.extent(b), w as i32, h as i32);
            self.hd
                .texts_mut()
                .draw(crate::hd::TextFont::Big, font, out, w, h, &calls);
        }
        let end = self.message.as_ref().map_or(0, |m| m.1);
        if self.click || (end != 0 && end < self.ticks as i32) {
            self.set_loop_type(LoopType::Warp);
            self.message = None;
            self.click = false;
            self.look.stop();
            self.event(Event::MessageEnd);
        }
    }

    /// The message shown (`MESSAGE_CLIC`): its text and whether
    /// `Messages.txt` holds its id.
    pub fn message(&self) -> Option<(bool, Vec<u8>)> {
        let (id, _) = self.message.as_ref()?;
        Some(crate::message::lookup(&self.messages, id))
    }

    /// The picture of `ViewBigSpr` shown, if any.
    pub fn picture(&self) -> Option<&SprBank> {
        self.picture.as_ref()
    }

    /// The cube with the place animations drawn on its faces, nothing
    /// picked (FUN_0045a930's drawing).
    fn draw_scene(&mut self, out: &mut [u16]) {
        if self.faces[0].is_empty() {
            out.fill(0);
            return;
        }
        let centre = self.camera.texel(self.camera.cx, self.camera.cy);
        let (dirty, _) = self.anim.draw(&mut self.work, centre, false);
        let (m, p) = (self.camera.matrix(), self.camera.projection());
        self.renderer.fpu = self.camera.fpu;
        self.renderer.render(&self.work, &m, p, out);
        self.camera.fpu = self.renderer.fpu;
        self.hd_scene(out, &m, p);
        restore(&mut self.work, &self.faces, &dirty);
    }

    /// The dialog loop (the dispatcher's loop type 2, @ 0x0049ce71, and
    /// FUN_00480840) by the kind of the current line (@ 0x004616f0): no
    /// line (−1), nothing; a head line (0) and a `voixoff` line (1, which
    /// turns first, FUN_0040c6a0), the panorama as FUN_0045a930 draws it
    /// (the place animations drawn and stepped, the web in its mode) then
    /// the dialog frame over it; a `voixoff0` line (2), the same panorama,
    /// then FUN_00475320's dowsing rod and overlays (@ 0x0049ce80..
    /// 0x0049ce8a), then the dialog frame (its subtitles: FUN_00461430
    /// draws a head only for kind 0); a `cinema` line (3), the dialog
    /// frame alone. No cursor and no centre marker.
    fn dialog_pass(&mut self, mut out: Option<&mut [u16]>) {
        self.frame();
        let kind = self.dialog.as_ref().map_or(-1, Dialog::kind);
        if kind < 0 {
            // The dispatcher's case 2 then skips AutoBlit and the flip
            // (@ 0x0049cea6..0x0049cea9): at 800 x 600 the screen keeps
            // the last frame shown, not the 640 x 480 surface enlarged.
            self.display.shown = false;
            return;
        }
        if kind != 3 {
            self.dialog_scene(out.as_deref_mut());
        }
        if kind == 2 {
            self.rod_frame();
            if self.overlays.any() {
                self.overlay_draw();
            }
        }
        if let Some(out) = out {
            let (w, h) = (self.renderer.width(), self.renderer.height());
            if kind == 2 {
                self.paint_ui(out, w, h);
            }
            self.draw_dialog_frame(out);
        }
    }

    /// FUN_0045a930 in the dialog loop: the place animations drawn into
    /// the faces with the sprite under the centre recorded (FUN_0045b040:
    /// the cursor state and, on a click, the slot), the cube rendered into
    /// `out` (`None`: no pixels, but the control word warpPII leaves), the
    /// web drawn in its mode (FUN_00491b30), then the animations' 15 Hz
    /// step (FUN_0047d7f0 @ 0x0045a9c7).
    fn dialog_scene(&mut self, out: Option<&mut [u16]>) {
        if self.faces[0].is_empty() {
            if let Some(out) = out {
                out.fill(0);
            }
        } else {
            let dirty = self.draw_slots();
            match out {
                Some(out) => {
                    let (m, p) = (self.camera.matrix(), self.camera.projection());
                    self.renderer.fpu = self.camera.fpu;
                    self.renderer.render(&self.work, &m, p, out);
                    self.camera.fpu = self.renderer.fpu;
                    self.hd_scene(out, &m, p);
                    self.web_draw(Some(out));
                }
                None => {
                    if self.renderer.variant == Variant::PII {
                        self.camera.fpu = Fpu::Chop;
                        self.renderer.fpu = Fpu::Chop;
                    }
                    self.web_draw(None);
                }
            }
            restore(&mut self.work, &self.faces, &dirty);
        }
        self.anim_tick();
    }

    /// The place animations' 15 Hz step (FUN_0047d7f0, on its flag), the
    /// horse's frame kept in `FRAMECHEVAL`.
    fn anim_tick(&mut self) {
        if self.spw_flag && self.spw_loaded {
            self.spw_flag = false;
            if let Some(frame) = self.anim.step(&mut self.rand) {
                if let Some(s) = self.con.as_mut() {
                    s.set_var("FRAMECHEVAL", frame);
                }
            }
        }
    }

    /// The dialog loop's turn (@ 0x00480840): only a `voixoff` line turns,
    /// with the warp's own FUN_0040c6a0 (@ 0x0048085e): a move's pending
    /// turn steps (its end leaves the move to the next warp pass), else
    /// the mouse inertia and the view's limits; then the zone under the
    /// centre is picked again. Outside a dialog, the mouse look.
    pub fn frame(&mut self) {
        match self.dialog.as_ref().map(Dialog::kind) {
            None => self.look.frame(&mut self.camera),
            Some(1) => {
                self.turn_or_look();
                self.centre_zone = self.pick_centre();
            }
            Some(_) => {}
        }
    }

    /// `AtlWarp_continue` (@ 0x0045a3b0).
    fn warp_pass(&mut self, mut out: Option<&mut [u16]>) {
        // 1. FUN_0040c6a0: the turn step, or the mouse inertia and the
        // limits; then the zone under the centre. Not at all while the bag
        // bar, the subject menu, a dialog or a full-screen overlay is open
        // (@ 0x0045a3b0..0x0045a3ea; the parchment and the pause, the two
        // other flags tested, are never set in the port): a move's turn
        // waits under the open bar. The zone under the centre is then the
        // one the last mouse move picked (the motion callback picks it in
        // every case, [`Engine::mouse_motion`]).
        if !self.bar.open
            && !self.subject_menu.open
            && self.dialog.is_none()
            && !self.overlays.cover
        {
            self.turn_or_look();
            self.centre_zone = self.pick_centre();
        }
        // The overlays' clicks (@ 0x0047efd0).
        if self.overlays.any() {
            self.overlay_clicks();
        }
        // 2. The draw (@ 0x0045a9f0). Not while `NextWarpInvalide` is 2
        // (the screen frozen) nor in the frame after a zoom's end
        // (@ 0x0045a3fd..0x0045a41a); the flag is set back either way.
        // After a video, the music back to 100 % (FUN_0040bb90, called by
        // the draw only, @ 0x0045aa10): a skipped draw keeps the request.
        let frozen = self
            .con
            .as_ref()
            .is_some_and(|s| s.vars[s.keys.next_warp_invalide] == 2);
        if !frozen && !self.draw_skip {
            self.draw(out.as_deref_mut());
            if std::mem::take(&mut self.music_after_video) {
                self.music_mut().set_percent(100);
            }
        }
        self.draw_skip = false;
        // 3. The clicks and the scans, unless turning.
        if self.turn.is_none() {
            self.sprite_click();
            self.zone_click();
            if self.con.is_some() {
                self.gere_frame();
            } else if self.vars.arrivee_vue != 0 {
                // Interp_GereFrame (@ 0x00484b70): the per-view reset
                // (@ 0x00483ce0, which also drops this frame's click),
                // the hand gets `Objetenmain_NextWarp` (a script key, 0
                // without the scripts), the arrival scan, then
                // `ARRIVEEVUE` = `CLICZONE` = 0.
                self.per_view_reset();
                let vars = self.scan_vars(0);
                self.event(Event::ArrivalScan(vars));
                self.vars.arrivee_vue = 0;
                self.vars.cliczone = 0;
            }
            self.click_scan();
            // FUN_0047b390: the place sounds.
            self.place_sounds_frame();
        }
        // 4. The click flags.
        self.click = false;
        self.click_aux = 0;
        // 5. The move completes.
        if self.move_pending {
            self.complete_move();
        }
        // AtlHnm_start shows the video's first frame at once (a transition,
        // or a film a scan started).
        if let (Some(_), Some(out)) = (&self.video, out) {
            self.draw_video(out);
            self.hd_video();
        }
        // The puzzles' per-frame step (FUN_0049bfb0, @ 0x0045a5e8): every
        // warp frame while the puzzle mode is not 0, turning or not.
        if self.puzzle_mode() != 0 {
            let _ = self.puzzle_tick();
        }
        // 6.
        self.vars.cliczone = 0;
        if let Some(s) = self.con.as_mut() {
            s.vars[s.keys.cliczone] = 0;
        }
    }

    /// FUN_0040c6a0's first part: a move's turn step, or else the mouse
    /// inertia within the script's `LIMITEANGLEWARPX` / `Y` (read every
    /// frame).
    fn turn_or_look(&mut self) {
        if let Some(turn) = &mut self.turn {
            let screen = (self.renderer.width() as u32, self.renderer.height() as u32);
            let step = turn.step(&mut self.camera, &mut self.zoom, screen);
            if step.skip_draw {
                self.draw_skip = true;
            }
            if !step.going {
                self.turn = None;
                self.move_pending = true;
            }
            return;
        }
        if let Some(s) = &self.con {
            self.look.limit_x = s.vars[s.keys.limiteanglewarpx];
            self.look.limit_y = s.vars[s.keys.limiteanglewarpy];
        }
        self.look.frame(&mut self.camera);
    }

    /// The zone under the screen centre (@ 0x00458fe0) in the pick's zone
    /// list (@ 0x006d85dc, [`Engine::pick_view`]'s): that view and the
    /// zone's index.
    fn pick_centre(&self) -> Option<(u32, usize)> {
        let id = self.pick_view?;
        let view = self.wam.view(id)?;
        let d = self
            .camera
            .ray(self.camera.cx, self.camera.cy)
            .map(f64::from);
        wam::pick(&view.zones, d).map(|i| (id, i))
    }

    /// FUN_0045b040 (from FUN_0045a930, in the warp and the dialog loop):
    /// the place animations drawn into the faces, the cursor state of
    /// what is under the screen centre and, on a click, its slot. Returns
    /// the boxes drawn, to restore.
    fn draw_slots(&mut self) -> Vec<(usize, FaceBox)> {
        let centre = self
            .forced_centre
            .or_else(|| self.camera.texel(self.camera.cx, self.camera.cy));
        // The slot under the centre is recorded on a click only while the
        // bag bar is closed (FUN_0045b040 @ 0x0045b0cd).
        let (dirty, mut hit) = self
            .anim
            .draw(&mut self.work, centre, self.click && !self.bar.open);
        if !self.sprite_picks {
            hit = Default::default();
        }
        self.sprite_state = hit.cursor;
        self.sprite_hit = hit.slot;
        dirty
    }

    /// The warp draw (@ 0x0045a9f0): sprites into the faces, the cube, the
    /// faces restored, the animation step; the cursor and the centre
    /// marker; the cursor chosen for the next frame.
    fn draw(&mut self, mut out: Option<&mut [u16]>) {
        if self.faces[0].is_empty() {
            // No view entered yet (a script that has not reached `vue=`).
            if let Some(out) = out {
                out.fill(0);
            }
            return;
        }
        let dirty = self.draw_slots();
        let (w, h) = (self.renderer.width(), self.renderer.height());
        // FUN_0049a9a0 (@ 0x0045aa15): in the octopus fight's mode 6 its
        // own centre draws, instead of FUN_0045af10 and of the cursor's
        // choice; FUN_0045af10 draws nothing while the bar is open, only
        // the marker while the subject menu is.
        let octopus = self.octopus_cursor(w, h);
        let octopus_cursor = octopus.is_some();
        self.centre_draws = match octopus {
            Some(plan) => plan,
            None if self.bar.open => Vec::new(),
            None => self.centre_plan(w, h),
        };
        if let Some(out) = out.as_deref_mut() {
            let (m, p) = (self.camera.matrix(), self.camera.projection());
            self.renderer.fpu = self.camera.fpu;
            self.renderer.render(&self.work, &m, p, out);
            self.camera.fpu = self.renderer.fpu;
            self.hd_scene(out, &m, p);
            // FUN_0045a930's end in the puzzle mode 1: the web's draw
            // (FUN_00491b30), under the cursor and the marker.
            self.web_draw(Some(out));
            self.draw_centre(out, w, h);
        } else {
            if self.renderer.variant == Variant::PII {
                // warpPII leaves 0x0e7f whether or not the pixels are
                // wanted.
                self.camera.fpu = Fpu::Chop;
                self.renderer.fpu = Fpu::Chop;
            }
            self.web_draw(None);
        }
        restore(&mut self.work, &self.faces, &dirty);
        self.anim_tick();
        // The cursor for the next frame (after FUN_0045af10 drew this one),
        // unless the bar, the subject menu (or a dialog) is open.
        let zone_kind = self.centre().map(|(_, z)| z.kind);
        if !octopus_cursor
            && !self.bar.open
            && !self.subject_menu.open
            && self.dialog.is_none()
            && !self.blackbird.flag
        {
            if self.sprite_state != 0 {
                self.cursor
                    .choose(0, self.sprite_state, &mut self.cursor_flag);
            } else if self.web.hover(self.camera.fpu, &self.camera).is_some() {
                // FUN_00491450 (@ 0x0045aa65): the centre on a spider's
                // click quad (loaded, pickable; any puzzle mode) gives the
                // character cursor, frames 25..39 (@ 0x0045aa6e).
                self.cursor.choose(0x63, 2, &mut self.cursor_flag);
            } else if let Some(kind) = zone_kind {
                self.cursor.choose(kind, 0, &mut self.cursor_flag);
            } else {
                self.cursor.hide();
            }
        }
        // FUN_00475320: the dowsing rod, the overlays (the parchment never
        // opens); then the bar, the blackbird game's menu in its mode 2
        // (@ 0x0045aac4) or the subject menu, and the pointer.
        self.rod_frame();
        if self.overlays.any() {
            self.overlay_draw();
        }
        if self.bar.open && !self.subject_menu.open && self.dialog.is_none() {
            self.bag_frame();
        } else if self.blackbird.mode == 2 {
            self.blackbird_menu_draw();
            self.pointer_draw();
        } else if self.subject_menu.open {
            self.subjects_draw();
        }
        if let Some(out) = out {
            self.paint_ui(out, w, h);
        }
        // After the picture, with the menu open, the blackbird's song under
        // the pointer, then the subject menu answers this frame's click
        // (@ 0x0045ab69..0x0045ac72).
        if self.subject_menu.open {
            self.blackbird_hover();
            self.subjects_click();
        }
    }

    /// FUN_0045af10: at the screen centre (FUN_0047bfd0) the object in
    /// hand, then the cursor over it; then the 5-pixel cross of the
    /// centre marker in the colour of what is under the centre (the zone
    /// type, or a sprite).
    fn centre_plan(&self, w: usize, h: usize) -> Vec<CentreDraw> {
        let (cx, cy) = (w as i32 / 2, h as i32 / 2);
        let mut plan = Vec::new();
        // FUN_0047bfd0, not while the subject menu is open.
        if let Some((_, sprite)) = self.hand.filter(|_| !self.subject_menu.open) {
            if sprite >= 0 {
                plan.push(CentreDraw::Sprite {
                    bank: CursorBank::Objects,
                    frame: sprite,
                    x: cx,
                    y: cy,
                });
            }
        }
        // The marbles of the counting grids (their bank is not 0 while
        // the hand pair holds it: FUN_00493660 sets it only when loaded).
        if let Some(frame) = self.hand_puzzle.filter(|_| !self.subject_menu.open) {
            if frame >= 0 {
                plan.push(CentreDraw::Sprite {
                    bank: CursorBank::Puzzle,
                    frame,
                    x: cx,
                    y: cy,
                });
            }
        }
        if let Some(frame) = self.cursor.shown.filter(|_| !self.subject_menu.open) {
            plan.push(CentreDraw::Sprite {
                bank: self.cursor.bank,
                frame,
                x: cx,
                y: cy,
            });
        }
        if self.centre_marker {
            let mut argb = match self.centre().map(|(_, z)| z.kind) {
                Some(1) => 0xff00_00ff,
                Some(2) => 0xffff_0000,
                Some(k) if k > 3 && k < 1000 => 0xffff_00ff,
                _ => 0xffff_ffff,
            };
            if self.sprite_state != 0 {
                argb = 0xff00_ff00;
            }
            plan.push(CentreDraw::Line {
                from: (cx, cy - 2),
                to: (cx, cy + 2),
                argb,
            });
            plan.push(CentreDraw::Line {
                from: (cx - 2, cy),
                to: (cx + 2, cy),
                argb,
            });
        }
        plan
    }

    /// Draws [`Engine::centre_draws`].
    fn draw_centre(&self, out: &mut [u16], w: usize, h: usize) {
        for d in &self.centre_draws {
            match *d {
                CentreDraw::Sprite { bank, frame, x, y } => {
                    let bank = match bank {
                        CursorBank::Interface => self.cursor_bank.as_ref(),
                        CursorBank::Objects => self.objects_bank.as_ref(),
                        CursorBank::Puzzle => self.grids.bank(),
                        CursorBank::Menu => self.menu.as_deref().and_then(|m| m.cursor_bank()),
                    };
                    if let (Some(bank), Ok(frame)) = (bank, usize::try_from(frame)) {
                        bank.draw(&mut Target::screen(out, w, h), Some(x), y, frame);
                    }
                }
                CentreDraw::Crosshair { frame, x, y } => {
                    // FUN_0047bc40 refuses a null bank and a frame out of
                    // the bank (warnings).
                    if let (Some(bank), Ok(frame)) = (&self.octopus.bank, usize::try_from(frame)) {
                        bank.draw(&mut Target::screen(out, w, h), Some(x), y, frame);
                    }
                }
                CentreDraw::Line { from, to, argb } => {
                    // A horizontal or vertical line, end points included
                    // [INFERRED].
                    let c = rgb565(argb);
                    for x in from.0.min(to.0)..=from.0.max(to.0) {
                        for y in from.1.min(to.1)..=from.1.max(to.1) {
                            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                                out[y as usize * w + x as usize] = c;
                            }
                        }
                    }
                }
            }
        }
    }

    /// The zone the centre pointer designates (@ 0x006d85e0): one of the
    /// pick's list (the current view's, or the old view's after an entry
    /// `NextWarpInvalide` skipped). A zone picked before a real entry is
    /// not used.
    fn centre(&self) -> Option<(usize, &Zone)> {
        let (v, i) = self.centre_zone?;
        if Some(v) != self.pick_view {
            return None;
        }
        Some((i, self.wam.view(v)?.zones.get(i)?))
    }

    /// The index of the zone the centre pointer designates in the current
    /// view's list, −1 when none (or a zone of another view).
    pub fn centre_index(&self) -> i32 {
        self.centre().map_or(-1, |(i, _)| i as i32)
    }

    fn current_view(&self) -> Option<&View> {
        self.wam.view(self.view)
    }

    /// FUN_0045a650 and FUN_0045a7c0: a click on a sprite.
    fn sprite_click(&mut self) {
        let Some(n) = self.sprite_hit else { return };
        let Some(slot) = self.anim.slots.get(n) else {
            return;
        };
        let (id, click, kind, sprite) = (slot.id, slot.click, slot.kind, slot.object_sprite);
        match click {
            // Not while the bag bar is open.
            1 if self.bar.open => {}
            1 => {
                // An object to take: hidden for good, in the bag, as the
                // cursor (@ 0x0047bef0, until the next cursor choice) and
                // in the hand (@ 0x0047c0c0), its sprite in the world's
                // objects bank.
                self.vars.clicobjet = id;
                self.anim.take(n);
                if !self.bag.contains(&id) {
                    self.bag.push(id);
                }
                if self.con.is_none() && !self.own_bag.iter().any(|e| e.id == id) {
                    let world = if self.monde == 6 { 2 } else { self.monde };
                    self.own_bag.push(BagEntry {
                        sprite: sprite as u8,
                        id,
                        world,
                    });
                    let visible = crate::bag::visible_count(&self.own_bag, self.monde);
                    self.bar.taken(visible);
                }
                self.set_cursor_pair(CursorBank::Objects, sprite);
                self.vars.objet_en_main = id;
                self.hand = Some((id, sprite));
                self.hand_puzzle = None;
                self.event(Event::Take { id });
                log::info!("Objet pris en spw : {}", self.name_of(1, id));
                // The script's side: `CLICOBJET`, the show / hide table,
                // the bag, `OBJETENMAIN` and the hand.
                self.with_script(|s, h| s.take_object(h, id, sprite as u8));
            }
            3 => {
                self.vars.clicobjet = id;
                self.set_script_var(|k| k.clicobjet, id);
            }
            4 => {
                self.vars.clicperso = id;
                self.set_script_var(|k| k.clicperso, id);
            }
            _ => {}
        }
        if click == 2 {
            self.open_subjects();
            if !self.subject_menu.open {
                let section = if kind == 1 { 0 } else { 1 };
                log::debug!("{}: no subject menu", self.name_of(section, id));
            }
        }
    }

    /// FUN_0045a870, on a click with no subject menu and no bag open:
    /// `CLICPERSO` = the character under the centre (click kind 2), the
    /// click scan, then `CLICPERSO` = `CLICOBJET` = 0, `SUJET` = −2 and the
    /// click cleared.
    fn click_scan(&mut self) {
        if !self.click || self.bar.open || self.subject_menu.open {
            return;
        }
        let mut character = None;
        if let Some(slot) = self.sprite_hit.and_then(|n| self.anim.slots.get(n)) {
            if slot.click == 2 {
                self.vars.clicperso = slot.id;
                character = Some(slot.id);
            }
        }
        let vars = self.scan_vars(0);
        self.event(Event::ClickScan(vars));
        self.with_script(|s, h| s.click_scan(h, character));
        self.vars.clicperso = 0;
        self.vars.clicobjet = 0;
        self.click = false;
    }

    /// The variables a scan sees, with `DEPARTVUE` = `departvue` (set
    /// only around the departure scan).
    fn scan_vars(&self, departvue: i32) -> ScanVars {
        ScanVars {
            departvue,
            arriveevue: self.vars.arrivee_vue,
            cliczone: self.vars.cliczone,
            clicperso: self.vars.clicperso,
            clicobjet: self.vars.clicobjet,
        }
    }

    fn name_of(&self, section: u8, id: i32) -> String {
        let s = if section == 0 {
            defnames::PERSONNAGES
        } else {
            defnames::OBJETS
        };
        self.names.name(s, id as usize).map_or_else(
            || id.to_string(),
            |n| String::from_utf8_lossy(n).into_owned(),
        )
    }

    /// FUN_0049ca80: a click on the zone under the centre. When a zone
    /// was clicked, [`Event::ZoneClick`] notes `CLICZONE` as the handler
    /// leaves it.
    fn zone_click(&mut self) {
        if let Some(zone) = self.zone_click_handler() {
            self.event(Event::ZoneClick {
                zone,
                cliczone: self.vars.cliczone,
            });
        }
    }

    /// FUN_0049ca80's body: the zone clicked, if any.
    fn zone_click_handler(&mut self) -> Option<usize> {
        // In Ireland's view 73 the blackbird game's click (FUN_00495ae0)
        // comes first (@ 0x0049ca8e..0x0049cab3), whatever is open.
        if self.click && self.in_blackbird_view() {
            self.blackbird_click();
        }
        // Not while the subject menu or the bag bar is open or a dialog
        // runs (@ 0x006617b0, 0x00671ef0, 0x006cfb54).
        if !self.click || self.subject_menu.open || self.bar.open || self.dialog.is_some() {
            return None;
        }
        // The web's click on a spider (@ 0x0049caf2, FUN_00491290), with or
        // without a zone under the centre: when it takes the click, the
        // zone's is not run.
        if self.web_zone_click() {
            return None;
        }
        let (zi, zone) = self.centre().map(|(i, z)| (i, z.clone()))?;
        let keep_cliczone = self.plain_value_fixed(&zone);
        if self.sprite_hit.is_some() {
            let before = (self.vars.cliczone, self.script_cliczone());
            self.vars.cliczone = zone.value;
            self.set_script_var(|k| k.cliczone, zone.value);
            self.puzzle_hooks(zi, &zone);
            if keep_cliczone {
                self.vars.cliczone = before.0;
                if let Some(v) = before.1 {
                    self.set_script_var(|k| k.cliczone, v);
                }
            }
            return Some(zi);
        }
        let target = if zone.kind == 1 || zone.kind == 2 {
            zone.value
        } else {
            0
        };
        let vars = self.scan_vars(target);
        self.event(Event::DepartScan(vars));
        // `CtrlScenarOUT` (@ 0x00483cc0) with `DEPARTVUE` = the target;
        // `ABORTDEPART` (or a section that dropped the click) ends the
        // click there.
        let target = (zone.kind == 1 || zone.kind == 2).then_some(zone.value);
        if self.with_script(|s, h| s.departure_scan(h, target)) == Some(false) {
            return Some(zi);
        }
        if self.puzzle_hooks(zi, &zone) {
            return Some(zi);
        }
        if zone.kind > 2 && zone.kind < 88888 && !keep_cliczone {
            self.vars.cliczone = zone.value;
            self.set_script_var(|k| k.cliczone, zone.value);
        }
        match zone.kind {
            1 => self.move_setup(&zone),
            2 => self.link_setup(&zone),
            _ => {}
        }
        Some(zi)
    }

    /// Whether the Ireland fix ([`crate::BugFix::IrelandClicks`]) keeps a
    /// click on `zone` from setting `CLICZONE` to its plain value
    /// ([`irish_plain_value_zone`]).
    fn plain_value_fixed(&self, zone: &Zone) -> bool {
        self.enhancements.fixes.ireland_clicks
            && self
                .current_view()
                .is_some_and(|v| irish_plain_value_zone(v.name.as_bytes(), self.view, zone.kind))
    }

    /// The interpreter's `CLICZONE`, when the scripts run the game.
    fn script_cliczone(&self) -> Option<i32> {
        self.con.as_deref().map(|s| s.vars[s.keys.cliczone])
    }

    /// FUN_0049cbf0: a type-2 zone: the first link of the current place
    /// file's root place from the current view to the zone's value
    /// (@ 0x0049cc0b..0x0049cc18) moves to that view of the link's file
    /// (FUN_0040fc60); none: nothing.
    fn link_setup(&mut self, zone: &Zone) {
        let link = self.wam.places.first().and_then(|p| {
            p.links
                .iter()
                .find(|l| l.from_view == self.view && l.to_view as i32 == zone.value)
                .cloned()
        });
        if let Some(l) = link {
            self.change_place(&l.wam, l.to_view);
        }
    }

    /// FUN_0040fc60(file, N): with a destination from the current view to
    /// N, a deferred change (the file and N kept, the transition sprites
    /// of that pair when the current file has a view N, then the turn as
    /// the destination says, made pending at once when none is needed);
    /// without one, the file is loaded and view N entered at once
    /// (`LASTVUE` = 0, `VUE` = N, no arrival scan, no video).
    fn change_place(&mut self, name: &str, n: u32) {
        if ported_place(name).is_none() {
            log::warn!("{name}: this world is not ported yet, the game stays here");
            self.event(Event::WorldNotPorted(name.to_string()));
            return;
        }
        self.deferred_old = 0;
        let dest = self
            .current_view()
            .and_then(|v| v.destinations.iter().find(|d| d.target == n).cloned());
        self.event(Event::LinkMove {
            wam: name.to_string(),
            view: n,
            deferred: dest.is_some(),
        });
        let Some(d) = dest else {
            // @ 0x0040fc9f..0x0040fcd5.
            self.load_place(name);
            if self.wam.view(n).is_some() {
                if let Some(s) = self.con.as_mut() {
                    s.current_view = None;
                    s.set_current_view(n as i32);
                }
                self.vars.last_vue = 0;
                if let Err(e) = self.enter_view(n, self.arrival.0, self.arrival.1) {
                    log::error!("{e}");
                }
            }
            return;
        };
        // @ 0x0040fce0..0x0040fe43.
        self.deferred_old = self.view;
        if self.wam.view(n).is_some() {
            self.load_transition_sprites(self.view, n);
        }
        self.deferred_wam = Some((name.to_string(), n));
        let none = f32::from_bits(0x4479_c000);
        let pending = if d.angles_as_given != 0 {
            self.arrival = (d.end_yaw, d.end_pitch);
            !self.start_turn(d.start_yaw, d.start_pitch)
        } else {
            let mut start = (none, none);
            if d.start_yaw <= 998.0 {
                start = (d.start_yaw, d.start_pitch);
            } else if let Some((_, z)) = self.centre() {
                start = zone_aim(self.camera.fpu, &z.points);
            }
            self.arrival = if d.end_yaw <= 998.0 {
                (d.end_yaw, d.end_pitch)
            } else {
                start
            };
            if start.0 < 998.0 {
                !self.start_turn(start.0, start.1)
            } else {
                self.turn = None;
                true
            }
        };
        if pending {
            self.move_pending = true;
        }
    }

    /// `AtlWam_Load` (@ 0x0040fee0): the place file read, the entities'
    /// and zones' names resolved; the current view (@ 0x006d85d4, cleared
    /// @ 0x0040ff98), the zone under the centre and the move's next view
    /// forgotten. No view is entered (the scripts' `vue=` or a move does
    /// it; tests use [`Engine::enter_at`]).
    pub fn load_place(&mut self, name: &str) {
        self.event(Event::Wam(name.to_string()));
        match load_wam(&self.files, name) {
            Ok(mut wam) => {
                wam.apply_defnames(&self.names);
                self.wam = wam;
                self.wam_name = name.to_string();
            }
            // Fatal in the original (`Can't load WAM`).
            Err(e) => log::error!("{e}"),
        }
        if let Some(s) = self.con.as_mut() {
            s.current_view = None;
        }
        self.centre_zone = None;
        // @ 0x0040ff8e..0x0040ff9d: the picked zone and the pick's list
        // cleared.
        self.pick_view = None;
        self.next_view = None;
        // FUN_0047afc0: the place sounds freed.
        self.place_sounds_reset();
    }

    /// FUN_0047c100(old, new): the transition sprites of the move old →
    /// new (a leftover set freed first, with the original's warning): the
    /// first destination of view `old` (of the current place file) to
    /// `new` with a sprite list; for each name not hidden
    /// (FUN_00484d90), the bank `<prefix><old><new>.spr` of the entity of
    /// that name (FUN_00412410), at most 10.
    fn load_transition_sprites(&mut self, old: u32, new: u32) {
        if !self.spf.is_empty() {
            log::warn!("AtlSpr_init_spf() {} spf not cleared", self.spf.len());
            self.spf.clear();
        }
        let names: Vec<String> = self
            .wam
            .view(old)
            .and_then(|v| {
                v.destinations
                    .iter()
                    .find(|d| d.target == new && !d.sprites.is_empty())
            })
            .map(|d| d.sprites.clone())
            .unwrap_or_default();
        for name in names {
            if self.perso_hidden(&name) {
                continue;
            }
            let prefix = self
                .wam
                .entities
                .iter()
                .find(|e| e.con_name == name)
                .map(|e| e.prefix.clone())
                .unwrap_or_default();
            let file = format!("{prefix}{old:03}{new:03}.spr");
            // FUN_00476e10 (@ 0x0047c1a3), before each bank.
            self.music_pump();
            let bank = self
                .files
                .read(Folder::Spf, &file)
                .and_then(|d| SprBank::parse(&d).ok());
            self.event(Event::SpfLoad {
                name: file.clone(),
                found: bank.is_some(),
            });
            let Some(bank) = bank else {
                log::warn!("{file}: no transition sprite");
                continue;
            };
            if self.spf.len() >= 10 {
                // The fatal error reporter (@ 0x0047c1da, `nb_spf>=MAX_SPF`):
                // the emergency save and the quit ([`Engine::check_fatal`]).
                let msg = "AtlSpr_init_spf() : nb_spf>=MAX_SPF!!".to_string();
                self.with_script(|s, _| s.fail(msg));
                return;
            }
            self.spf.push(bank);
        }
    }

    /// `Interp_is_perso_hidden` (FUN_00484d90): the name as an object (or
    /// else as a character) hidden by the show / hide table (a state
    /// below 1; no row gives 2). The transition sprites' test
    /// (FUN_0047c100) and the Tezcatlipoca statue's (FUN_0049b910).
    pub(crate) fn perso_hidden(&self, name: &str) -> bool {
        let perso = self
            .names
            .id(defnames::PERSONNAGES, name.as_bytes())
            .unwrap_or(0) as i32;
        let objet = self
            .names
            .id(defnames::OBJETS, name.as_bytes())
            .unwrap_or(0) as i32;
        if (perso == 0) == (objet == 0) {
            log::warn!("Interp_is_perso_hidden(): PB avec SPF {name}");
        }
        let (id, kind) = if objet != 0 { (objet, 2) } else { (perso, 1) };
        self.anim.table.get(id, kind) < 1
    }

    /// The video's frame centred on the screen, then frame k of each
    /// transition sprite bank at its default position (FUN_0040bbb0
    /// @ 0x0040bc58 → FUN_0047c200): k the frame counter; a bank shorter
    /// than k, or a sprite larger than 640 x 480, is not drawn
    /// (FUN_0047bc40's checks).
    fn draw_video(&self, out: &mut [u16]) {
        let Some(v) = &self.video else {
            return;
        };
        let (w, h) = (self.renderer.width(), self.renderer.height());
        blit_centred(v.hnm.frame(), v.hnm.width(), v.hnm.height(), out, w, h);
        let k = v.shown as usize;
        let mut t = Target::screen(out, w, h);
        for i in self.transition_sprites_drawn(k) {
            self.spf[i].draw(&mut t, None, 0, k);
        }
    }

    /// A video frame shown, and the transition sprites drawn over it
    /// (FUN_0047c200), for the trace.
    fn video_frame_event(&mut self, k: u32) {
        self.event(Event::VideoFrame(k));
        if self.trace {
            for bank in self.transition_sprites_drawn(k as usize) {
                self.event(Event::SpfDraw { bank, frame: k });
            }
        }
    }

    /// The transition sprite banks whose frame `k` FUN_0047c200 draws
    /// (FUN_0047bc40's checks: a bank shorter than k, or a sprite larger
    /// than 640 x 480, is refused with a warning), in their order.
    pub fn transition_sprites_drawn(&self, k: usize) -> Vec<usize> {
        self.spf
            .iter()
            .enumerate()
            .filter(|(_, bank)| {
                k < bank.len() && bank.info(k).is_some_and(|i| i.w <= 640 && i.h <= 480)
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// FUN_0049cc40: the move set-up of a type-1 zone.
    fn move_setup(&mut self, zone: &Zone) {
        let fpu = self.camera.fpu;
        let target = zone.value as u32;
        // `NEXTVUE` ≠ 0: it is reset and the view its `/set` looked up is
        // kept; else the zone's view.
        let next = self.con.as_mut().and_then(|s| {
            let k = s.keys.nextvue;
            (s.vars[k] != 0).then(|| {
                s.vars[k] = 0;
                s.next_view
            })
        });
        self.next_view = match next {
            Some(v) => v.and_then(|v| self.wam.view(v as u32)).map(|v| v.id),
            None => self.wam.view(target).map(|v| v.id),
        };
        let aim = || zone_aim(fpu, &zone.points);
        if self.next_view.is_none() {
            let (y, p) = aim();
            self.start_turn(y, p);
            return;
        }
        let mut start = (999.0f32, f32::from_bits(0x4479_c000));
        let dests: Vec<_> = self
            .current_view()
            .map(|v| {
                v.destinations
                    .iter()
                    .filter(|d| d.target == target)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if !dests.is_empty() {
            for d in &dests {
                if d.angles_as_given == 0 {
                    start = if d.start_yaw <= 998.0 {
                        (d.start_yaw, d.start_pitch)
                    } else {
                        aim()
                    };
                    self.arrival = if d.end_yaw <= 998.0 {
                        (d.end_yaw, d.end_pitch)
                    } else {
                        start
                    };
                    if !self.start_turn(start.0, start.1) {
                        self.move_pending = true;
                    }
                } else {
                    start = (d.start_yaw, d.start_pitch);
                    self.arrival = (d.end_yaw, d.end_pitch);
                    // No turn needed: nothing makes the move pending (a
                    // click that does nothing, kept from the original).
                    self.start_turn(start.0, start.1);
                }
            }
            if start.0 != 999.0 {
                return;
            }
        }
        let (y, p) = aim();
        self.start_turn(y, p);
        self.arrival = (y, p);
    }

    /// FUN_0045b690: sets up a turn; false when none is needed.
    fn start_turn(&mut self, yaw: f32, pitch: f32) -> bool {
        let (turn, turning) = Turn::new(&self.camera, yaw, pitch, &self.zoom);
        self.event(Event::TurnSetup {
            yaw,
            pitch,
            turning,
        });
        self.turn = turning.then_some(turn);
        turning
    }

    /// The end of a move (@ 0x0045a3b0, move pending): the new view
    /// entered at the arrival angles, then its transition video.
    fn complete_move(&mut self) {
        self.move_pending = false;
        // A deferred change of place (@ 0x0045a487..0x0045a4e6): the file
        // loaded, its view N the next one, `NextWarpInvalide` = 0; the old
        // view is then the one kept (@ 0x00659188), the current view
        // being none after the load.
        let mut old_record = true;
        if let Some((name, n)) = self.deferred_wam.take() {
            old_record = false;
            self.load_place(&name);
            self.next_view = self.wam.view(n).map(|v| v.id);
            if self.next_view.is_none() {
                // The fatal error reporter (@ 0x0045a4cb): the quit, no
                // emergency save (the load forgot the current view).
                let msg = format!("AtlWarp_continue(): load wam {name} : vue {n} introuvable!");
                self.with_script(|s, _| s.fail(msg));
            }
            self.set_script_var(|k| k.next_warp_invalide, 0);
        }
        let Some(next) = self.next_view.take() else {
            // FUN_0045a630: only `voiles.wam` (Shamballa's fireflies) does
            // something there.
            log::debug!("move without a next view");
            self.move_end_without_view();
            return;
        };
        let old = if old_record {
            self.view
        } else {
            self.deferred_old
        };
        self.vars.last_vue = if old_record { old } else { 0 };
        self.vars.arrivee_vue = next;
        // `LASTVUE`, `VUE` and `ARRIVEEVUE` for the arrival scan of the next
        // frame.
        if let Some(s) = self.con.as_mut() {
            s.arrive(next as i32);
        }
        if let Err(e) = self.enter_view(next, self.arrival.0, self.arrival.1) {
            log::error!("{e}");
            return;
        }
        // FUN_0047c100 (@ 0x0045a54f), when the old view record is there.
        if old_record {
            self.load_transition_sprites(old, next);
        }
        let dest = self
            .wam
            .places
            .iter()
            .flat_map(|p| p.views.iter())
            .filter(|v| v.id == old)
            .find_map(|v| v.destinations.iter().find(|d| d.target == next))
            .cloned();
        // `UDADA` ≠ 0 skips the video, as a double click does.
        let udada = self.con.as_ref().and_then(|s| s.var("UDADA")).unwrap_or(0);
        if let (Some(d), false, 0) = (&dest, self.double, udada) {
            // FUN_0047a350: a `TrajSound` set before the move plays with
            // the video, the music at 20 %; voice 2 is the video's even
            // when the file does not load. The name stays until the
            // video's end.
            if let Some(name) = self.traj_sound.clone() {
                self.music_mut().set_percent(20);
                self.video_owns_voice2 = true;
                self.sound_handle = self.table_load(&name, None);
            }
            // The name is used as a printf format by the original; when
            // the video cannot start, FUN_0047b280 (@ 0x0045a5b2).
            if !self.start_video(&d.video.clone()) {
                self.place_sounds_after_video();
            }
        }
        if self.sprite_hit.is_none() {
            // FUN_0047bf40: the hand emptied.
            self.drop_hand();
        }
    }

    /// `AtlHnm_start` (@ 0x0040bf60): opens the video, shows its first
    /// frame at once and switches to the video loop; false (a cut) when the
    /// file is on no disc or is not a video.
    fn start_video(&mut self, name: &str) -> bool {
        if self.loop_type == LoopType::Video {
            log::warn!("AtlHnm_start({name}) : deja en AtlMain_loop_HNM");
            return false;
        }
        // FUN_00476e10 (@ 0x0040bfa7), before the open.
        self.music_pump();
        let opened = self
            .files
            .locate_shared(Folder::Hnm, name)
            .and_then(|(src, path)| crate::film_file::open(src, path))
            .and_then(|d| HnmVideo::new(d).ok());
        let Some(mut hnm) = opened else {
            self.event(Event::VideoStart {
                name: name.to_string(),
                frames: None,
            });
            log::info!("{name}: no video, a cut");
            // The music back to 100 % (outside a dialog). The sound loaded
            // for the video and the flag stay: the next video plays it.
            if self.dialog.is_none() {
                self.music_mut().set_percent(100);
            }
            return false;
        };
        let frames = hnm.frame_count();
        self.event(Event::VideoStart {
            name: name.to_string(),
            frames: Some(frames),
        });
        // FUN_0047b030: the place sounds' listener steps.
        self.place_sounds_video_start(frames);
        // When voice 2 is the video's (@ 0x0040c002), the sound loaded for
        // it (a film's track, a `TrajSound`) starts on voice 2
        // (FUN_0047a650(id, 2): what voice 2 played stopped, the effects
        // volume); entry −1 plays nothing.
        if self.video_owns_voice2 {
            self.sound_play(self.sound_handle, crate::sound::VOICE_EFFECTS);
        }
        let end = !matches!(hnm.next_frame(), Some(Ok(_))) || hnm.frames_decoded() >= frames;
        self.video_frame_event(0);
        self.video = Some(Video {
            hnm,
            name: name.to_string(),
            prev: self.loop_type,
            tick: self.ticks,
            end,
            shown: 0,
        });
        self.set_loop_type(LoopType::Video);
        // FUN_00476e10 (@ 0x0040c01e), the start's last call.
        self.music_pump();
        true
    }

    /// `AtlMain_loop_HNM` (@ 0x0040c060): a new frame at each 15 Hz tick;
    /// the end, a click or a double click ends it.
    fn video_pass(&mut self, mut out: Option<&mut [u16]>) {
        let Some(v) = &self.video else {
            self.set_loop_type(LoopType::Warp);
            return;
        };
        let new_tick = v.tick != self.ticks;
        if new_tick {
            // The loop's own pass of the music state machine (the thunk
            // @ 0x0047a280, called @ 0x0040c071 on a new tick), after the
            // dispatcher's of the same pass.
            self.music_frame();
        }
        let Some(v) = &mut self.video else {
            return;
        };
        let mut shown = None;
        if new_tick {
            v.tick = self.ticks;
            if !v.end {
                match v.hnm.next_frame() {
                    Some(Ok(_)) => {
                        v.shown = v.hnm.frames_decoded() - 1;
                        shown = Some(v.shown);
                    }
                    _ => v.end = true,
                }
                if v.hnm.frames_decoded() >= v.hnm.frame_count() {
                    v.end = true;
                }
            }
        }
        // The original's loop draws on its new ticks only (@ 0x0040c068);
        // the port also redraws the frame between them, the same pixels,
        // except under a film's dialog, which is drawn once per tick.
        let end = v.end;
        if new_tick || self.film_dialog.is_none() {
            if let Some(out) = out.as_deref_mut() {
                self.draw_video(out);
                self.hd_video();
            }
        }
        if let Some(k) = shown {
            self.video_frame_event(k);
        }
        // `cinema=N,M`: the dialog's step after each frame (FUN_00480830,
        // FUN_00480840): its lines and subtitles over the film. On the
        // surface alone where that comes after the frame's enlargement.
        let out = if self.film_subtitles_unseen() {
            None
        } else {
            out
        };
        self.film_dialog_step(new_tick, out);
        if !new_tick {
            return;
        }
        if !end && !self.click && !self.double {
            // FUN_0047b090: the place sounds along the video.
            self.place_sounds_video_frame();
            return;
        }
        self.finish_video();
    }

    /// Whether a film's subtitles stay off the screen: at 800 x 600, in
    /// the builds that draw them after the film frame's enlargement
    /// (FUN_00402c30 @ 0x0040bc65, FUN_00480840 @ 0x0040c08e), on the 640
    /// x 480 surface the next frame covers, unless the bug fix shows them.
    fn film_subtitles_unseen(&self) -> bool {
        self.display_large()
            && self.renderer.width() == crate::display::SMALL_W
            && !self.files.build().film_subtitles_blitted
            && !self.enhancements.fixes.film_subtitles
    }

    /// The start-up intro (FUN_0049d9c0), the last step of the original's
    /// start-up after the player menu is built ([`Engine::boot`] then
    /// [`Engine::open_player_menu`]): `intro%02d.hnm` from 00, each with
    /// its `intro%02d.apc` on voice 2, the next one at the end of each
    /// (a click ends one, a double click all: its flag stays set), until a
    /// file the current disc does not have; then the loop type the first
    /// started from (the menu) is back. Played at every start.
    pub fn start_intro(&mut self) {
        self.intro_playing = true;
        let n = self.intro_next;
        // One pass of the music player (the thunk @ 0x0047a280), the
        // sound loaded (FUN_0047a320), `AtlHnm_start`.
        self.music_frame();
        self.video_track(&format!("intro{n:02}.apc"));
        if self.start_video(&format!("intro{n:02}.hnm")) {
            self.intro_next += 1;
        } else {
            self.intro_playing = false;
            self.intro_next = 1;
        }
    }

    /// Whether the start-up intro plays.
    pub fn intro_playing(&self) -> bool {
        self.intro_playing
    }

    /// The video playing: its file name and the frames shown.
    pub fn video_playing(&self) -> Option<(&str, u32)> {
        self.video
            .as_ref()
            .map(|v| (v.name.as_str(), v.hnm.frames_decoded()))
    }

    /// Ends the video at once, as a click does (a testing aid).
    pub fn end_video(&mut self) {
        if self.video.is_some() {
            self.finish_video();
        }
    }

    /// The end of the video loop (@ 0x0040c060, FUN_0040bae0): the click
    /// flag cleared (not the double click's, @ 0x0040c0c7), the loop type
    /// the video started from back.
    fn finish_video(&mut self) {
        self.click = false;
        // FUN_0047c240 (@ 0x0040c0e1): the transition sprites freed.
        self.spf.clear();
        let prev = self.video.take().map_or(LoopType::Warp, |v| v.prev);
        self.set_loop_type(prev);
        self.event(Event::VideoEnd);
        // FUN_0040bae0: when voice 2 is the video's (@ 0x006d168d), voice
        // 2 stopped and the sound freed (FUN_0047a3d0: entry −1 stops
        // nothing) and the `TrajSound` name cleared (FUN_0047a380);
        // otherwise what voice 2 plays (a `NEWSOUND`) goes on. The next
        // warp draw asks for the music at 100 % (the loop type is still
        // the video's here, so never the dialog's 2); a dialog played over
        // the film ends with it (FUN_00480a40).
        self.video_sound_end();
        self.music_after_video = true;
        // The intro's next file (@ 0x0040c0ee), in place of the place
        // sounds after a film (FUN_0047b280).
        if self.intro_playing {
            self.start_intro();
        } else {
            // FUN_0047b280: the old view's place sounds dropped.
            self.place_sounds_after_video();
        }
        if let Some(mut d) = self.film_dialog.take() {
            d.remove(&self.voices);
        }
        // FUN_00476e10 (@ 0x0040c108).
        self.music_pump();
        // The section the film interrupted goes on.
        self.with_script(|s, h| s.video_ended(h));
    }

    /// FUN_0047a320: a film's or an intro's track loaded for the next
    /// video; voice 2 is the video's only when it loaded.
    pub(super) fn video_track(&mut self, apc: &str) {
        self.sound_handle = self.table_load(apc, None);
        self.video_owns_voice2 = self.sound_handle != -1;
        if self.sound_handle == -1 {
            log::info!("{apc}: no sound track");
        }
    }

    /// FUN_0040bae0's sound part: voice 2 stopped, the video's sound
    /// freed, the flag and the `TrajSound` name cleared, only when voice 2
    /// is the video's.
    fn video_sound_end(&mut self) {
        if !std::mem::take(&mut self.video_owns_voice2) {
            return;
        }
        // FUN_0047a3d0: FUN_0047aa30(handle, 2), which stops voice 2 only
        // when the entry is loaded.
        self.sound_free(self.sound_handle, crate::sound::VOICE_EFFECTS);
        self.traj_sound = None;
    }

    /// `NEWSOUND` (FUN_0047a290): only when the file is there; while voice
    /// 2 plays, the entry the handle names is freed first (and voice 2
    /// stopped); the file loaded into the table (its entry the new
    /// handle), played on voice 2, the flag set.
    pub(super) fn new_sound(&mut self, apc: &str) {
        if self.files.read_current(Folder::Apc, apc).is_none() {
            return;
        }
        if self.voices.is_playing(crate::sound::VOICE_EFFECTS) {
            self.sound_free(self.sound_handle, crate::sound::VOICE_EFFECTS);
        }
        self.sound_handle = self.table_load(apc, None);
        self.sound_play(self.sound_handle, crate::sound::VOICE_EFFECTS);
        self.newsound_on = true;
    }

    /// FUN_0047a2f0, on every dispatcher pass after the music state
    /// machine (@ 0x0049ce37): a `NEWSOUND`'s entry freed once voice 2 is
    /// silent (the handle's, whoever loaded it last).
    fn new_sound_end(&mut self) {
        if self.newsound_on && !self.voices.is_playing(crate::sound::VOICE_EFFECTS) {
            self.sound_free(self.sound_handle, crate::sound::VOICE_EFFECTS);
            self.newsound_on = false;
        }
    }

    /// [`Engine::render`] on the surface the frame is drawn on (the
    /// logical size, [`Engine::width`] x [`Engine::height`]): the
    /// cube with the place animations as FUN_0045a930 draws it (no cursor,
    /// no centre marker, no step), or the video's frame. In a dialog (the
    /// loop type 2, @ 0x0049ce71, and @ 0x00480840): nothing before its
    /// first line; the panorama for a head, `voixoff` or `voixoff0` line
    /// (with the overlays of the last pass for `voixoff0`), then the
    /// dialog frame over it; for a `cinema` line the subtitles over what
    /// `out` holds.
    pub fn render_surface(&mut self, out: &mut [u16]) {
        self.hd_pass_start();
        self.render_frame(out);
        self.hd_pass_end(Some(out));
    }

    /// [`Engine::render`]'s drawing.
    fn render_frame(&mut self, out: &mut [u16]) {
        let (w, h) = (self.renderer.width(), self.renderer.height());
        let kind = self.dialog.as_ref().map(Dialog::kind);
        if kind == Some(-1) {
            return;
        }
        if let (Some(_), None) = (&self.video, kind) {
            self.draw_video(out);
            self.hd_video();
            return;
        }
        if self.faces[0].is_empty() {
            out.fill(0);
        } else if matches!(kind, None | Some(0..=2)) {
            self.draw_scene(out);
        }
        if kind == Some(2) {
            self.paint_ui(out, w, h);
        }
        self.draw_dialog_frame(out);
    }

    /// The dialog frame (@ 0x00461430) over `out`: the head of a head
    /// line, the subtitles.
    fn draw_dialog_frame(&mut self, out: &mut [u16]) {
        let (w, h) = (self.renderer.width(), self.renderer.height());
        let active = self.hd_active();
        if let Some(d) = self.dialog.as_mut() {
            let (hd, texts) = self.hd.frame_parts(active);
            let mut frame = FrameContext {
                clock: self.clock,
                rand: &mut self.rand,
                font: self.font.as_ref(),
                subtitles: self.subtitles,
                screen: (w, h),
                fpu: self.camera.fpu,
                hd,
                texts: Some(texts),
            };
            d.draw(out, &mut self.zbuf, &mut frame);
            let fpu = d.fpu();
            self.set_fpu(fpu);
            self.hd_dialog();
        }
    }

    /// The x87 control word the game's code left (the camera's and the
    /// renderer's copies).
    pub(crate) fn set_fpu(&mut self, fpu: Fpu) {
        self.camera.fpu = fpu;
        self.renderer.fpu = fpu;
    }

    /// The warp frame's click flag (@ 0x006569c9): set by a click, cleared
    /// at the end of the frame that sees it.
    pub fn click_flag(&self) -> bool {
        self.click
    }

    /// The sprite under the centre a click hit (its slot, @ 0x00661640)
    /// and the cursor state of the last draw (@ 0x006c2df4).
    pub fn sprite_under_centre(&self) -> (Option<usize>, i32) {
        (self.sprite_hit, self.sprite_state)
    }

    /// The x87 control word the game's float code runs under now.
    pub fn fpu(&self) -> Fpu {
        self.camera.fpu
    }

    /// The cube renderer.
    pub fn variant(&self) -> Variant {
        self.renderer.variant
    }

    pub fn width(&self) -> usize {
        self.renderer.width()
    }

    pub fn height(&self) -> usize {
        self.renderer.height()
    }

    /// The current place file and view id.
    pub fn place(&self) -> (&str, u32) {
        (&self.wam_name, self.view)
    }

    /// The place file, to change for tests (a synthetic destination).
    #[doc(hidden)]
    pub fn wam_mut(&mut self) -> &mut Wam {
        &mut self.wam
    }

    /// The number of transition sprite banks loaded (@ 0x00673fa4).
    pub fn transition_sprites(&self) -> usize {
        self.spf.len()
    }

    /// The transition sprite banks taken out (to draw a frame without
    /// them) and put back: for tests.
    #[doc(hidden)]
    pub fn take_transition_sprites(&mut self) -> Vec<SprBank> {
        std::mem::take(&mut self.spf)
    }

    #[doc(hidden)]
    pub fn put_transition_sprites(&mut self, banks: Vec<SprBank>) {
        self.spf = banks;
    }

    pub fn wam(&self) -> &Wam {
        &self.wam
    }

    /// The current view's number (@ 0x006d85d4 +0x10) made `view` without
    /// an entry: for tests and tools (a hook run with another number).
    pub fn set_view_number(&mut self, view: u32) {
        self.view = view;
    }

    pub fn files(&self) -> &A2Files {
        &self.files
    }

    /// The view's faces in cube order, as loaded (without the sprites).
    pub fn faces(&self) -> &[Vec<u16>; 6] {
        &self.faces
    }

    /// Whether a move's turn is running.
    pub fn turning(&self) -> bool {
        self.turn.is_some()
    }

    /// The angles read back from the camera, in degrees.
    pub fn angles_deg(&self) -> (f32, f32) {
        let (y, p) = self.camera.angles();
        (y.to_degrees(), p.to_degrees())
    }

    /// The click zone under the screen centre (@ 0x0040c6a0 picks it every
    /// frame, @ 0x00458fe0): its index in the view's list, and the zone.
    pub fn centre_zone(&self) -> Option<(usize, &Zone)> {
        let (v, i) = self.pick_centre()?;
        Some((i, self.wam.view(v)?.zones.get(i)?))
    }

    /// A zone's aim (FUN_00459300), radians.
    pub fn zone_aim(&self, view: u32, zone: usize) -> Option<(f32, f32)> {
        let z = self.wam.view(view)?.zones.get(zone)?;
        Some(zone_aim(self.camera.fpu, &z.points))
    }

    /// Enters `view` as a move leaves it (the arrival angles, radians,
    /// then the view entry), outside any move: for tests and tools.
    pub fn enter_at(&mut self, view: u32, yaw: f32, pitch: f32) -> Result<(), EngineError> {
        self.arrival = (yaw, pitch);
        self.vars.last_vue = self.view;
        self.enter_view(view, yaw, pitch)
    }

    /// `RunOneCommand` (@ 0x00481800): a `(KEY=value)` command run by the
    /// scripts' `/set` handler, as the engine's own code runs some (for
    /// tests and tools: an object put in the bag or the hand). Nothing
    /// without the scripts.
    pub fn run_command(&mut self, command: &[u8]) {
        self.with_script(|s, h| s.run_command(h, command));
    }

    /// A `/con` condition (`EvalCondition` @ 0x00480fd0) on the game's
    /// state, as a scan evaluates it: for tests and tools. `None` without
    /// the scripts.
    #[doc(hidden)]
    pub fn eval_condition(&mut self, cond: &[u8]) -> Option<bool> {
        self.with_script(|s, h| {
            let kept = s.chapter_text().to_vec();
            let mut t = cond.to_vec();
            t.extend_from_slice(b"\r\n");
            s.set_chapter_text(&t);
            let r = s.eval_condition(h, 0).is_some();
            s.set_chapter_text(&kept);
            r
        })
    }

    /// A click on the sprite of slot `n` of the view, as the warp frame
    /// handles it (@ 0x0045a650): for tests and tools.
    pub fn take_slot(&mut self, n: usize) {
        self.sprite_hit = Some(n);
        self.sprite_click();
    }

    /// Loads the current view's place animations again, as its entry
    /// does before the puzzles' set-up, without that set-up: for tests
    /// and tools (a puzzle hook run alone on the slots as loaded).
    pub fn reload_animations(&mut self) {
        self.load_animations(self.view);
    }

    /// The per-view reset of an arrival frame (@ 0x00483ce0): for tests
    /// and tools.
    pub fn reset_view(&mut self) {
        self.per_view_reset();
        if let Some(s) = self.con.as_mut() {
            s.view_reset();
        }
    }

    /// What the centre routine (FUN_0045af10) would draw now: the hand,
    /// the cursor and the marker.
    pub fn plan_centre(&self) -> Vec<CentreDraw> {
        self.centre_plan(self.width(), self.height())
    }
}

/// A video frame onto the screen, centred (the original's screen and
/// videos are both 640 x 480).
fn blit_centred(src: &[u16], sw: usize, sh: usize, out: &mut [u16], w: usize, h: usize) {
    if sw > w || sh > h {
        for y in 0..h.min(sh) {
            let n = w.min(sw);
            out[y * w..y * w + n].copy_from_slice(&src[y * sw..y * sw + n]);
        }
        return;
    }
    let (ox, oy) = ((w - sw) / 2, (h - sh) / 2);
    for y in 0..sh {
        out[(oy + y) * w + ox..(oy + y) * w + ox + sw].copy_from_slice(&src[y * sw..(y + 1) * sw]);
    }
}

fn load_wam(files: &A2Files, name: &str) -> Result<Wam, EngineError> {
    let data = files
        .read(Folder::Wam, name)
        .ok_or_else(|| EngineError::NoWam(name.to_string()))?;
    Wam::parse(&data).map_err(|e| EngineError::BadWam(name.to_string(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_ranges() {
        let mut c = Cursor::default();
        let mut flag = false;
        // A move zone: frames 1..12; the frame shown, then one on per
        // flag, wrapping.
        c.choose(1, 0, &mut flag);
        assert_eq!(c.shown, Some(1));
        for k in 0..13 {
            flag = true;
            c.choose(1, 0, &mut flag);
            assert_eq!(c.shown, Some(1 + k % 12));
        }
        // A character sprite: 25..39; an object: 13..24.
        c.choose(0, 2, &mut flag);
        assert_eq!((c.start, c.shown), (25, Some(25)));
        c.choose(0, 1, &mut flag);
        assert_eq!((c.start, c.shown), (13, Some(13)));
        // A named zone, then a type-1000 zone: no cursor.
        c.choose(3, 0, &mut flag);
        assert_eq!(c.shown, Some(25));
        c.choose(1000, 0, &mut flag);
        assert_eq!(c.shown, None);
        c.hide();
        assert_eq!((c.shown, c.start), (None, -1));
    }

    #[test]
    fn rgb565_of_argb() {
        assert_eq!(rgb565(0xff00_00ff), 0x001f);
    }
}
