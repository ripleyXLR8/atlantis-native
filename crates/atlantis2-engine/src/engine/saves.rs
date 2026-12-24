//! The saves (`AtlSaveGame_*`) and `atlant2.cfg`, in the original's
//! formats (`atlantis2_data::save`): what the 35 saved globals are in the
//! engine and the script, the save (FUN_00478df0 with the header refresh
//! FUN_00478eb0), the load (FUN_00478f30, the world restore FUN_00479130
//! and "init after load" FUN_004785a0), the slots of a player, and the
//! options file read at start-up and written at exit.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use atlantis2_data::save::{
    entry, read_save, save_file_name, scan_save, write_save, Cfg, InvalidSave, SaveData,
    SaveFormat, SaveHeader, BAG_ENTRIES, BAG_UNUSED, SHOWN_ROWS, SLOTS, SUBJECT_CHARACTERS,
    SUBJECT_RECORD,
};

use super::Engine;
use crate::script::{BagEntry, Shown, SubjectTable};
use crate::store::{save_path, DirFiles, SaveStore};

/// The original's options file, in the store.
const CFG_FILE: &str = "atlant2.cfg";

/// The entries Native keeps as the save's bytes: the dowsing rod's anchor
/// y 15 (@ 0x006d84f4: the logical height, 480 from the start-up's static
/// initialiser @ 0x0049c6d0, written again by every call of the rod's
/// draw FUN_0049c6e0 and read only by it, @ 0x0049c7aa, right after; see
/// [`Engine::set_rod_anchor_y`]), and the Maya grids' states and digits (20..25), the puzzle
/// mode (26) with the turtle ring's count and frame store (28, 29) and
/// Brigid's cross (32), which the engine reads in place
/// ([`Engine::grid_state`], [`Engine::grid_digits`],
/// [`Engine::puzzle_mode`], [`Engine::ring_count`],
/// [`Engine::ring_store`], [`Engine::cross_state`]). The dialog flag (33) is written from the running
/// dialog and not read back: a save made from the menus has no dialog
/// running, Escape ends it before the main menu opens (@ 0x004762f0).
const KEPT: [usize; 11] = [15, 20, 21, 22, 23, 24, 25, 26, 28, 29, 32];

/// The spider web's stage (@ 0x005e1340, initial 3), the web's
/// [`Web::stage`](super::web::Web::stage).
const WEB_STAGE: usize = 27;

/// The skull's state (@ 0x005e1a4c, 8 bytes).
const SKULL: usize = 30;

/// The Ogham stones' 15 bytes (@ 0x005e20dc), the engine's.
const OGHAM: usize = 31;

/// The dowsing rod's entries: shown (@ 0x006d84fd, one byte), its frame
/// (@ 0x006d8500) and its step (@ 0x005e2efc).
const ROD_ACTIVE: usize = 13;
const ROD_FRAME: usize = 14;
const ROD_ANCHOR_Y: usize = 15;
const ROD_STEP: usize = 16;

/// The rod's anchor y before any draw (the logical height's initial
/// value @ 0x005d9ba0, copied by the static initialiser @ 0x0049c6d0).
pub(super) const ROD_ANCHOR_START: i32 = 480;

/// Why a save could not be loaded.
#[derive(Debug)]
pub enum SaveError {
    /// No folder for the saves.
    NoFolder,
    /// No file in that slot (the original returns 0 silently).
    Missing,
    Invalid(InvalidSave),
    /// The scripts do not run this game.
    NoScripts,
    /// The saved chapter cannot be loaded (fatal in the original).
    Chapter(i32),
    /// The save is in a place of a world the port does not have yet.
    NotPorted(String),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::NoFolder => write!(f, "no folder for the saves"),
            SaveError::Missing => write!(f, "no save in that slot"),
            SaveError::Invalid(e) => write!(f, "{e}"),
            SaveError::NoScripts => write!(f, "the scripts do not run"),
            SaveError::Chapter(c) => write!(f, "scenar\\chapi{c:03}.con cannot be loaded"),
            SaveError::NotPorted(w) => write!(f, "{w}: this world is not ported yet"),
        }
    }
}

