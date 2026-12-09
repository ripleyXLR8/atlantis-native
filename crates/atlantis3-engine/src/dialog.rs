//! The dialogs (`CDialogue`): the lines of `com.txt` with their speakers
//! of `info.txt` and their texts of `Dial.txt`, the stands and cameras
//! picked at load and at each opening, and each line's body video, voice
//! and field of view.
//!
//! - Load (`AtlDial_MainInit` @ 0x0040b9c0, again at each `MONDE`): each
//!   `com.txt` line of a known speaker is an entry (`AddDialogEntry`
//!   @ 0x00464690); stand 0 is picked among the speaker's head files
//!   `mesh\<mesh>s<n>.db` (`rand() % count + 1`), or without one among the
//!   world's body videos `<mesh>s<n>c1.hnm`, the camera then too when it
//!   is 0 (`<mesh>s<stand>c<n>.hnm`).
//! - Opening (`CDialogue::Open` @ 0x00466140): each line whose speaker's
//!   head stand loads and whose camera is 0 (then always) gets a camera
//!   `rand() % cameras + 1` of the stand's `.db` (@ 0x004639c0).
//! - A line (`NextReplique` @ 0x00466890): the body video
//!   `hnmdial\HNM640\<world>\<mesh>s<stand>c<camera>.hnm`, the voice
//!   `loc\voix\<Langue>\<world>\<voice>.apc`, the field of view
//!   `[Focale<stand>][camera]` (76 by default).
//!
//! `rand()` is the C library's, shared with the rest of the game.

use crate::px::Surface;
use atlantis3_data::spr::Depth;
use std::collections::{BTreeMap, HashMap};

use atlantis2_engine::crt::Rand;
use atlantis3_data::dialog::{parse_com, parse_dial, parse_info, Perso};
use atlantis3_data::A3Files;

/// The players (@ 0x0074f350, `HERO` and `VOL` added at start-up
/// @ 0x004d684a): a speaker change from or to one turns the panorama.
pub const PLAYERS: [&str; 2] = ["hero", "vol"];

/// A line of a dialog (entry of 0x50 bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub speaker: String,
    pub stand: i32,
    pub camera: i32,
    pub mood: i32,
    /// The camera is picked again at every opening (+0x34).
    pub rnd: bool,
    pub voice: String,
    pub text: Vec<u8>,
}

/// One `rand()` drawn while loading or opening, with the count it was
/// reduced by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draw {
    pub value: i32,
    pub n: i32,
}

/// The dialogs of a world.
pub struct Dialogs {
    pub persos: Vec<Perso>,
    /// The entries by dialog, then line.
    pub entries: BTreeMap<i32, BTreeMap<i32, Entry>>,
    /// The `rand()` values drawn by the load, per `com.txt` line in order
    /// (the lines of unknown speakers: none).
    pub load_draws: Vec<((i32, i32), Vec<Draw>)>,
    /// The cameras' quaternions of each head stand (`<mesh>s<stand>.db`),
    /// `None` when the file does not exist.
    cameras: HashMap<(String, i32), Option<Vec<[f32; 4]>>>,
    /// The world's folder (`hoggar`, ...).
    pub world: String,
    /// The body videos' folder under `hnmdial\`: `HNM640`, `HNM800` with
    /// WarpRes 1024 (@ 0x00417280, [`crate::travel::hnm_folder`]).
    pub hnm: &'static str,
}

/// The placeholder text of an entry `Dial.txt` does not fill
/// (@ 0x0071c404).
pub const NO_TEXT: &[u8] = b"Pas de texte";

impl Dialogs {
    /// The load of world folder `world` (`hoggar`, `ldm`, ...): the
    /// stands and cameras picked with `rand`.
    pub fn load(files: &A3Files, world: &str, text_language: &str, rand: &mut Rand) -> Dialogs {
        Dialogs::load_in(files, "HNM640", world, text_language, rand)
    }