impl std::error::Error for SaveError {}

impl Engine {
    /// The folder the saves (in `save\`) and `atlant2.cfg` are kept in,
    /// and `atlant2.cfg` read from it (FUN_0047f590 at start-up: a missing
    /// file leaves the defaults). The save folder is made as the start-up
    /// does (FUN_004791c0, without its empty probe file).
    pub fn set_data_dir(&mut self, dir: Option<PathBuf>) {
        if let Some(d) = &dir {
            if let Err(e) = std::fs::create_dir_all(d.join("save")) {
                log::warn!("{}: {e}", d.join("save").display());
            }
        }
        let store = dir
            .clone()
            .map(|d| Rc::new(DirFiles::new(d)) as Rc<dyn SaveStore>);
        self.set_store(store);
        self.data_dir = dir;
    }

    /// The store the saves (`save/ATLpp_ss.SAV`), `atlant2.cfg` and the
    /// music copies are kept in ([`crate::store`]; the browser's storage
    /// in the web build), and `atlant2.cfg` read from it as
    /// [`Engine::set_data_dir`] reads it.
    pub fn set_store(&mut self, store: Option<Rc<dyn SaveStore>>) {
        self.data_dir = None;
        self.store = store;
        if let Some(b) = self.store.as_ref().and_then(|s| s.read(CFG_FILE)) {
            self.apply_cfg(&Cfg::parse(&b));
        }
        // The music copies the original would hold (`engine/media.rs`).
        self.load_copies();
    }

    /// The folder of [`Engine::set_data_dir`].
    pub fn data_dir(&self) -> Option<&Path> {
        self.data_dir.as_deref()
    }

    /// The store of the saves, if any.
    pub fn store(&self) -> Option<&Rc<dyn SaveStore>> {
        self.store.as_ref()
    }

    /// A file of the store, for the log: its path on disk with a data
    /// folder.
    pub(super) fn stored_name(&self, name: &str) -> String {
        match &self.data_dir {
            Some(d) => DirFiles::new(d).path(name).display().to_string(),
            None => name.to_string(),
        }
    }

    /// The options as `atlant2.cfg` holds them.
    pub fn cfg(&self) -> Cfg {
        Cfg {
            invert_y: i32::from(self.look.invert_y),
            sensitivity: self.look.sensitivity,
            fullscreen: self.cfg_extra.fullscreen,
            subtitles: u8::from(self.subtitles),
            centre_marker: u8::from(self.centre_marker),
            general: self.music.master,
            effects: self.fx_volume,
            music: self.music.max,
            dialogs: self.voice_volume,
            width: self.cfg_extra.width,
            height: self.cfg_extra.height,
        }
    }

    /// The dowsing rod's anchor y (save entry 15, @ 0x006d84f4), set to
    /// the logical height by every call of the rod's draw.
    pub(super) fn set_rod_anchor_y(&mut self, y: i32) {
        self.save_extra.set_i32(ROD_ANCHOR_Y, y);
    }

    /// Whether the game runs in full screen: `atlant2.cfg`'s byte 8
    /// (@ 0x005e2f2c, 1 by default), which the start-up's display set-up
    /// reads (atlantis2-cd-fr-2199552 @ 0x0049d0af: mode 3, full screen,
    /// or 2, a window; the 1.01 executable the same,
    /// atlantis2-gog-fr-2183168 @ 0x0049d13f).
    pub fn fullscreen(&self) -> bool {
        self.cfg_extra.fullscreen != 0
    }

    /// The window mode switched (1.00's Alt+Enter flips the byte,
    /// @ 0x00476321..0x0047632b): kept in `atlant2.cfg` at exit.
    pub fn set_fullscreen(&mut self, on: bool) {
        self.cfg_extra.fullscreen = u8::from(on);
    }