    /// [`Dialogs::load`] with the body videos under `hnmdial\<hnm>\`.
    pub fn load_in(
        files: &A3Files,
        hnm: &'static str,
        world: &str,
        text_language: &str,
        rand: &mut Rand,
    ) -> Dialogs {
        let read = |p: &str| files.read(p.trim_start_matches("Datas/"));
        let persos = read(atlantis3_data::dialog::INFO_PATH)
            .and_then(|d| parse_info(&d).ok())
            .unwrap_or_default();
        let com = read(atlantis3_data::dialog::COM_PATH)
            .map(|d| parse_com(&d))
            .unwrap_or_default();
        let dial = read(&atlantis3_data::dialog::dial_path(text_language))
            .map(|d| parse_dial(&d).lines)
            .unwrap_or_default();
        let mut out = Dialogs {
            persos,
            entries: BTreeMap::new(),
            load_draws: Vec::new(),
            cameras: HashMap::new(),
            world: world.to_string(),
            hnm,
        };
        let exists = |p: String| files.size(&p).is_some();
        for c in com {
            let Some(mesh) = out.perso(&c.speaker).map(|p| p.mesh.clone()) else {
                // An unknown speaker: dropped without a message.
                continue;
            };
            let mut draws = Vec::new();
            let (mut stand, mut camera) = (c.stand, c.camera);
            if stand == 0 {
                let count =
                    |f: &dyn Fn(i32) -> String| (1..).take_while(|&n| exists(f(n))).count() as i32;
                let dbs = count(&|n| format!("mesh/{mesh}s{n}.db"));
                if dbs > 0 {
                    let v = rand.rand();
                    draws.push(Draw { value: v, n: dbs });
                    stand = v % dbs + 1;
                } else {
                    let vids = count(&|n| format!("hnmdial/{hnm}/{world}/{mesh}s{n}c1.hnm"));
                    if vids > 0 {
                        let v = rand.rand();
                        draws.push(Draw { value: v, n: vids });
                        stand = v % vids + 1;
                        if camera == 0 {
                            let cams =
                                count(&|n| format!("hnmdial/{hnm}/{world}/{mesh}s{stand}c{n}.hnm"));
                            if cams > 0 {
                                let v = rand.rand();
                                draws.push(Draw { value: v, n: cams });
                                camera = v % cams + 1;
                            }
                        }
                    }
                }
            }
            out.load_draws.push(((c.dialog, c.line), draws));
            out.entries.entry(c.dialog).or_default().insert(
                c.line,
                Entry {
                    speaker: c.speaker.clone(),
                    stand,
                    camera,
                    mood: c.mood,
                    rnd: false,
                    voice: c.voice.clone(),
                    text: NO_TEXT.to_vec(),
                },
            );
        }
        // `AddDialogText` (@ 0x00465200): an unknown speaker, dialog or
        // line is logged and ignored.
        for l in dial {
            if out.perso(&l.speaker).is_none() {
                continue;
            }
            if let Some(e) = out
                .entries
                .get_mut(&l.dialog)
                .and_then(|d| d.get_mut(&l.line))
            {
                e.text = l.text;
            }
        }
        // The heads' camera counts.
        let stands: Vec<(String, i32)> = out
            .entries
            .values()
            .flat_map(|d| d.values())
            .filter_map(|e| Some((out.perso(&e.speaker)?.mesh.clone(), e.stand)))
            .collect();
        for (mesh, stand) in stands {
            out.cameras.entry((mesh.clone(), stand)).or_insert_with(|| {
                if stand == 0 {
                    return None;
                }
                files
                    .read(&format!("mesh/{mesh}s{stand}.db"))
                    .and_then(|d| atlantis3_data::db::parse(&d).ok())
                    .map(|s| s.cameras.iter().map(|c| c.rotation).collect())
            });
        }
        out
    }

    pub fn perso(&self, name: &str) -> Option<&Perso> {
        self.persos.iter().find(|p| p.name == name)
    }

    /// The number of lines of a dialog (`Open`: lines 1..count).
    pub fn count(&self, dialog: i32) -> i32 {
        self.entries.get(&dialog).map_or(0, |d| d.len() as i32)
    }

    pub fn entry(&self, dialog: i32, line: i32) -> Option<&Entry> {
        self.entries.get(&dialog)?.get(&line)
    }

    /// The cameras of a speaker's head stand; `None` when the head does
    /// not load (stand 0, no `.db`).
    pub fn camera_count(&self, speaker: &str, stand: i32) -> Option<usize> {
        let mesh = &self.perso(speaker)?.mesh;
        self.cameras
            .get(&(mesh.clone(), stand))
            .and_then(|c| c.as_ref())
            .map(Vec::len)
    }