    /// The options of `cfg` in force.
    pub fn apply_cfg(&mut self, cfg: &Cfg) {
        self.look.invert_y = cfg.invert_y != 0;
        self.look.sensitivity = cfg.sensitivity;
        self.subtitles = cfg.subtitles != 0;
        self.centre_marker = cfg.centre_marker != 0;
        self.music.master = cfg.general;
        self.fx_volume = cfg.effects;
        self.music.max = cfg.music;
        self.voice_volume = cfg.dialogs;
        self.cfg_extra = *cfg;
        // The screen size (`crate::display`): taken at the next pass.
        let (w, h) = crate::display::screen_for_cfg(cfg.width);
        if (w as i32, h as i32) != (cfg.width, cfg.height) {
            log::warn!(
                "atlant2.cfg: screen {} x {}, {w} x {h} used",
                cfg.width,
                cfg.height
            );
        }
    }

    /// FUN_0047f530 at exit: `atlant2.cfg` written.
    pub fn write_cfg(&self) {
        if let Some(s) = &self.store {
            // (a failure is logged by the store)
            s.write(CFG_FILE, &self.cfg().to_bytes());
        }
    }

    /// The store's path of a slot of the current player.
    fn slot_path(&self, slot: u8) -> String {
        save_path(&save_file_name(self.player_number, slot))
    }

    /// The valid saves of the current player (FUN_00479250 on slots
    /// 0..98).
    pub fn saves(&self) -> Vec<(u8, SaveHeader)> {
        let Some(store) = &self.store else {
            return Vec::new();
        };
        (0..SLOTS)
            .filter_map(|s| {
                let b = store.read(&self.slot_path(s))?;
                Some((s, scan_save(&b)?))
            })
            .collect()
    }

    /// The globals of a save, as FUN_00478eb0 refreshes them and
    /// FUN_00478df0 copies them.
    pub fn save_data(&self) -> SaveData {
        let mut d = self.save_extra.clone();
        // 31: the Ogham stones (@ 0x005e20dc).
        d.entry_mut(OGHAM).copy_from_slice(&self.ogham);
        // 27: the web's stage.
        d.set_i32(WEB_STAGE, self.web.stage);
        let Some(s) = self.con.as_deref() else {
            return d;
        };
        // 0..4: the header. The place's name, the chapter, the view (0
        // without one), the time and the thumbnail (`VignetteSave`).
        d.set_wam(self.wam_name.as_bytes());
        d.set_i32(entry::CHAPTER, s.chapter);
        let view = if self.faces[0].is_empty() {
            0
        } else {
            self.view
        };
        d.set_i32(entry::VIEW, view as i32);
        d.set_time((self.wall_clock)());
        d.set_i32(entry::VIGNETTE, s.var("VignetteSave").unwrap_or(0));
        // 5, 6: the variables and flags.
        for (i, v) in s.vars.iter().enumerate().take(300) {
            d.set_i32_at(entry::VARS, i, *v);
        }
        for (i, v) in s.flags.iter().enumerate().take(1024) {
            d.set_i32_at(entry::FLAGS, i, *v);
        }
        // 7, 8: the bag, the entries from the count on in their initial
        // pattern.
        for i in 0..BAG_ENTRIES {
            let e = d.bag_entry_mut(i);
            match s.bag.get(i) {
                Some(b) => {
                    e[0] = b.sprite;
                    e[1..4].fill(0x63);
                    e[4..8].copy_from_slice(&b.id.to_le_bytes());
                    e[8..12].copy_from_slice(&b.world.to_le_bytes());
                }
                None => e.copy_from_slice(&BAG_UNUSED),
            }
        }
        d.set_i32(entry::BAG_COUNT, s.bag.len() as i32);
        // 9, 10: the camera's angles (FUN_0045adf0), 11, 12: the music.
        let (yaw, pitch) = self.camera.angles();
        d.set_f32(entry::YAW, yaw);
        d.set_f32(entry::PITCH, pitch);
        d.set_i32(entry::MUSIC, self.player_music());
        let list = d.entry_mut(entry::MUSIC_LIST);
        list.fill(0);
        let n = s.music.len().min(255);
        list[..n].copy_from_slice(&s.music[..n]);
        // 17, 18: the show/hide table.
        let table = d.entry_mut(entry::SHOWN);
        table.fill(0);
        for (i, r) in s.shown.iter().take(SHOWN_ROWS).enumerate() {
            let row = &mut table[12 * i..12 * i + 12];
            row[..4].copy_from_slice(&r.id.to_le_bytes());
            row[4..8].copy_from_slice(&i32::from(r.shown).to_le_bytes());
            row[8..].copy_from_slice(&r.kind.to_le_bytes());
        }
        d.set_i32(entry::SHOWN_COUNT, s.shown.len() as i32);
        // 19: the cursor's frame (FUN_0047bf20: 0 when it has no bank).
        d.set_i32(entry::CURSOR, self.cursor.shown.unwrap_or(0));
        // 13, 14, 16: the dowsing rod.
        d.entry_mut(ROD_ACTIVE)[0] = u8::from(self.rod.active);
        d.set_i32(ROD_FRAME, self.rod.frame);
        d.set_i32(ROD_STEP, self.rod.step);
        // 30: the skull's seven digits and their 0.
        d.entry_mut(SKULL).copy_from_slice(&self.skull);
        // 33: the dialog flag.
        d.entry_mut(entry::DIALOG)[0] = u8::from(self.dialog.is_some());
        // 34: the subjects, the table as the memory holds it.
        d.entry_mut(entry::SUBJECTS)
            .copy_from_slice(&s.subjects.bytes()[..SUBJECT_RECORD * SUBJECT_CHARACTERS]);
        d
    }