    /// The quaternion of camera `camera` (1-based) of a speaker's head
    /// stand (`<mesh>-c<n>`, the stand's camera records in order).
    pub fn head_camera(&self, speaker: &str, stand: i32, camera: i32) -> Option<[f32; 4]> {
        let mesh = &self.perso(speaker)?.mesh;
        let list = self.cameras.get(&(mesh.clone(), stand))?.as_ref()?;
        list.get(usize::try_from(camera).ok()?.checked_sub(1)?)
            .copied()
    }

    /// `CDialogue::Open(n)`'s camera picks (@ 0x004639c0), in line order;
    /// the draws made. Nothing for a voice-over dialog.
    pub fn open(&mut self, dialog: i32, voixoff: bool, rand: &mut Rand) -> Vec<Draw> {
        let mut draws = Vec::new();
        if voixoff {
            return draws;
        }
        for line in 1..=self.count(dialog) {
            let Some(e) = self.entry(dialog, line) else {
                continue;
            };
            let Some(n) = self.camera_count(&e.speaker, e.stand) else {
                continue;
            };
            let e = self
                .entries
                .get_mut(&dialog)
                .and_then(|d| d.get_mut(&line))
                .unwrap();
            if !e.rnd && e.camera == 0 {
                e.rnd = true;
            }
            if e.rnd {
                e.camera = if n != 0 {
                    let v = rand.rand();
                    draws.push(Draw {
                        value: v,
                        n: n as i32,
                    });
                    v % n as i32 + 1
                } else {
                    0
                };
            }
        }
        draws
    }

    /// The body video of a line (@ 0x0046a410), under `Datas\`.
    pub fn video_path(&self, e: &Entry) -> String {
        let mesh = self.perso(&e.speaker).map_or("", |p| p.mesh.as_str());
        format!(
            "hnmdial/{}/{}/{mesh}s{}c{}.hnm",
            self.hnm, self.world, e.stand, e.camera
        )
    }

    /// The voice of a line (@ 0x0046a760), under `Datas\`.
    pub fn voice_path(&self, e: &Entry, language: &str) -> String {
        format!("loc/voix/{language}/{}/{}.apc", self.world, e.voice)
    }

    /// The field of view of a line (`GetSpeakerFocale` @ 0x004685c0).
    pub fn focale(&self, e: &Entry) -> f32 {
        self.perso(&e.speaker)
            .map_or(atlantis3_data::dialog::DEFAULT_FOCALE, |p| {
                p.focale(e.stand, e.camera)
            })
    }

    /// Whether a speaker is a player.
    pub fn is_player(name: &str) -> bool {
        PLAYERS.iter().any(|p| p.eq_ignore_ascii_case(name))
    }
}

/// A line's body video (`CHnmStream`): frames drawn through their `AL`
/// mask, one per 15 Hz tick, the first one being frame 0, looped at the
/// end (`video >> surface` @ 0x00443640), decoded in the display's format.
pub struct BodyVideo {
    pub path: String,
    data: std::sync::Arc<[u8]>,
    video: Body,
    tables: atlantis_codecs::AlphaTables,
    /// The index of the frame drawn last.
    pub frame: i32,
}

enum Body {
    Rgb565(atlantis_codecs::HnmVideo<std::sync::Arc<[u8]>>),
    Xrgb8888(atlantis_codecs::HnmVideo<std::sync::Arc<[u8]>, u32>),
}

impl Body {
    fn open(data: std::sync::Arc<[u8]>, depth: Depth) -> Option<Body> {
        use atlantis_codecs::{HnmVideo, SoundRule};
        Some(match depth {
            Depth::Rgb565 => Body::Rgb565(HnmVideo::new(data).ok()?),
            Depth::Xrgb8888 => {
                Body::Xrgb8888(HnmVideo::open(data, Vec::new(), SoundRule::Flags).ok()?)
            }
        })
    }

    fn next(&mut self) -> bool {
        match self {
            Body::Rgb565(v) => matches!(v.next_frame(), Some(Ok(_))),
            Body::Xrgb8888(v) => matches!(v.next_frame(), Some(Ok(_))),
        }
    }

    fn depth(&self) -> Depth {
        match self {
            Body::Rgb565(_) => Depth::Rgb565,
            Body::Xrgb8888(_) => Depth::Xrgb8888,
        }
    }
}

impl BodyVideo {
    pub fn open(path: &str, data: std::sync::Arc<[u8]>) -> Option<BodyVideo> {
        BodyVideo::open_depth(path, data, Depth::Rgb565)
    }