    /// The music playing for the save (@ 0x00673f30's copy).
    fn player_music(&self) -> i32 {
        self.player.current
    }

    /// Saves slot `slot` of the current player (FUN_00478df0). False when
    /// the file cannot be written (the original only logs it).
    pub fn save_slot(&mut self, slot: u8) -> bool {
        let Some(store) = self.store.clone() else {
            log::warn!("no folder for the saves: slot {slot} not saved");
            return false;
        };
        let path = self.slot_path(slot);
        let file = write_save(&self.save_data());
        if store.write(&path, &file) {
            log::info!("saved {}", self.stored_name(&path));
            true
        } else {
            log::warn!("ZapFile::Save({}) failed", self.stored_name(&path));
            false
        }
    }

    /// Deletes slot `slot` of the current player (FUN_00479260).
    pub fn delete_slot(&mut self, slot: u8) {
        if let Some(store) = &self.store {
            store.remove(&self.slot_path(slot));
        }
    }

    /// Loads slot `slot` of the current player (`AtlSaveGame_Load`
    /// @ 0x00478f30); a raw file is saved again at once as a `ZapFile`.
    pub fn load_slot(&mut self, slot: u8) -> Result<(), SaveError> {
        let store = self.store.as_ref().ok_or(SaveError::NoFolder)?;
        let file = store
            .read(&self.slot_path(slot))
            .ok_or(SaveError::Missing)?;
        let (data, format) = read_save(&file).map_err(|e| {
            log::warn!("AtlSaveGame_Load({slot}) {e}");
            SaveError::Invalid(e)
        })?;
        self.load_data(&data)?;
        if format == SaveFormat::Raw {
            self.save_slot(slot);
        }
        Ok(())
    }

    /// The CD page found the disc (state 9 of FUN_00486eb0
    /// @ 0x00488df9..0x00488e1e): a load waiting for it finishes
    /// (FUN_00478580), else the waiting section goes on (0x006d1699,
    /// FUN_00483f90).
    pub(super) fn after_disc_inserted(&mut self) {
        if let Some(d) = self.after_load.take() {
            if let Err(e) = self.init_after_load(&d) {
                log::error!("load: {e}");
            }
        } else {
            self.with_script(|s, h| s.disc_inserted(h));
        }
    }

    /// The puzzle reset FUN_0049bf70 as a load runs it, its eight calls in
    /// order: the grids' leaves (FUN_00492d60..: in the view of a grid the
    /// hand of marbles, their bank and sounds are dropped; their variables
    /// are the save's after); the turtle ring's quit (FUN_0049c270: the
    /// mode 2 back to 0); the canoe's (FUN_0049a570), which has no test of
    /// its own and runs whole at every reset: the cursor pair emptied
    /// (FUN_0047bef0(0, 0) @ 0x0049a575), so the load's restore of the
    /// cursor frame (FUN_0047bfa0) finds no bank and only warns; the web's
    /// quit (FUN_00491260: in the mode 1, its models freed, the mode 0,
    /// the web not loaded); the souls' (FUN_0048eb10: the mode 3 back to
    /// 0); the octopus fight's (FUN_0049aef0, in the mode 6: the mode 0,
    /// the crosshair freed, the camera's reset). The modes are then the
    /// save's (entry 26). Not ported of the canoe's quit, which frees what
    /// the canoe holds only while it runs (loop type 9, where Escape opens
    /// no menu): its `FUN_00402960(1)` (@ 0x0049a66c), the panorama's
    /// display mode. At 640 x 480 it repeats the camera reset of the
    /// menu's stop (centre and 76°); at 800 x 600 it puts the screen in
    /// the native mode, so after a menu opened over a loop type drawn on
    /// the 640 x 480 surface (a picture, `ViewBigSpr`) and a load, the
    /// original draws that loop's 640 x 480 frames at the top left of the
    /// 800 x 600 screen until the next loop type change; Native keeps
    /// enlarging them. Public for tests.
    pub fn puzzles_reset(&mut self) {
        self.grids_reset();
        self.ring_quit();
        self.clear_cursor_pair();
        self.web_quit();
        self.souls_quit();
        self.octopus_quit();
    }