    /// [`BodyVideo::open`] decoding into the display's format.
    pub fn open_depth(path: &str, data: std::sync::Arc<[u8]>, depth: Depth) -> Option<BodyVideo> {
        let video = Body::open(data.clone(), depth)?;
        Some(BodyVideo {
            path: path.to_string(),
            data,
            video,
            tables: atlantis_codecs::AlphaTables::new(false),
            frame: -1,
        })
    }

    /// The next frame (rewound after the last), drawn into `dst` (`pitch`
    /// pixels a row, `height` rows), centred vertically; its index. The
    /// mask's blend: the 16-bit tables (@ 0x006a1ec0) or the 32-bit mix
    /// (@ 0x006a2031, [`atlantis_codecs::blend_x888`]).
    pub fn draw_next(&mut self, dst: &mut Surface, pitch: usize, height: usize) -> i32 {
        if !self.video.next() {
            match Body::open(self.data.clone(), self.video.depth()) {
                Some(v) => self.video = v,
                None => return self.frame.max(0),
            }
            if !self.video.next() {
                return 0;
            }
        }
        match (&self.video, dst) {
            (Body::Rgb565(v), Surface::Rgb565(dst)) => {
                self.frame = v.frames_decoded() as i32 - 1;
                let (w, h) = (v.width(), v.height());
                let top = height.saturating_sub(h) / 2;
                let Some(dst) = dst.get_mut(top * pitch..) else {
                    return self.frame;
                };
                match v.alpha() {
                    Some(al) => {
                        let _ = self.tables.blend(v.frame(), dst, al, w, h, pitch);
                    }
                    None => copy_rows(v.frame(), dst, w, h.min(height - top), pitch),
                }
            }
            (Body::Xrgb8888(v), Surface::Xrgb8888(dst)) => {
                self.frame = v.frames_decoded() as i32 - 1;
                let (w, h) = (v.width(), v.height());
                let top = height.saturating_sub(h) / 2;
                let Some(dst) = dst.get_mut(top * pitch..) else {
                    return self.frame;
                };
                match v.alpha() {
                    Some(al) => {
                        let _ = atlantis_codecs::blend_x888(v.frame(), dst, al, w, h, pitch);
                    }
                    None => copy_rows(v.frame(), dst, w, h.min(height - top), pitch),
                }
            }
            _ => {}
        }
        self.frame
    }
}

fn copy_rows<P: Copy>(f: &[P], dst: &mut [P], w: usize, rows: usize, pitch: usize) {
    for y in 0..rows {
        let n = w.min(pitch);
        dst[y * pitch..y * pitch + n].copy_from_slice(&f[y * w..y * w + n]);
    }
}

/// A dialog being played (`CDialogue` and the `AtlDial_*` globals).
pub struct Running {
    pub dialog: i32,
    pub voixoff: bool,
    /// The current line (+0xc), 0 before the first.
    pub line: i32,
    /// The last speaker (@ 0x0074f300).
    pub last: String,
    /// The place animation hidden for the speaker (@ 0x00714f10,
    /// @ 0x00755774): id and its shown state.
    pub hidden: Option<(i32, i32)>,
    /// The field of view before the dialog (@ 0x0074f2f0).
    pub saved_fov: f32,
    pub video: Option<BodyVideo>,
    /// The voice's length run out on the game's clock (seconds), `None`
    /// without a voice: the line's end only when no output moves the
    /// voice's channel on.
    pub voice_end: Option<f64>,
    /// The voice channel's frames played at the last `IsPlaying`, and when
    /// they last moved on (`-inf`: never).
    pub voice_played: u64,
    pub voice_moved: f64,
    /// `IsPlaying` calls since the voice started (the tests' voice model).
    pub voice_calls: u32,
    /// The head's animation frame (+0x10).
    pub head_frame: i32,
    /// The line's lip-sync analyser (+0x358) and the voice's start
    /// (@ 0x00785538).
    pub lipsync: Option<crate::lipsync::LipSync>,
    pub voice_start: f64,
    /// The loop mode to go back to (@ 0x0074f34c).
    pub back: crate::game::Mode,
    /// The dialog surface (the warp view, 640 x 480 with WarpRes 512; the
    /// screen's size for a voice-over),
    /// in the display's format.
    pub surface: Surface,
}

/// The dialog surface's size with WarpRes 512 (@ 0x00714f1c, @ 0x00714f20;
/// the game takes the warp view, `Startup::warp_view`).
pub const SURFACE: (usize, usize) = (640, 480);