    /// The load of a save's globals (FUN_00478f30 from step 2): the
    /// puzzles reset, the 35 entries copied back, then the world restore
    /// (FUN_00479130) and "init after load" (FUN_004785a0). The view comes
    /// back at the saved angles with no arrival scan and no per-view reset.
    pub fn load_data(&mut self, d: &SaveData) -> Result<(), SaveError> {
        if self.con.is_none() {
            return Err(SaveError::NoScripts);
        }
        // Not the original's: a place the port does not have is refused
        // before anything is changed.
        let wam: String = d.header().wam.iter().map(|&c| char::from(c)).collect();
        if super::puzzles::ported_place(&wam).is_none() {
            log::warn!("load: {wam} is in a world not ported yet");
            return Err(SaveError::NotPorted(wam));
        }
        // FUN_0049bf70 resets the puzzles, then the entries are copied:
        // the mode, the grids, the ring's count and store are the save's;
        // the others not ported are kept for the next save.
        self.puzzles_reset();
        for k in KEPT {
            self.save_extra.entry_mut(k).copy_from_slice(d.entry(k));
        }
        // 27: the web's stage, which the web's load hook below tests
        // (FUN_0048f450 @ 0x0048f4aa..0x0048f4f8).
        self.web.stage = d.i32(WEB_STAGE);
        // 30: the skull's state, which FUN_0049bf70 does not reset; the
        // view entry below shows it. 31: the Ogham stones.
        self.skull.copy_from_slice(d.entry(SKULL));
        self.ogham.copy_from_slice(d.entry(OGHAM));
        let header = d.header();
        let s = self.con.as_deref_mut().expect("checked above");
        // 1, 5, 6: the chapter, the variables, the flags.
        s.chapter = d.i32(entry::CHAPTER);
        for (i, v) in s.vars.iter_mut().enumerate().take(300) {
            *v = d.i32_at(entry::VARS, i);
        }
        for (i, v) in s.flags.iter_mut().enumerate().take(1024) {
            *v = d.i32_at(entry::FLAGS, i);
        }
        // 7, 8: the bag.
        let count = d.i32(entry::BAG_COUNT).clamp(0, BAG_ENTRIES as i32) as usize;
        s.bag = (0..count)
            .map(|i| {
                let e = d.bag_entry(i);
                BagEntry {
                    sprite: e[0],
                    id: i32::from_le_bytes(e[4..8].try_into().unwrap()),
                    world: i32::from_le_bytes(e[8..12].try_into().unwrap()),
                }
            })
            .collect();
        // 12: the music list.
        let list = d.entry(entry::MUSIC_LIST);
        let n = list.iter().position(|&c| c == 0).unwrap_or(list.len());
        s.music = list[..n].to_vec();
        // 17, 18: the show/hide table.
        let rows = d.i32(entry::SHOWN_COUNT).clamp(0, SHOWN_ROWS as i32) as usize;
        let table = d.entry(entry::SHOWN);
        let i32_at = |o: usize| i32::from_le_bytes(table[o..o + 4].try_into().unwrap());
        s.shown = (0..rows)
            .map(|i| Shown {
                id: i32_at(12 * i),
                shown: i32_at(12 * i + 4) != 0,
                kind: i32_at(12 * i + 8),
            })
            .collect();
        // 34: the subjects.
        s.subjects = SubjectTable::from_bytes(d.entry(entry::SUBJECTS));
        // What the save does not keep: a section waiting to go on and a
        // queued command are dropped [port choice: the original's flag
        // @ 0x006d1699 is not in the table].
        s.resume_pending = false;
        s.copy_waiting = false;
        s.queued = None;
        let shown = s.shown.clone();
        let bag: Vec<i32> = s.bag.iter().map(|b| b.id).collect();
        self.anim.table.0 = shown
            .iter()
            .map(|r| (r.id, i32::from(r.shown), r.kind))
            .collect();
        self.bag = bag;

        // FUN_00479130: the flag @ 0x005dcf74 = 0 (no "init after load"
        // waiting), `CHAPTER`, the chapter's script, no current view, the
        // world (FUN_00484df0(MONDE, 0): the hand emptied, the banks, the
        // texts and the disc, no section resumed).
        self.after_load = None;
        let chapter = header.chapter;
        let loaded = self
            .with_script(|s, h| {
                s.chapter = chapter;
                s.vars[s.keys.chapter] = chapter;
                if !s.load_chapter(h, chapter) {
                    return false;
                }
                s.current_view = None;
                let monde = s.vars[s.keys.monde];
                s.set_monde(h, monde, false);
                true
            })
            .unwrap_or(false);
        if !loaded {
            log::error!("load: scenar\\chapi{chapter:03}.con cannot be loaded");
            return Err(SaveError::Chapter(chapter));
        }
        // With a disc change pending (FUN_0040e150 @ 0x00479184: the world's
        // disc in no drive, the CD page asked for), "init after load" waits
        // for the CD page: its state 9 runs it once the disc is in
        // (FUN_00478580 @ 0x00488dfe, while 0x005dcf74 is still 0), in place
        // of the waiting section's resume.
        if self.disc_change_pending() {
            log::info!("load: init after load waits for the disc");
            self.after_load = Some(Box::new(d.clone()));
            return match self.script_error() {
                Some(e) => {
                    log::error!("load: {e}");
                    Err(SaveError::Chapter(chapter))
                }
                None => Ok(()),
            };
        }
        self.init_after_load(d)
    }

    /// FUN_004785a0, "init after load": the saved angles, the place and
    /// view entered, the music, the cursor frame, the dowsing rod, then
    /// 0x005dcf74 = 1 and the `/INIT` of chapters 39, 46 and 83 again.
    fn init_after_load(&mut self, d: &SaveData) -> Result<(), SaveError> {
        let header = d.header();
        let chapter = header.chapter;
        // The saved angles are the next view entry's.
        self.arrival = (d.f32(entry::YAW), d.f32(entry::PITCH));
        let mut view = header.view;
        // In the spider web (FUN_0048f450 @ 0x0048f450..0x0048f494, MONDE
        // 6, views 198-265): back to view 198, the current view record
        // cleared (the view entry below makes it again), the stage's
        // `finaraignN` from the prey in the bag, then the web's entry
        // FUN_0048f530 (`engine/web.rs`).
        if let Some(v) = self.web_load_hook(view) {
            view = v;
        }
        // FUN_0040fc60(WAM, view): the place loaded, the view made current
        // (`LASTVUE`, `VUE`) and entered at those angles. The view number
        // that `vue=` copies into `ARRIVEEVUE` (@ 0x006cfb70) is kept: only
        // `vue=` (@ 0x00482333) and the per-view reset (@ 0x00483cee) write
        // it, and the load runs neither.
        let wam: String = header.wam.iter().map(|&c| char::from(c)).collect();
        self.turn = None;
        self.move_pending = false;
        self.next_view = None;
        self.video = None;
        self.click = false;
        self.with_script(|s, h| {
            s.wam = header.wam.clone();
            h.load_wam(&wam);
            s.set_current_view(view);
        });
        let (yaw, pitch) = self.arrival;
        self.vars.last_vue = 0;
        if let Err(e) = self.enter_view(view as u32, yaw, pitch) {
            log::error!("load: {e}");
        }
        if let Some(s) = self.con.as_deref() {
            let k = &s.keys;
            self.vars.vue = s.vars[k.vue] as u32;
            self.vars.objet_en_main = s.vars[k.objetenmain];
            self.vars.cliczone = s.vars[k.cliczone];
            self.vars.clicperso = s.vars[k.clicperso];
            self.vars.clicobjet = s.vars[k.clicobjet];
        }
        // Entry 12 is the music player's own list (`Interp_MusikScript`
        // @ 0x006d0444, which the port keeps twice): the list the next end
        // of track draws from is the save's, whatever plays.
        self.player.list = self.con.as_ref().map_or(Vec::new(), |s| s.music.clone());
        // The saved music again (FUN_0047a200(music, −1, 0)) when not 0
        // (FUN_004785a0 @ 0x004785df); with 0 the music playing goes on.
        let music = d.i32(entry::MUSIC);
        if music != 0 {
            self.play_music(music, -1, 0);
        }
        // The cursor's frame (FUN_0047bfa0, only with a bank; the reset's
        // canoe quit has emptied the pair, so it warns).
        if self.cursor.shown.is_some() {
            self.cursor.shown = Some(d.i32(entry::CURSOR));
        } else {
            log::warn!(
                "AtlSpr_set_curseur_num({}), mais mouse_SprBank=NULL!",
                d.i32(entry::CURSOR)
            );
        }
        // The dowsing rod: its state copied back with the globals,
        // `baton.spr` loaded again when it was shown.
        self.rod.active = d.entry(ROD_ACTIVE)[0] != 0;
        self.rod.frame = d.i32(ROD_FRAME);
        self.rod.step = d.i32(ROD_STEP);
        self.rod.bank = if self.rod.active {
            self.load_bank(b"baton.spr")
        } else {
            None
        };
        // Chapters 39, 46 and 83 run their `/INIT` again.
        if matches!(chapter, 39 | 46 | 83) {
            self.with_script(|s, h| s.run_init(h));
        }
        log::info!("Loaded game: wam={wam}, chapitre={chapter}, vue={view}");
        match self.script_error() {
            Some(e) => {
                log::error!("load: {e}");
                Err(SaveError::Chapter(chapter))
            }
            None => Ok(()),
        }
    }
}
