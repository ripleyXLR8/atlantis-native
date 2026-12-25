//! Atlantis Native: the desktop and web front end. It owns the window, turns
//! input into engine events, runs the engine task one step per displayed
//! frame and shows its 640x480 frames scaled to the window, with the HD
//! layer of the frames that have one in the HD mode
//! ([`atlantis_engine::hd`]). It also runs the port's options menu (F10),
//! and on the desktop the game library's screen ([`launcher`]), where the
//! player chooses the edition to play, and now and then at start-up the
//! support screen ([`support`]); the running game can be stopped and
//! another started without leaving the program.

use std::num::NonZeroU32;
use std::rc::Rc;

use atlantis_data::Game;
use atlantis_engine::audio::{Mixer, SilentOut};
use atlantis_engine::hd::{self, tile_for_output, HdCompositor, HdFrame, HdText};
use atlantis_engine::options_menu::{MenuAction, MenuValues, OptionsMenu};
use atlantis_engine::persist::{Graphics, Settings};
use atlantis_engine::subtitles::SubtitleFont;
use atlantis_engine::sys::{Input, Key as EngineKey, MouseButton as EngineButton, Runner, Sys};
use atlantis_engine::warp::{SCREEN_H, SCREEN_W};
use atlantis_engine::{Enhancements, SaveStore, Start};
use web_time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

pub mod a2;
#[cfg(target_arch = "wasm32")]
mod a2_web;
#[cfg(not(target_arch = "wasm32"))]
pub mod a3;
#[cfg(target_arch = "wasm32")]
mod a3_web;
/// Atlantis Evolution, on the desktop and in the browser.
pub mod a4;
#[cfg(not(target_arch = "wasm32"))]
mod a4_gl;
#[cfg(target_arch = "wasm32")]
#[path = "a4_gl_web.rs"]
mod a4_gl;
#[cfg(target_arch = "wasm32")]
mod a4_prefetch;
#[cfg(all(test, target_arch = "wasm32"))]
mod a4_wasm_tests;
/// Atlantis V's development entry (`--atlantis5`).
#[cfg(not(target_arch = "wasm32"))]
pub mod a5;
mod a5_bar;
#[cfg(not(target_arch = "wasm32"))]
pub mod a5_copy;
#[cfg(target_arch = "wasm32")]
mod a5_web;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
mod android_frame;
#[cfg(target_os = "android")]
mod android_saf;
mod audio_out;
#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(not(target_arch = "wasm32"))]
pub mod desktop;
pub mod dock_icon;
#[cfg(target_arch = "wasm32")]
mod gl_cube;
#[cfg(target_arch = "wasm32")]
mod gl_present;
pub mod guide;
#[cfg(not(target_arch = "wasm32"))]
pub mod launcher;
#[cfg(not(target_arch = "wasm32"))]
pub mod launcher_art;
#[cfg(not(target_arch = "wasm32"))]
pub mod library;
pub mod locale;
#[cfg(not(target_arch = "wasm32"))]
pub mod session;
#[cfg(not(target_arch = "wasm32"))]
pub mod setup;
#[cfg(not(target_arch = "wasm32"))]
pub mod support;
mod vk;
#[cfg(not(target_arch = "wasm32"))]
pub mod watchdog;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod web_layout;
#[cfg(any(target_arch = "wasm32", test))]
mod web_pace;

const W: usize = SCREEN_W;
const H: usize = SCREEN_H;

/// The engine's pace: one step per frame of 1/60 s. The original's loops
/// are not paced; ScummVM's port waits for the display.
const FRAME: Duration = Duration::from_micros(16_667);
/// An engine step longer than this is logged.
const SLOW_STEP: Duration = Duration::from_millis(100);

/// Where the 640x480 picture sits in the window (the game library's
/// screen: `w` x 480, wider in a wide window).
#[derive(Clone, Copy, Default)]
struct Viewport {
    ox: f64,
    oy: f64,
    scale: f64,
    /// The screen's width in units (0: 640).
    w: usize,
}

impl Viewport {
    fn to_screen(self, x: f64, y: f64) -> (i32, i32) {
        if self.scale <= 0.0 {
            return (0, 0);
        }
        let sx = ((x - self.ox) / self.scale).floor() as i32;
        let sy = ((y - self.oy) / self.scale).floor() as i32;
        let w = if self.w == 0 { W } else { self.w };
        (sx.clamp(0, w as i32 - 1), sy.clamp(0, H as i32 - 1))
    }

    fn to_window(self, x: i32, y: i32) -> (f64, f64) {
        (
            self.ox + (f64::from(x) + 0.5) * self.scale,
            self.oy + (f64::from(y) + 0.5) * self.scale,
        )
    }
}

/// Marks the event-loop thread idle again when a handler returns.
#[cfg(not(target_arch = "wasm32"))]
struct WatchdogLeave;

#[cfg(not(target_arch = "wasm32"))]
impl Drop for WatchdogLeave {
    fn drop(&mut self) {
        watchdog::leave();
    }
}

/// The largest HD tile size: 4 times 640x480 on desktop, twice on the web
/// (one thread renders it there).
#[cfg(not(target_arch = "wasm32"))]
const HD_MAX_TILE: usize = hd::MAX_TILE;
#[cfg(target_arch = "wasm32")]
/// In the browser the HD layer is drawn on one core: tiles of 24 (an HD
/// view of 960x720) cost 4.5 ms a frame against 8.1 ms at 32 (measured in
/// WebAssembly).
const HD_MAX_TILE: usize = 24;

/// In the browser with WebGL, the frames are drawn at most this many
/// pixels (1280x960) whatever the canvas's size, and the graphics card
/// enlarges them: the engine draws every pixel on one core there.
#[cfg(target_arch = "wasm32")]
const WEB_MAX_PIXELS: usize = 1280 * 960;

/// The web page shows the keys in columns beside a 4:3 game from this page
/// width (CSS pixels), each this wide with its margins.
#[cfg(target_arch = "wasm32")]
const SIDE_KEYS_MIN_WIDTH: f64 = 1100.0;
#[cfg(target_arch = "wasm32")]
const SIDE_KEYS_WIDTH: f64 = 196.0;

/// Opens the project's Buy Me a Coffee page in the browser.
pub fn open_support_page() {
    #[cfg(not(target_arch = "wasm32"))]
    setup::open_url(guide::SUPPORT_URL);
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target(guide::SUPPORT_URL, "_blank");
    }
}

/// The port's version and the commit it was built from.
pub fn version_string() -> String {
    let commit = env!("ATLANTIS_NATIVE_COMMIT");
    if commit.is_empty() {
        format!("Atlantis Native {}", env!("CARGO_PKG_VERSION"))
    } else {
        format!("Atlantis Native {} ({commit})", env!("CARGO_PKG_VERSION"))
    }
}

pub struct App {
    window: Option<Rc<Window>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    /// Android: the window's buffers written directly (in place of
    /// softbuffer's surface, which makes a new screen-sized buffer each
    /// frame and copies it byte by byte), from `frame_px`, the frame
    /// drawn at the window's size and kept between frames.
    #[cfg(target_os = "android")]
    native: Option<android_frame::Frame>,
    #[cfg(target_os = "android")]
    frame_px: Vec<u32>,
    /// The browser: WebGL presents the frames (the 2D canvas, `surface`,
    /// without it), drawn first into `gl_frame` (an HD frame at most
    /// `WEB_MAX_PIXELS`) or `gl_small` (the original's 640x480).
    #[cfg(target_arch = "wasm32")]
    gl: Option<gl_present::GlPresenter>,
    #[cfg(target_arch = "wasm32")]
    gl_frame: Vec<u32>,
    /// The HD view drawn by the graphics card (shared with the engine).
    #[cfg(target_arch = "wasm32")]
    gl_view: Option<Rc<std::cell::RefCell<gl_present::GlView>>>,
    /// The HD picture composed by the graphics card, the frame's sharp
    /// text as an overlay for it, and the rows that overlay used.
    #[cfg(target_arch = "wasm32")]
    gl_compose: Option<gl_present::GlCompose>,
    #[cfg(target_arch = "wasm32")]
    gl_text: Vec<u32>,
    #[cfg(target_arch = "wasm32")]
    gl_text_rows: Option<(usize, usize)>,
    #[cfg(target_arch = "wasm32")]
    gl_small: Vec<u32>,
    sys: Rc<Sys>,
    runner: Option<Runner>,
    /// Shown without a game: a test pattern.
    pattern: Vec<u16>,
    start: Instant,
    next_frame: Instant,
    viewport: Viewport,
    /// Source column of each window column, for the current width.
    col_map: Vec<usize>,
    /// The frame's width `col_map` was made for.
    col_map_w: usize,
    /// The pointer lock as applied to the window.
    locked: bool,
    /// Alt is held (Alt+Enter: full screen).
    alt: bool,
    /// The window's title: the port and the game's release.
    title: String,
    /// The window opens in full screen (`--fullscreen`), whatever the
    /// setting.
    start_fullscreen: bool,
    /// The game's "Start in full screen" (its `settings.ini`): the window
    /// opens in full screen, and goes to full screen when the game starts
    /// in a window already open (the game library's, the support
    /// screen's); switching full screen during a game sets it (desktop).
    fullscreen_setting: bool,
    /// The window's full screen state as last known (`None` before the
    /// window opens): a change found by [`App::fullscreen_seen`] that no
    /// key made (macOS's green button, the window manager) sets the
    /// setting too while a game runs.
    known_fullscreen: Option<bool>,
    /// When the window's full screen state was last read at a redraw.
    #[cfg(not(target_arch = "wasm32"))]
    fullscreen_checked: Instant,
    /// The window's icon: the player's atlantis.exe icon.
    icon: Option<atlantis_data::exe_icon::Icon>,
    /// The lock fell back to confining the pointer (Windows, X11): the
    /// system pointer is then kept at the centre of the window.
    confined: bool,
    /// The window has the keyboard focus.
    focused: bool,
    /// Raw device motion arrives (desktop): window cursor motion is then
    /// not used for the relative look.
    raw_motion: bool,
    last_cursor: Option<(f64, f64)>,
    /// Fractions of the relative motion not yet sent.
    rel_acc: (f64, f64),
    audio: Option<cpal::Stream>,
    /// Set by the output when its device goes away (a headset unplugged):
    /// the stream is then opened again on the default device, or the mix
    /// played out silently ([`App::output_lost`]).
    #[cfg(not(target_arch = "wasm32"))]
    audio_lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The browser starts sound only after a user gesture.
    audio_pending: bool,
    /// Without a sound output (in the browser until the sound starts, on
    /// the desktop when no device opens): the mixer played out silently
    /// at the game's clock, so that its voices advance and end as with an
    /// output.
    silent: Option<SilentOut>,
    /// In the browser: when the page was hidden (the game held and
    /// silent since then), and the last redraw (a longer pause of the
    /// redraws is not game time).
    #[cfg(target_arch = "wasm32")]
    hidden_at: Option<Instant>,
    #[cfg(target_arch = "wasm32")]
    last_redraw: Option<Instant>,
    /// In the browser: the keys held, let go when the page loses the
    /// focus (no release reaches it then).
    #[cfg(target_arch = "wasm32")]
    keys_held: Vec<EngineKey>,
    /// The port's options menu (F10); the game is paused while it is open,
    /// since `paused_at`.
    menu: OptionsMenu,
    menu_font: Option<SubtitleFont>,
    menu_frame: Vec<u16>,
    /// The game library's screen (desktop).
    launcher_frame: Vec<u16>,
    /// Its text and ornaments, drawn at the window's resolution, and the
    /// window's last picture of the screen with what it was drawn from
    /// (the items, the window's size), shown again while they hold.
    #[cfg(not(target_arch = "wasm32"))]
    launcher_text: Vec<launcher_art::Item>,
    #[cfg(not(target_arch = "wasm32"))]
    launcher_shown: (Vec<launcher_art::Item>, usize, usize, Vec<u32>),
    paused_at: Option<Instant>,
    graphics: Graphics,
    /// Where the graphics mode is saved (`settings.ini`).
    saves: Option<Rc<dyn SaveStore>>,
    /// The HD mode's composition, and the options menu's text drawn sharp.
    compositor: HdCompositor,
    menu_text: HdText,
    /// The game library and its screen (desktop).
    #[cfg(not(target_arch = "wasm32"))]
    session: Option<session::Session>,
    /// The support screen, while it is shown (desktop).
    #[cfg(not(target_arch = "wasm32"))]
    support: Option<support::Shown>,
    /// Android: the touch screen as the mouse, and when the activity
    /// went to the background (the game's clock stopped since).
    #[cfg(target_os = "android")]
    touch: android::TouchState,
    #[cfg(target_os = "android")]
    suspended_at: Option<Instant>,
    /// Android: the bag button in the black bar right of the picture
    /// (window pixels, as last drawn), when shown.
    #[cfg(target_os = "android")]
    bag_button: Option<android::Rect>,
    /// Android: the options menu's button in the black bar left of the
    /// picture, when shown.
    #[cfg(target_os = "android")]
    menu_button: Option<android::Rect>,
    /// Android: Atlantis II, III or Evolution found in the chosen folder,
    /// played once this front end's event loop ends.
    #[cfg(target_os = "android")]
    android_other: Option<android::OtherGame>,
}

impl App {
    /// Opens the window in full screen (F switches it back), whatever the
    /// game's "Start in full screen" says (which this does not change).
    pub fn with_fullscreen(mut self, on: bool) -> App {
        self.start_fullscreen = on;
        self
    }

    /// Whether the window opens in full screen: `--fullscreen`, or the
    /// game's "Start in full screen" on the desktop (the browser puts the
    /// page in full screen only on a key or a click: F, F11, Alt+Enter or
    /// its button).
    fn opens_fullscreen(&self) -> bool {
        self.start_fullscreen || (cfg!(not(target_arch = "wasm32")) && self.fullscreen_setting)
    }

    /// The game's "Start in full screen" set to `on` and saved in its
    /// `settings.ini` (the options menu, the full screen keys).
    fn store_fullscreen(&mut self, on: bool) {
        self.fullscreen_setting = on;
        log::info!("start in full screen: {on}");
        if let Some(saves) = &self.saves {
            let mut s = Settings::load(saves.as_ref()).unwrap_or_default();
            if s.fullscreen != on {
                s.fullscreen = on;
                s.save(saves.as_ref());
            }
        }
    }

    /// The window found in full screen (`actual`) or not: a change from
    /// the state last known, while a game runs, is the player's choice
    /// made outside the port's keys (macOS's green button or its own full
    /// screen, a window manager's): saved as [`App::store_fullscreen`]
    /// saves the keys'. The first state seen (the window just opened, the
    /// game library's screen) is only noted. Desktop only: the browser
    /// leaves full screen on Escape, and the web build has no setting.
    #[cfg(not(target_arch = "wasm32"))]
    fn fullscreen_seen(&mut self, actual: bool) {
        let before = self.known_fullscreen.replace(actual);
        let changed = before.is_some_and(|b| b != actual);
        if changed && self.has_game() {
            self.store_fullscreen(actual);
        }
    }

    /// [`App::fullscreen_seen`] with the window's state as winit reports
    /// it (desktop).
    #[cfg(not(target_arch = "wasm32"))]
    fn check_fullscreen(&mut self) {
        if let Some(full) = self.window.as_ref().map(|w| w.fullscreen().is_some()) {
            self.fullscreen_checked = Instant::now();
            self.fullscreen_seen(full);
        }
    }

    /// A front end for `runner` (the engine task on `sys`), or a test
    /// pattern without one.
    pub fn new(sys: Rc<Sys>, runner: Option<Runner>) -> App {
        let pattern = (0..W * H)
            .map(|i| (((i % W) * 31 / W) << 11 | ((i / W) * 63 / H) << 5) as u16)
            .collect();
        let now = Instant::now();
        App {
            window: None,
            surface: None,
            #[cfg(target_os = "android")]
            native: None,
            #[cfg(target_os = "android")]
            frame_px: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            gl: None,
            #[cfg(target_arch = "wasm32")]
            gl_frame: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            gl_view: None,
            #[cfg(target_arch = "wasm32")]
            gl_compose: None,
            #[cfg(target_arch = "wasm32")]
            gl_text: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            gl_text_rows: None,
            #[cfg(target_arch = "wasm32")]
            gl_small: Vec::new(),
            sys,
            runner,
            pattern,
            start: now,
            next_frame: now,
            viewport: Viewport::default(),
            col_map: Vec::new(),
            col_map_w: 0,
            locked: false,
            alt: false,
            title: "Atlantis Native".to_string(),
            start_fullscreen: false,
            fullscreen_setting: false,
            known_fullscreen: None,
            #[cfg(not(target_arch = "wasm32"))]
            fullscreen_checked: now,
            icon: None,
            confined: false,
            focused: true,
            raw_motion: false,
            last_cursor: None,
            rel_acc: (0.0, 0.0),
            audio: None,
            #[cfg(not(target_arch = "wasm32"))]
            audio_lost: Default::default(),
            audio_pending: true,
            #[cfg(target_arch = "wasm32")]
            silent: Some(SilentOut::from_ms(0)),
            #[cfg(not(target_arch = "wasm32"))]
            silent: None,
            #[cfg(target_arch = "wasm32")]
            hidden_at: None,
            #[cfg(target_arch = "wasm32")]
            last_redraw: None,
            #[cfg(target_arch = "wasm32")]
            keys_held: Vec::new(),
            menu: {
                let mut m = OptionsMenu::new();
                m.set_fullscreen_entry(cfg!(not(target_arch = "wasm32")));
                m
            },
            menu_font: None,
            menu_frame: Vec::new(),
            launcher_frame: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            launcher_text: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            launcher_shown: (Vec::new(), 0, 0, Vec::new()),
            paused_at: None,
            graphics: Graphics::Original,
            saves: None,
            compositor: HdCompositor::new(),
            menu_text: HdText::default(),
            #[cfg(not(target_arch = "wasm32"))]
            session: None,
            #[cfg(not(target_arch = "wasm32"))]
            support: None,
            #[cfg(target_os = "android")]
            touch: android::TouchState::default(),
            #[cfg(target_os = "android")]
            suspended_at: None,
            #[cfg(target_os = "android")]
            bag_button: None,
            #[cfg(target_os = "android")]
            menu_button: None,
            #[cfg(target_os = "android")]
            android_other: None,
        }
    }

    /// The game's release (see [`atlantis_data::Edition`]): in the
    /// window's title and at the foot of the options menu, with the
    /// port's version; and the bug fixes of its build
    /// ([`atlantis_engine::BugFix::of_game`]), which the options menu's
    /// "Choose the bug fixes..." lists.
    pub fn with_edition(
        mut self,
        edition: &atlantis_data::Edition,
        fixes: Vec<atlantis_engine::BugFix>,
    ) -> App {
        self.set_edition(Some((edition, fixes)));
        self
    }

    /// [`App::with_edition`] on a running front end; `None` without a game.
    fn set_edition(
        &mut self,
        edition: Option<(&atlantis_data::Edition, Vec<atlantis_engine::BugFix>)>,
    ) {
        match edition {
            Some((edition, fixes)) => {
                self.title = format!("Atlantis Native - {edition}");
                self.menu
                    .set_info(vec![format!("Game: {edition}"), version_string()]);
                self.menu.set_game(Some(&edition.to_string()), Some(fixes));
            }
            None => {
                self.title = "Atlantis Native".to_string();
                self.menu.set_info(vec![version_string()]);
                self.menu.set_game(None, None);
            }
        }
        if let Some(w) = &self.window {
            w.set_title(&self.title);
        }
    }

    /// The window's icon, read from the player's `atlantis.exe` (the port
    /// distributes none of the game's data).
    fn window_icon(&self) -> Option<winit::window::Icon> {
        let i = self.icon.as_ref()?;
        winit::window::Icon::from_rgba(i.rgba.clone(), i.width, i.height).ok()
    }

    pub fn with_icon(mut self, icon: Option<atlantis_data::exe_icon::Icon>) -> App {
        self.icon = icon;
        self
    }

    /// [`App::with_icon`] on a running front end (the window's, the
    /// taskbar's and the Dock's icon change at once; without an icon they
    /// keep theirs).
    #[cfg(not(target_arch = "wasm32"))]
    fn set_icon(&mut self, icon: Option<atlantis_data::exe_icon::Icon>) {
        if icon.is_none() {
            return;
        }
        self.icon = icon;
        if let Some(w) = &self.window {
            w.set_window_icon(self.window_icon());
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                w.set_taskbar_icon(self.window_icon());
            }
        }
        #[cfg(target_os = "macos")]
        if self.window.is_some() {
            if let Some(icon) = &self.icon {
                dock_icon::set(icon);
            }
        }
    }

    /// `--widescreen`: the widescreen option on for this run (not saved).
    pub fn force_widescreen(&mut self) {
        let mut o = self.sys.hd_options();
        o.widescreen = true;
        self.sys.set_hd_options(o);
    }

    /// The graphics mode to start with, and the store its changes in the
    /// options menu are saved to (the HD options are read from it).
    pub fn with_graphics(mut self, graphics: Graphics, saves: Option<Rc<dyn SaveStore>>) -> App {
        self.set_graphics(graphics, saves);
        self
    }

    fn set_graphics(&mut self, graphics: Graphics, saves: Option<Rc<dyn SaveStore>>) {
        self.graphics = graphics;
        let stored = saves.as_ref().and_then(|s| Settings::load(s.as_ref()));
        if let Some(s) = &stored {
            self.sys.set_hd_options(s.hd);
        }
        self.fullscreen_setting = stored.is_some_and(|s| s.fullscreen);
        self.saves = saves;
    }

    /// Starts the engine task `runner` on `sys` in place of the game
    /// running, if any (see [`App::stop_game`]): its graphics mode and
    /// store, its release and icon in the window, its sound.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn install_game(
        &mut self,
        (sys, runner): (Rc<Sys>, Runner),
        graphics: Graphics,
        saves: Rc<dyn SaveStore>,
        (edition, fixes): (&atlantis_data::Edition, Vec<atlantis_engine::BugFix>),
        icon: Option<atlantis_data::exe_icon::Icon>,
    ) {
        self.stop_game();
        self.sys = sys;
        self.runner = Some(runner);
        self.set_graphics(graphics, Some(saves));
        self.set_edition(Some((edition, fixes)));
        self.set_icon(icon);
        // "Start in full screen" in a window already open (the game
        // library's, the support screen's).
        if self.fullscreen_setting {
            if let Some(w) = &self.window {
                if w.fullscreen().is_none() {
                    w.set_fullscreen(Some(Fullscreen::Borderless(None)));
                }
            }
        }
        // The state the game starts in: a change made before (on the game
        // library's screen) is not the game's choice.
        if let Some(w) = &self.window {
            self.known_fullscreen = Some(self.fullscreen_setting || w.fullscreen().is_some());
        }
        let now = Instant::now();
        self.start = now;
        self.next_frame = now;
        if let Some(w) = self.window.clone() {
            // The game draws its own cursors.
            w.set_cursor_visible(false);
            self.start_audio();
            w.request_redraw();
        }
    }

    /// Stops the game running, if any: its engine task is dropped (the
    /// engine runs on this thread; its worker threads are scoped to each
    /// frame, so none is left), its sound stream closed, the pointer
    /// freed and the options menu closed. The front end is then without a
    /// game, on a blank system.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stop_game(&mut self) {
        if self.runner.take().is_some() {
            log::info!("game stopped");
        }
        self.save_play_time();
        if let Some(s) = &mut self.session {
            s.play_clock.pause();
        }
        self.audio = None;
        self.audio_pending = true;
        if self.menu.is_open() {
            self.menu.close();
        }
        self.paused_at = None;
        self.sys = Sys::new(Mixer::new());
        self.saves = None;
        self.fullscreen_setting = false;
        self.locked = false;
        self.confined = false;
        self.raw_motion = false;
        self.last_cursor = None;
        self.rel_acc = (0.0, 0.0);
        self.compositor = HdCompositor::new();
        self.menu_text = HdText::default();
        self.menu_frame.clear();
        self.set_edition(None);
        if let Some(w) = &self.window {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
            w.set_cursor_visible(true);
            w.request_redraw();
        }
    }

    /// Whether a game is running (not the game library's screen).
    pub fn has_game(&self) -> bool {
        self.runner.is_some()
    }

    /// Full screen on or off (borderless, on the window's monitor; in
    /// the browser the canvas fills the screen). On the desktop the game's
    /// "Start in full screen" follows: the window opens the way the player
    /// left it.
    fn toggle_fullscreen(&mut self) {
        // In the browser, the page's own full screen: it caps the canvas's
        // size (see web/index.html), which the canvas's own full screen
        // cannot.
        #[cfg(target_arch = "wasm32")]
        {
            let toggle = web_sys::window()
                .and_then(|w| js_sys::Reflect::get(&w, &"atlantisToggleFullscreen".into()).ok());
            use wasm_bindgen::JsCast;
            if let Some(f) = toggle.and_then(|f| f.dyn_into::<js_sys::Function>().ok()) {
                let _ = f.call0(&wasm_bindgen::JsValue::NULL);
                return;
            }
        }
        let Some(w) = &self.window else { return };
        let full = w.fullscreen().is_some();
        w.set_fullscreen((!full).then_some(Fullscreen::Borderless(None)));
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.known_fullscreen = Some(!full);
            self.store_fullscreen(!full);
        }
    }

    /// Opens the options menu: the game pauses (its clock and its sound),
    /// the system pointer is free.
    fn open_menu(&mut self) {
        if self.menu.is_open() {
            return;
        }
        self.menu.open();
        self.paused_at = Some(Instant::now());
        // The time in the menu is not play.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(s) = &mut self.session {
            s.play_clock.pause();
        }
        self.sys.mixer.set_paused(true);
        if let Some(w) = &self.window {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
            w.set_cursor_visible(true);
            w.request_redraw();
        }
        self.locked = false;
        self.last_cursor = None;
    }

    /// The menu closed: the game goes on where it was.
    fn close_menu(&mut self) {
        self.menu.close();
        if let Some(t) = self.paused_at.take() {
            let now = Instant::now();
            self.start += now.duration_since(t);
            self.next_frame = now;
        }
        // (the menu's time is not a pause of the redraws)
        #[cfg(target_arch = "wasm32")]
        {
            self.last_redraw = None;
        }
        self.sys.mixer.set_paused(false);
        if let Some(w) = &self.window {
            if self.runner.is_some() {
                w.set_cursor_visible(false);
            }
        }
        // The engine's pointer lock is applied again.
        self.locked = false;
        self.apply_pointer();
    }

    fn menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::None => {}
            MenuAction::Close => self.close_menu(),
            MenuAction::SetGraphics(g) => {
                self.graphics = g;
                log::info!("graphics: {}", g.name());
                if let Some(saves) = &self.saves {
                    let mut s = Settings::load(saves.as_ref()).unwrap_or_default();
                    s.graphics = g;
                    s.save(saves.as_ref());
                }
            }
            MenuAction::SetHd(o) => {
                // The engine renders the view again at the next frame, the
                // composition takes them at the next redraw.
                self.sys.set_hd_options(o);
                log::info!("HD options: {o:?}");
                if let Some(saves) = &self.saves {
                    let mut s = Settings::load(saves.as_ref()).unwrap_or_default();
                    s.hd = o;
                    s.save(saves.as_ref());
                }
            }
            MenuAction::SetEnhancements(x) => {
                // The engine reads them where it uses them: in force at once
                // (the music mode from the next track). Only what changed
                // is written: `--original` holds for the run without
                // changing `settings.ini`.
                let before = self.sys.enhancements();
                self.sys.set_enhancements(x);
                log::info!("enhancements: {x:?}");
                if let Some(saves) = &self.saves {
                    let mut s = Settings::load(saves.as_ref()).unwrap_or_default();
                    s.enhancements = s.enhancements.with_changes(&before, &x);
                    s.save(saves.as_ref());
                }
            }
            MenuAction::SetFullscreen(on) => self.store_fullscreen(on),
            MenuAction::OpenLibrary => {
                // (the web build has no game library: no such entry)
                #[cfg(not(target_arch = "wasm32"))]
                self.show_launcher(None);
            }
            MenuAction::OpenSupport => open_support_page(),
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn menu_values(&self) -> MenuValues {
        MenuValues {
            graphics: self.graphics,
            hd: self.sys.hd_options(),
            enhancements: self.sys.enhancements(),
            fullscreen: self.fullscreen_setting,
        }
    }

    fn start_audio(&mut self) {
        if self.audio_pending {
            self.audio_pending = false;
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.audio = self.open_output();
                // No device: the mix played into nothing from now on, as
                // Atlantis II does, so that the voices still end.
                self.silent = self
                    .audio
                    .is_none()
                    .then(|| SilentOut::from_ms(self.game_ms()));
            }
            // The browser: silent while the page is hidden (its redraws
            // stop, its sound output does not), even when the change was
            // not seen as held; without an output the mixer goes on being
            // played out silently.
            #[cfg(target_arch = "wasm32")]
            {
                let mixer = self.sys.mixer.clone();
                self.audio = audio_out::start_with(move |out, rate, channels| {
                    if crate::a2_web::page_hidden() {
                        out.fill(0.0);
                    } else {
                        mixer.fill(out, rate, channels);
                    }
                });
                if self.audio.is_some() {
                    self.silent = None;
                }
            }
        }
    }

    /// Without a sound output (in the browser before the sound starts, on
    /// the desktop without a device): the mixer played out up to `ms` of
    /// the game's clock and dropped, as the output would play it (A2's
    /// `play_silent`): a line's voice ends, a sound started before the
    /// first gesture is not heard all at once at it.
    fn play_silent(&mut self, ms: u64) {
        if let Some(s) = &mut self.silent {
            s.play_to(&self.sys.mixer, ms);
        }
    }

    /// The default device's stream pulling from the mixer, watched for
    /// the device going away.
    #[cfg(not(target_arch = "wasm32"))]
    fn open_output(&self) -> Option<cpal::Stream> {
        let mixer = self.sys.mixer.clone();
        audio_out::start_watched(
            move |out, rate, channels| mixer.fill(out, rate, channels),
            self.audio_lost.clone(),
        )
    }

    /// The output's device gone while the game plays (cpal calls back no
    /// more): the default device opened again; when there is none, the
    /// mix played out silently from the game's clock `ms`, as without a
    /// device from the start.
    #[cfg(not(target_arch = "wasm32"))]
    fn output_lost(&mut self, ms: u64) {
        use std::sync::atomic::Ordering;
        if !self.audio_lost.swap(false, Ordering::Relaxed) || self.audio.is_none() {
            return;
        }
        log::warn!("audio output lost");
        self.audio = None;
        self.audio = self.open_output();
        if self.audio.is_none() {
            self.silent = Some(SilentOut::from_ms(ms));
        }
    }

    /// The game's clock now (ms since its start).
    #[cfg(not(target_arch = "wasm32"))]
    fn game_ms(&self) -> u64 {
        Instant::now()
            .saturating_duration_since(self.start)
            .as_millis() as u64
    }

    /// In the browser, the page hidden or shown again (another tab, the
    /// browser minimised): hidden, the game is held and silent, as
    /// Atlantis II and III hold it (the browser stops the redraws, not the
    /// sound output); shown, it goes on where it was, the time away not
    /// counted (the options menu's pause keeps its own).
    #[cfg(target_arch = "wasm32")]
    fn set_page_hidden(&mut self, hidden: bool) {
        let now = Instant::now();
        if hidden {
            if self.hidden_at.is_none() {
                self.hidden_at = Some(now);
                self.sys.mixer.set_paused(true);
                self.release_keys();
            }
        } else if let Some(t) = self.hidden_at.take() {
            if !self.menu.is_open() {
                self.start += now.duration_since(t);
                self.next_frame = now;
                self.sys.mixer.set_paused(false);
            }
            self.last_redraw = None;
        }
    }

    /// In the browser: the keys held let go (the page lost the focus).
    #[cfg(target_arch = "wasm32")]
    fn release_keys(&mut self) {
        for k in std::mem::take(&mut self.keys_held) {
            self.sys.push_input(Input::KeyUp(k));
        }
    }

    /// Runs the engine to its next frame when it is due; false once the
    /// engine has ended.
    fn step(&mut self) -> bool {
        if self.menu.is_open() {
            return true; // paused
        }
        #[cfg(target_os = "android")]
        self.feed_touch();
        self.step_paced()
    }

    /// The desktop's pace: a step when the window's timer says one is due.
    #[cfg(not(target_arch = "wasm32"))]
    fn step_paced(&mut self) -> bool {
        let held = self.held_by_inactive_window();
        if self.runner.is_none() {
            return true;
        }
        let now = Instant::now();
        if now < self.next_frame {
            return true;
        }
        self.next_frame += FRAME;
        if self.next_frame < now {
            self.next_frame = now + FRAME; // fell behind: do not catch up
        }
        let ms = now.duration_since(self.start).as_millis() as u64;
        self.output_lost(ms);
        // Without a device the mix is played out at the game's clock, held
        // or not, as an output plays it.
        self.play_silent(ms);
        let Some(runner) = &mut self.runner else {
            return true;
        };
        // With `--original` (`Enhancements::background_run` off), the
        // original's hold while its window is not the active one: no step,
        // the clock and the 200 Hz timer go on (`Runner::hold`).
        if held {
            runner.hold(ms);
            return true;
        }
        let alive = runner.step(ms);
        let took = now.elapsed();
        self.tick_play_time(now);
        if took > SLOW_STEP {
            // A step this long keeps the window from answering the system
            // (Windows closes a window that does not for ~5 s).
            log::warn!("slow engine step: {} ms at {ms} ms", took.as_millis());
        }
        self.apply_pointer();
        alive
    }

    /// The game is held because its window is not the active one, as the
    /// original holds (its input poll `FUN_0041a298` pumps messages while
    /// the WM_ACTIVATEAPP flag 0x00496128 is 0, @ 0x0041a42d): without the
    /// focus, with `Enhancements::background_run` off (`--original`).
    #[cfg(not(target_arch = "wasm32"))]
    fn held_by_inactive_window(&self) -> bool {
        !self.focused && !self.sys.enhancements().background_run
    }

    /// The browser's pace: it asks for a redraw per screen refresh
    /// (`requestAnimationFrame`), at whatever rate the screen has (30 under
    /// a power saver, 144 on a fast screen); each runs the steps of 1/60 s
    /// due since the last ([`web_pace::steps_due`]), each at the time it
    /// was due, so that the game keeps the desktop's 60 steps a second
    /// (a timer before the redraw made the two delays add up and dropped
    /// frames). A hidden page holds the game; a pause of the redraws
    /// longer than [`crate::a2_web::GAP`] (the browser busy) is not game time.
    #[cfg(target_arch = "wasm32")]
    fn step_paced(&mut self) -> bool {
        if self.runner.is_none() {
            return true;
        }
        let now = Instant::now();
        let (audio, held) = (self.audio.is_some(), self.hidden_at.is_some());
        web::note_a1(|s| {
            s.audio = audio;
            s.held = held;
        });
        if held {
            self.last_redraw = None;
            return true;
        }
        if let Some(last) = self.last_redraw.replace(now) {
            let gap = now.saturating_duration_since(last);
            if gap > crate::a2_web::GAP {
                self.start += gap.saturating_sub(FRAME);
                self.next_frame = now;
            }
        }
        let (n, first) = web_pace::steps_due(&mut self.next_frame, now + web_pace::SLACK, FRAME);
        let mut alive = true;
        for i in 0..n {
            let at = (first + FRAME * i).min(now);
            let ms = at.saturating_duration_since(self.start).as_millis() as u64;
            self.play_silent(ms);
            let Some(runner) = &mut self.runner else {
                break;
            };
            let t = Instant::now();
            alive = runner.step(ms);
            web::note_a1(|s| {
                s.steps += 1;
                s.ms = ms;
            });
            let took = t.elapsed();
            if took > SLOW_STEP {
                log::warn!("slow engine step: {} ms at {ms} ms", took.as_millis());
            }
            self.apply_pointer();
            if !alive || self.menu.is_open() {
                break;
            }
        }
        alive
    }

    /// The engine's pointer requests: lock (relative mode) and moves.
    fn apply_pointer(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let want = self.sys.mouse_locked();
        if want != self.locked {
            self.locked = want;
            self.last_cursor = None;
            if want {
                self.grab();
            } else {
                self.confined = false;
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            }
        }
        // Confined instead of locked (Windows has no lock): the system
        // pointer still moves while the view turns on raw motion, reaches
        // the window's edge and a click lands on the title bar or outside.
        // Keep it at the centre while the view looks (the raw motion the
        // look reads is not affected by moving the pointer).
        #[cfg(not(target_arch = "wasm32"))]
        if self.locked && self.confined && self.focused {
            let size = window.inner_size();
            let centre = (f64::from(size.width / 2), f64::from(size.height / 2));
            if window
                .set_cursor_position(PhysicalPosition::new(centre.0, centre.1))
                .is_ok()
            {
                // Without raw motion the look reads the pointer's motion:
                // the move back to the centre is not a motion.
                self.last_cursor = Some(centre);
            }
        }
        if let Some((x, y)) = self.sys.take_warp_request() {
            if !self.locked {
                let (wx, wy) = self.viewport.to_window(x, y);
                let _ = window.set_cursor_position(PhysicalPosition::new(wx, wy));
                self.last_cursor = Some((wx, wy));
            }
        }
    }

    /// Takes the pointer for the relative look: locked where the system
    /// can, confined to the window otherwise.
    fn grab(&mut self) {
        let Some(window) = &self.window else { return };
        self.confined = false;
        // The browser: asked for with the raw motion where it has it
        // ([`crate::a2_web::request_lock`]).
        #[cfg(target_arch = "wasm32")]
        {
            crate::a2_web::request_lock(window);
            return;
        }
        #[allow(unreachable_code)]
        if window.set_cursor_grab(CursorGrabMode::Locked).is_err() {
            match window.set_cursor_grab(CursorGrabMode::Confined) {
                Ok(()) => self.confined = true,
                Err(e) => log::debug!("pointer lock: {e}"),
            }
        }
    }

    fn relative(&mut self, dx: f64, dy: f64) {
        self.rel_acc.0 += dx;
        self.rel_acc.1 += dy;
        let (ix, iy) = (self.rel_acc.0.trunc(), self.rel_acc.1.trunc());
        self.rel_acc.0 -= ix;
        self.rel_acc.1 -= iy;
        if ix != 0.0 || iy != 0.0 {
            self.sys.push_input(Input::MouseDelta {
                dx: ix as i32,
                dy: iy as i32,
            });
        }
    }

    /// In the browser, outside full screen: the canvas fitted to the page
    /// ([`web::fit_canvas`]), wider with the HD mode's widescreen.
    #[cfg(target_arch = "wasm32")]
    fn fit_canvas(&self) {
        let Some(w) = &self.window else { return };
        let wide = self.graphics == Graphics::Hd && self.sys.hd_options().widescreen;
        web::fit_canvas(w, wide);
    }

    fn redraw(&mut self) {
        #[cfg(target_arch = "wasm32")]
        self.fit_canvas();
        let Some(window) = &self.window else {
            return;
        };
        let size = window.inner_size();
        let (Some(nw), Some(nh)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        // The size the frame is drawn at: the window's; in the browser with
        // WebGL at most WEB_MAX_PIXELS of it, `k` times the window's, and
        // in HD a picture no taller than the HD view (its pixels are then
        // copied, and the graphics card alone enlarges them).
        #[cfg(target_arch = "wasm32")]
        let (size, k) = if self.gl.is_some() {
            let (ww, wh) = (size.width as f64, size.height as f64);
            let mut k = (WEB_MAX_PIXELS as f64 / (ww * wh)).sqrt().min(1.0);
            if self.graphics == Graphics::Hd {
                let picture_h = wh.min(ww * H as f64 / W as f64);
                k = k.min((HD_MAX_TILE * H / 16) as f64 / picture_h);
            }
            let s = winit::dpi::PhysicalSize::new(
                ((ww * k).round() as u32).max(1),
                ((wh * k).round() as u32).max(1),
            );
            (s, size.width as f64 / s.width as f64)
        } else {
            (size, 1.0)
        };
        #[cfg(target_arch = "wasm32")]
        let window_size = (nw.get(), nh.get());
        #[cfg(target_arch = "wasm32")]
        let gl_on = self.gl.is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let gl_on = false;
        #[cfg(not(target_os = "android"))]
        let mut soft_buf = None;
        // (Android: no softbuffer surface; see `native`)
        #[cfg(target_os = "android")]
        let soft_buf: Option<softbuffer::Buffer<'_, Rc<Window>, Rc<Window>>> = None;
        #[cfg(target_arch = "wasm32")]
        let buf: &mut [u32] = if gl_on {
            self.gl_frame
                .resize(size.width as usize * size.height as usize, 0);
            &mut self.gl_frame
        } else {
            let Some(surface) = &mut self.surface else {
                return;
            };
            surface.resize(nw, nh).unwrap();
            soft_buf.insert(surface.buffer_mut().unwrap())
        };
        #[cfg(target_os = "android")]
        let buf: &mut [u32] = {
            let _ = (nw, nh);
            if self.native.is_none() {
                return;
            }
            self.frame_px
                .resize(size.width as usize * size.height as usize, 0);
            &mut self.frame_px
        };
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        let buf: &mut [u32] = {
            let Some(surface) = &mut self.surface else {
                return;
            };
            surface.resize(nw, nh).unwrap();
            soft_buf.insert(surface.buffer_mut().unwrap())
        };
        // The support screen or the game library's screen, drawn in
        // `launcher_frame`.
        // The library's text is drawn after the frame is scaled to the
        // window, sharp at its resolution (in the frame when the options
        // menu is open over it).
        #[cfg(not(target_arch = "wasm32"))]
        self.launcher_text.clear();
        // Android: the game library's screen as wide as the window (640
        // under the options menu, which is drawn on a 640x480 frame).
        #[cfg(target_os = "android")]
        {
            let wide = if self.menu.is_open() {
                W
            } else {
                (size.width as usize * H / (size.height as usize).max(1)).max(W)
            };
            if let Some(l) = self.session.as_mut().and_then(|s| s.launcher_mut()) {
                l.set_width(wide);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let launcher = support::draw_support(self.support.as_ref(), &mut self.launcher_frame)
            || session::draw_launcher(
                self.session.as_ref(),
                &mut self.launcher_frame,
                (!self.menu.is_open()).then_some(&mut self.launcher_text),
            );
        #[cfg(target_arch = "wasm32")]
        let launcher = false;
        let (sw, sh) = (size.width as usize, size.height as usize);
        // The height the picture fits in: the window's; on Android the
        // part above the on-screen keyboard while it is shown.
        #[cfg(not(target_os = "android"))]
        let fit_h = sh;
        #[cfg(target_os = "android")]
        let fit_h = sh.saturating_sub(android_saf::ime_height()).max(sh / 4);
        // The frame's width: 640, the game library's screen's own (wider
        // in a wide window on Android).
        let fw = if launcher {
            (self.launcher_frame.len() / H).max(W)
        } else {
            W
        };
        // Nearest scaling keeping the aspect, black bars.
        let scale = (sw as f64 / fw as f64).min(fit_h as f64 / H as f64);
        let (dw, dh) = ((fw as f64 * scale) as usize, (H as f64 * scale) as usize);
        let (ox, oy) = ((sw - dw) / 2, (fit_h - dh) / 2);
        self.viewport = Viewport {
            ox: ox as f64,
            oy: oy as f64,
            scale,
            w: fw,
        };
        // The pointer is in window pixels.
        #[cfg(target_arch = "wasm32")]
        {
            self.viewport = Viewport {
                ox: ox as f64 * k,
                oy: oy as f64 * k,
                scale: scale * k,
                w: fw,
            };
        }
        // The HD tile the engine draws its next frames at.
        let tile = match self.graphics {
            Graphics::Hd if !launcher => tile_for_output(sw, sh, HD_MAX_TILE),
            _ => None,
        };
        self.sys.set_hd_tile(tile);
        // Widescreen: the tile columns of panorama that fill the black
        // bars on each side (a tile is dw / 40 output pixels wide).
        let side = match tile {
            Some(_) if self.sys.hd_options().widescreen && dw > 0 => {
                (ox * 40).div_ceil(dw).min(hd::MAX_SIDE_TILES)
            }
            _ => 0,
        };
        self.sys.set_hd_side_tiles(side);
        let screen = self.sys.screen.borrow();
        let mut frame: &[u16] = if launcher {
            &self.launcher_frame
        } else if self.runner.is_some() {
            &screen
        } else {
            &self.pattern
        };
        let hd_mode = tile.is_some();
        // Android: the bag and menu buttons while a game is played (not over the
        // library, the options menu, or the on-screen keyboard).
        #[cfg(target_os = "android")]
        let bag_shown =
            !launcher && self.runner.is_some() && !self.menu.is_open() && !self.touch.typing();
        if self.menu.is_open() {
            self.menu_frame.clear();
            self.menu_frame.extend_from_slice(frame);
            let values = MenuValues {
                graphics: self.graphics,
                hd: self.sys.hd_options(),
                enhancements: self.sys.enhancements(),
                fullscreen: self.fullscreen_setting,
            };
            let font = self.menu_font.get_or_insert_with(SubtitleFont::new);
            let text = hd_mode.then_some(&mut self.menu_text);
            self.menu
                .draw_recording(&mut self.menu_frame, font, values, text);
            frame = &self.menu_frame;
        }
        // (the graphics card's composition needs no buffer: cleared when
        // the processor composes)
        #[cfg(target_arch = "wasm32")]
        let card_compose = hd_mode && self.gl_compose.is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let card_compose = false;
        if (hd_mode || !gl_on) && !card_compose {
            buf.fill(0);
        }
        if hd_mode {
            // HD: the layer, the interface art upscaled, the text sharp.
            let running = self.runner.is_some();
            let layer = self.sys.hd.borrow();
            let text = self.sys.hd_text.borrow();
            let video = self.sys.hd_video.borrow();
            let mut texts: Vec<&HdText> = Vec::new();
            if running && self.sys.hd_text_shown() {
                texts.push(&text);
            }
            if self.menu.is_open() {
                texts.push(&self.menu_text);
            }
            let f = HdFrame {
                screen: frame,
                layer: (running && self.sys.hd_shown()).then_some(&*layer),
                texts: &texts,
                photo: running && self.sys.photo_shown(),
                video_pano: Some(&*video).filter(|v| running && v.active),
            };
            #[cfg(target_arch = "wasm32")]
            if card_compose {
                let view = self.gl_view.as_ref().map(|v| v.borrow());
                let card_view = f
                    .layer
                    .filter(|l| l.on_card)
                    .map(|l| view.as_ref().and_then(|v| v.picture(l.card_gen)));
                let c = CardCompose {
                    gl: self.gl.as_mut(),
                    gc: self.gl_compose.as_mut(),
                    card_view,
                    compositor: &mut self.compositor,
                    text: &mut self.gl_text,
                    text_rows: &mut self.gl_text_rows,
                    opts: self.sys.hd_options(),
                    check: self.sys.view_check.get(),
                };
                let done = compose_on_card(
                    c,
                    f,
                    window_size,
                    k,
                    (sw, sh),
                    (ox, oy, dw, dh),
                    &mut |_, _, _| false,
                );
                drop(view);
                if done {
                    drop((layer, text, video));
                    return;
                }
                // (composed by the processor after all)
                buf.fill(0);
            }
            // The view on the graphics card: its drawing and its rectangle
            // (the picture's, with the widescreen sides).
            let card = (f.layer.is_some_and(|l| l.on_card)).then(|| {
                let cw = layer.width - 2 * layer.side;
                let sd = if layer.side > 0 {
                    layer.side * dw / cw
                } else {
                    0
                };
                (layer.card_gen, ox as i64 - sd as i64, dw + 2 * sd)
            });
            self.compositor
                .compose(f, self.sys.hd_options(), &mut buf[..], sw, ox, oy, dw, dh);
            drop((layer, text, video));
            #[cfg(not(target_arch = "wasm32"))]
            let _ = card;
            #[cfg(target_os = "android")]
            {
                self.bag_button = android::draw_button(
                    &mut buf[..],
                    sw,
                    (ox + dw, sw - ox - dw),
                    fit_h,
                    bag_shown,
                    android::Button::Bag,
                );
                self.menu_button = android::draw_button(
                    &mut buf[..],
                    sw,
                    (0, ox),
                    fit_h,
                    bag_shown,
                    android::Button::Menu,
                );
            }
            #[cfg(target_arch = "wasm32")]
            if let Some(gl) = &mut self.gl {
                // The whole frame enlarged to the canvas, over the card's
                // view.
                let (ww, wh) = window_size;
                let view = self.gl_view.as_ref().map(|v| v.borrow());
                let under = card.and_then(|(gen, x, w)| {
                    let r = |v: f64| (v * k).round() as i32;
                    let rect = (
                        r(x as f64),
                        r(oy as f64),
                        r((x + w as i64) as f64) - r(x as f64),
                        r((oy + dh) as f64) - r(oy as f64),
                    );
                    let t = view.as_ref().and_then(|v| v.picture(gen));
                    if t.is_none() {
                        log::warn!("HD view {gen} not on the graphics card");
                    }
                    t.map(|t| (t, rect))
                });
                gl.present(
                    window_size,
                    &self.gl_frame,
                    (sw as u32, sh as u32),
                    (0, 0, ww as i32, wh as i32),
                    true,
                    under,
                );
            }
            if let Some(b) = soft_buf {
                b.present().unwrap();
            }
            #[cfg(target_os = "android")]
            post_native(&mut self.native, &self.frame_px, sw, sh);
            return;
        }
        // WebGL: the original's 640x480 pixels go to the graphics card as
        // they are and it scales them into the picture.
        #[cfg(target_arch = "wasm32")]
        if let Some(gl) = &mut self.gl {
            let lut = hd::rgb565_to_888();
            self.gl_small.clear();
            self.gl_small
                .extend(frame.iter().map(|&p| lut[usize::from(p)]));
            let r = |v: usize| (v as f64 * k).round() as i32;
            gl.present(
                window_size,
                &self.gl_small,
                (W as u32, H as u32),
                (r(ox), r(oy), r(ox + dw) - r(ox), r(oy + dh) - r(oy)),
                false,
                None,
            );
            return;
        }
        // The library's screen as last shown: shown again.
        #[cfg(not(target_arch = "wasm32"))]
        if launcher && !self.launcher_text.is_empty() {
            let (items, w, h, px) = &self.launcher_shown;
            if (*w, *h) == (sw, sh) && *items == self.launcher_text && px.len() == buf.len() {
                buf.copy_from_slice(px);
                if let Some(b) = soft_buf {
                    b.present().unwrap();
                }
                #[cfg(target_os = "android")]
                post_native(&mut self.native, &self.frame_px, sw, sh);
                return;
            }
        }
        // RGB565 -> XRGB8888 table and source column per window column,
        // built once (the per-pixel arithmetic was the cost in the browser).
        let lut = hd::rgb565_to_888();
        if self.col_map.len() != dw || self.col_map_w != fw {
            self.col_map = (0..dw).map(|x| x * fw / dw).collect();
            self.col_map_w = fw;
        }
        let mut prev_src = usize::MAX;
        for y in 0..dh {
            let src_y = y * H / dh;
            let start = (oy + y) * sw + ox;
            if src_y == prev_src {
                // same source row as the line above: copy it
                buf.copy_within(start - sw..start - sw + dw, start);
                continue;
            }
            prev_src = src_y;
            let src_row = &frame[src_y * fw..][..fw];
            for (d, &x) in buf[start..start + dw].iter_mut().zip(&self.col_map) {
                *d = lut[usize::from(src_row[x])];
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if launcher && !self.launcher_text.is_empty() {
            let mut win = launcher_art::Window {
                px: &mut buf[..],
                stride: sw,
                rect: (ox, oy, dw, dh),
                width: fw,
            };
            for item in &self.launcher_text {
                launcher_art::draw(&mut win, item);
            }
            self.launcher_shown = (self.launcher_text.clone(), sw, sh, buf.to_vec());
        }
        #[cfg(target_os = "android")]
        {
            self.bag_button = android::draw_button(
                &mut buf[..],
                sw,
                (ox + dw, sw - ox - dw),
                fit_h,
                bag_shown,
                android::Button::Bag,
            );
            self.menu_button = android::draw_button(
                &mut buf[..],
                sw,
                (0, ox),
                fit_h,
                bag_shown,
                android::Button::Menu,
            );
        }
        if let Some(b) = soft_buf {
            b.present().unwrap();
        }
        #[cfg(target_os = "android")]
        post_native(&mut self.native, &self.frame_px, sw, sh);
    }
}

/// Android: the frame drawn in `px` (the app's `frame_px`) to the window.
#[cfg(target_os = "android")]
fn post_native(native: &mut Option<android_frame::Frame>, px: &[u32], sw: usize, sh: usize) {
    if let Some(n) = native {
        if !n.post((sw, sh), px) {
            log::debug!("window took no frame");
        }
    }
}

fn engine_key(key: &Key) -> Option<EngineKey> {
    Some(match key {
        Key::Named(NamedKey::Escape) => EngineKey::Escape,
        // Android's Back button.
        #[cfg(target_os = "android")]
        Key::Named(NamedKey::BrowserBack) => EngineKey::Escape,
        Key::Named(NamedKey::Enter) => EngineKey::Enter,
        Key::Named(NamedKey::Space) => EngineKey::Space,
        Key::Named(NamedKey::Backspace) => EngineKey::Backspace,
        Key::Named(NamedKey::ArrowLeft) => EngineKey::Left,
        Key::Named(NamedKey::ArrowRight) => EngineKey::Right,
        Key::Named(NamedKey::ArrowUp) => EngineKey::Up,
        Key::Named(NamedKey::ArrowDown) => EngineKey::Down,
        Key::Named(NamedKey::F1) => EngineKey::F(1),
        Key::Named(NamedKey::F2) => EngineKey::F(2),
        Key::Named(NamedKey::F3) => EngineKey::F(3),
        Key::Named(NamedKey::F4) => EngineKey::F(4),
        Key::Named(NamedKey::F5) => EngineKey::F(5),
        Key::Named(NamedKey::F6) => EngineKey::F(6),
        Key::Named(NamedKey::F7) => EngineKey::F(7),
        Key::Named(NamedKey::F8) => EngineKey::F(8),
        Key::Named(NamedKey::F9) => EngineKey::F(9),
        Key::Named(NamedKey::F10) => EngineKey::F(10),
        Key::Named(NamedKey::F11) => EngineKey::F(11),
        Key::Named(NamedKey::F12) => EngineKey::F(12),
        Key::Character(s) => EngineKey::Char(s.chars().next()?),
        _ => return None,
    })
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        watchdog::enter(watchdog::Phase::Resumed);
        #[cfg(not(target_arch = "wasm32"))]
        let _guard = WatchdogLeave;
        #[cfg(target_os = "android")]
        log::info!(
            "resumed: window {}",
            if self.window.is_some() {
                "kept"
            } else {
                "made"
            }
        );
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(self.title.clone())
            .with_window_icon(self.window_icon())
            .with_inner_size(LogicalSize::new(W as f64 * 1.5, H as f64 * 1.5))
            .with_fullscreen(
                self.opens_fullscreen()
                    .then_some(Fullscreen::Borderless(None)),
            );
        // Windows takes the taskbar and Alt+Tab icon separately.
        #[cfg(target_os = "windows")]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_taskbar_icon(self.window_icon())
        };
        #[cfg(target_arch = "wasm32")]
        let attrs = {
            use winit::platform::web::WindowAttributesExtWebSys;
            attrs.with_append(true)
        };
        let window = Rc::new(el.create_window(attrs).unwrap());
        // The state asked for, not the one reported yet (Wayland reports
        // full screen once the compositor has configured the window): the
        // first events find no change to save.
        self.known_fullscreen = Some(self.opens_fullscreen());
        // The game draws its own cursors.
        if self.runner.is_some() {
            window.set_cursor_visible(false);
        }
        // The browser: WebGL when it has it (a canvas keeps the first kind
        // of context it gives, so it is asked first).
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;
            self.gl = window.canvas().and_then(gl_present::GlPresenter::new);
            log::info!(
                "presentation: {}",
                if self.gl.is_some() {
                    "WebGL 2"
                } else {
                    "2D canvas"
                }
            );
            // The HD view on the graphics card too; `atlantis-native/gpu-view`
            // in the page's storage: "off" keeps it on the processor,
            // "check" compares the two.
            let setting = web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .and_then(|s| s.get_item("atlantis-native/gpu-view").ok().flatten())
                .unwrap_or_default();
            if setting != "off" {
                if let Some(v) = self
                    .gl
                    .as_ref()
                    .and_then(|p| gl_present::GlView::new(p.context()))
                {
                    let v = Rc::new(std::cell::RefCell::new(v));
                    *self.sys.view_renderer.borrow_mut() =
                        Some(Box::new(gl_present::SharedView(v.clone())));
                    self.gl_view = Some(v);
                    self.gl_compose = self
                        .gl
                        .as_ref()
                        .and_then(|p| gl_present::GlCompose::new(p.context()));
                    self.sys.view_check.set(setting == "check");
                    log::info!(
                        "HD view: graphics card{}",
                        if setting == "check" { " (checked)" } else { "" }
                    );
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        let soft = self.gl.is_none();
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        let soft = true;
        #[cfg(target_os = "android")]
        let soft = {
            self.native = android_frame::Frame::new(&window);
            false
        };
        if soft {
            let context = softbuffer::Context::new(window.clone()).unwrap();
            self.surface = Some(softbuffer::Surface::new(&context, window.clone()).unwrap());
        }
        #[cfg(target_os = "macos")]
        if let Some(icon) = &self.icon {
            dock_icon::set(icon);
        }
        self.window = Some(window);
        // A desktop can open the sound device at once.
        #[cfg(not(target_arch = "wasm32"))]
        if self.runner.is_some() {
            self.start_audio();
        }
        #[cfg(target_os = "android")]
        self.android_resume();
    }

    /// Android: the activity's window is gone (another app, the screen
    /// off); [`ApplicationHandler::resumed`] makes a new one.
    #[cfg(target_os = "android")]
    fn suspended(&mut self, _el: &ActiveEventLoop) {
        self.android_suspend();
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        watchdog::enter(watchdog::Phase::AboutToWait);
        #[cfg(not(target_arch = "wasm32"))]
        let _guard = WatchdogLeave;
        // Android: the activity is being destroyed, and waits for the
        // event loop to end.
        #[cfg(target_os = "android")]
        if android::destroyed() {
            el.exit();
            return;
        }
        // Android: the folder picker's answer, the on-screen keyboard's
        // text, the Back button.
        #[cfg(target_os = "android")]
        {
            self.poll_picked(el);
            self.poll_typed(el);
        }
        // In the browser the redraw loop keeps itself going (see
        // RedrawRequested).
        #[cfg(target_arch = "wasm32")]
        el.set_control_flow(ControlFlow::Wait);
        #[cfg(not(target_arch = "wasm32"))]
        {
            // A disc copied to the computer: its progress on the game
            // library's screen, four times a second.
            if self.poll_copy() {
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
                el.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_millis(250),
                ));
                return;
            }
            if self.runner.is_none() || self.menu.is_open() {
                // (the menu redraws on its events)
                el.set_control_flow(ControlFlow::Wait);
                return;
            }
            if Instant::now() >= self.next_frame {
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            el.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
        }
    }

    fn device_event(&mut self, _el: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        #[cfg(not(target_arch = "wasm32"))]
        watchdog::enter(watchdog::Phase::DeviceEvent);
        #[cfg(not(target_arch = "wasm32"))]
        let _guard = WatchdogLeave;
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            // Raw motion: what the relative look reads, in pixels of the
            // 640x480 screen the original ran fullscreen in.
            if self.locked {
                self.raw_motion = true;
                // The browser: winit's motion back to the page's own
                // counts, the same in every browser.
                #[cfg(target_arch = "wasm32")]
                let (dx, dy) = {
                    let k = crate::a2_web::motion_scale();
                    (dx * k, dy * k)
                };
                self.relative(dx, dy);
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        #[cfg(not(target_arch = "wasm32"))]
        watchdog::enter(watchdog::Phase::WindowEvent);
        #[cfg(not(target_arch = "wasm32"))]
        let _guard = WatchdogLeave;
        #[cfg(not(target_arch = "wasm32"))]
        if self.support_event(el, &event) || self.launcher_event(el, &event) {
            return;
        }
        // Full screen changed outside the port's keys: the events a change
        // brings (macOS sets the state as its animation starts, and may
        // report the end of one after its last resize), and at most twice
        // a second at the redraws for the rest.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let due = matches!(event, WindowEvent::RedrawRequested)
                && self.fullscreen_checked.elapsed() >= Duration::from_millis(500);
            if due
                || matches!(
                    event,
                    WindowEvent::Resized(_)
                        | WindowEvent::Moved(_)
                        | WindowEvent::Focused(_)
                        | WindowEvent::ScaleFactorChanged { .. }
                        | WindowEvent::Occluded(_)
                )
            {
                self.check_fullscreen();
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                self.sys.push_input(Input::Quit);
                el.exit();
            }
            WindowEvent::RedrawRequested => {
                #[cfg(not(target_arch = "wasm32"))]
                watchdog::enter(watchdog::Phase::EngineStep);
                if !self.step() {
                    el.exit();
                    return;
                }
                #[cfg(not(target_arch = "wasm32"))]
                watchdog::enter(watchdog::Phase::Redraw);
                self.redraw();
                #[cfg(target_arch = "wasm32")]
                if self.runner.is_some() {
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                }
            }
            // The system drops a confined pointer on a focus change, and a
            // confinement keeps the window's old rectangle after a move or
            // a resize: take it again.
            WindowEvent::Focused(f) => {
                self.focused = f;
                // The browser sends no key release to a page without the
                // focus (Alt+Tab, a click on the page's buttons): the keys
                // held are let go, or the view would go on turning.
                #[cfg(target_arch = "wasm32")]
                if !f {
                    self.release_keys();
                }
                if f && self.locked {
                    self.grab();
                }
            }
            // The page hidden or shown (winit's `Occluded` comes with
            // `visibilitychange`; `document.hidden` says which).
            #[cfg(target_arch = "wasm32")]
            WindowEvent::Occluded(_) => self.set_page_hidden(crate::a2_web::page_hidden()),
            WindowEvent::Moved(_) => {
                if self.locked && self.focused {
                    self.grab();
                }
            }
            WindowEvent::Resized(_) => {
                if self.locked && self.focused {
                    self.grab();
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = (position.x, position.y);
                if self.menu.is_open() {
                    let (sx, sy) = self.viewport.to_screen(x, y);
                    self.menu.pointer(sx, sy);
                    self.last_cursor = Some((x, y));
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                    return;
                }
                if self.locked {
                    // Without raw device motion (a browser without pointer
                    // lock), the cursor's own motion turns the view.
                    if !self.raw_motion {
                        if let Some((lx, ly)) = self.last_cursor {
                            let s = self.viewport.scale.max(1e-6);
                            self.relative((x - lx) / s, (y - ly) / s);
                        }
                    }
                } else {
                    let (sx, sy) = self.viewport.to_screen(x, y);
                    self.sys.push_input(Input::MouseMove { x: sx, y: sy });
                }
                self.last_cursor = Some((x, y));
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if self.menu.is_open() {
                    if let (MouseButton::Left, ElementState::Pressed, Some((x, y))) =
                        (button, state, self.last_cursor)
                    {
                        let (sx, sy) = self.viewport.to_screen(x, y);
                        let action = self.menu.click(sx, sy, self.menu_values());
                        self.menu_action(action);
                    }
                    return;
                }
                self.start_audio();
                let button = match button {
                    MouseButton::Left => EngineButton::Left,
                    MouseButton::Right => EngineButton::Right,
                    _ => return,
                };
                let (x, y) = self.sys.mouse();
                self.sys.push_input(match state {
                    ElementState::Pressed => Input::MouseDown { button, x, y },
                    ElementState::Released => Input::MouseUp { button, x, y },
                });
                // A browser grants the pointer lock only on a user gesture.
                if self.locked {
                    if let Some(w) = &self.window {
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = w.set_cursor_grab(CursorGrabMode::Locked);
                        #[cfg(target_arch = "wasm32")]
                        crate::a2_web::request_lock(w);
                    }
                }
            }
            #[cfg(target_os = "android")]
            WindowEvent::Touch(t) => self.touch(t),
            WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, .. } => {
                // Android: Back without a game (the screen saying where to
                // copy it) leaves the app.
                #[cfg(target_os = "android")]
                if self.runner.is_none()
                    && !self.menu.is_open()
                    && event.logical_key == Key::Named(NamedKey::BrowserBack)
                {
                    el.exit();
                    return;
                }
                let key = engine_key(&event.logical_key);
                let pressed = event.state == ElementState::Pressed;
                // A key is a user gesture too: the browser's sound starts
                // on the first click or key, as Atlantis II's and III's.
                #[cfg(target_arch = "wasm32")]
                if pressed && !self.menu.is_open() {
                    self.start_audio();
                }
                // F11 or Alt+Enter: full screen (the port's keys; in the
                // browser the page takes every key, so F11 comes here).
                let enter = matches!(event.logical_key, Key::Named(NamedKey::Enter));
                // F too, but not while a game menu may be taking letters.
                let f = matches!(key, Some(EngineKey::Char('f' | 'F')))
                    && !self.alt
                    && !self.menu.is_open()
                    && !self.sys.in_menu();
                if key == Some(EngineKey::F(11)) || (enter && self.alt) || f {
                    if pressed && !event.repeat {
                        self.toggle_fullscreen();
                    }
                    return;
                }
                if self.menu.is_open() {
                    // The menu takes every key (with the repeats, to move).
                    if let (Some(k), true) = (key, pressed) {
                        let action = self.menu.key(k, self.menu_values());
                        self.menu_action(action);
                    }
                    return;
                }
                // A key's auto-repeat goes to the engine only where the
                // original gets WM_CHAR repeats (the player screen's name
                // entry, Sys::takes_key_repeat).
                if event.repeat && !key.is_some_and(|k| pressed && self.sys.takes_key_repeat(k)) {
                    return;
                }
                // O too, for keyboards without function keys, but not while
                // a game menu may be taking letters.
                let o = matches!(key, Some(EngineKey::Char('o' | 'O')))
                    && !self.alt
                    && !self.sys.in_menu();
                if key == Some(EngineKey::F(10)) || o {
                    // The port's options menu: not the engine's key.
                    if pressed {
                        self.open_menu();
                    }
                    return;
                }
                if let Some(k) = key {
                    #[cfg(target_arch = "wasm32")]
                    {
                        self.keys_held.retain(|h| *h != k);
                        if pressed {
                            self.keys_held.push(k);
                        }
                    }
                    self.sys.push_input(match event.state {
                        ElementState::Pressed => Input::KeyDown(k),
                        ElementState::Released => Input::KeyUp(k),
                    });
                }
            }
            _ => {}
        }
    }
}

/// The options of a run with its saves in `saves`: the subtitles and the
/// enhancements read from the store's `settings.ini` (written with the
/// defaults when there is none); `original` turns the enhancements and
/// the subtitles off and starts at the original's OMNI 3D mode and
/// volumes.
pub fn options_with_settings(
    saves: Rc<dyn SaveStore>,
    original: bool,
    start: Start,
) -> atlantis_engine::Options {
    let stored = Settings::load(saves.as_ref());
    let settings = stored.unwrap_or_default();
    if stored.is_none() {
        settings.save(saves.as_ref());
    }
    atlantis_engine::Options {
        enhancements: if original {
            Enhancements::original()
        } else {
            settings.enhancements
        },
        // `--original` starts with SUBTITLES off, as every start of the
        // original (0x004960a8 = 0), whatever settings.ini keeps; OMNI 3D
        // MODE 1 and the volumes 7f 6e 6e 6e too (0x004960ac, 0x00495e70..).
        subtitles: settings.subtitles && !original,
        original_start_values: original,
        saves,
        start,
        ..atlantis_engine::Options::default()
    }
}

/// The engine task for `game`, from the new-game start.
pub fn start_game(game: Game, options: atlantis_engine::Options) -> (Rc<Sys>, Runner) {
    log::info!(
        "{}: {} archive members",
        game.exe.build.name,
        game.big.len()
    );
    let sys = Sys::new(Mixer::new());
    let runner = Runner::new(
        sys.clone(),
        atlantis_engine::run(sys.clone(), game, options),
    );
    (sys, runner)
}

/// A front end's own sharp texts drawn into the overlay of
/// [`compose_on_card`] (`out`, its stride, the picture's area).
#[cfg(target_arch = "wasm32")]
pub(crate) type MoreText<'a> =
    &'a mut dyn FnMut(&mut [u32], usize, (usize, usize, usize, usize)) -> bool;

/// The parts of a front end [`compose_on_card`] uses (both games').
#[cfg(target_arch = "wasm32")]
pub(crate) struct CardCompose<'a> {
    pub gl: Option<&'a mut gl_present::GlPresenter>,
    pub gc: Option<&'a mut gl_present::GlCompose>,
    /// With the frame's layer on the graphics card, its view's picture
    /// (None when the card no longer holds it).
    pub card_view: Option<Option<&'a web_sys::WebGlTexture>>,
    pub compositor: &'a mut HdCompositor,
    pub text: &'a mut Vec<u32>,
    pub text_rows: &'a mut Option<(usize, usize)>,
    pub opts: atlantis_engine::hd::HdOptions,
    /// The composition compared with the processor's (logged).
    pub check: bool,
}

/// The HD frame `f` composed by the graphics card and shown (the
/// canvas `window` pixels, `k` times the frame's `size`, the picture
/// at `area`); false when it cannot (a video's widescreen sides, the
/// card's view missing), the processor composing it then. With the
/// view check on, the card's picture is compared with the processor's.
/// `more_text` draws a front end's own sharp texts into the overlay after
/// the frame's (Atlantis II's, which its engine draws), and says whether
/// it drew any.
#[cfg(target_arch = "wasm32")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compose_on_card(
    c: CardCompose<'_>,
    f: HdFrame<'_>,
    window: (u32, u32),
    k: f64,
    (sw, sh): (usize, usize),
    area: (usize, usize, usize, usize),
    more_text: MoreText<'_>,
) -> bool {
    let CardCompose {
        gl,
        gc,
        card_view,
        compositor,
        text: gl_text,
        text_rows,
        opts,
        check,
    } = c;
    let (Some(gl), Some(gc)) = (gl, gc) else {
        return false;
    };
    let (ox, _, dw, dh) = area;
    if matches!(card_view, Some(None)) {
        return false;
    }
    // The sharp text, a premultiplied overlay over the rows it uses.
    gl_text.resize(sw * sh, 0);
    if let Some((a, b)) = text_rows.take() {
        if let Some(rows) = gl_text.get_mut(a * sw..b * sw) {
            rows.fill(0);
        }
    }
    let items = compositor.draw_texts_overlay(&f, opts, gl_text, sw, area);
    let more = opts.sharp_subtitles && more_text(gl_text, sw, area);
    let rows = if items || more {
        let text = &*gl_text;
        let used = |y: &usize| text[y * sw..][..sw].iter().any(|&p| p != 0);
        let first = (0..sh).find(used);
        let last = (0..sh).rev().find(used);
        first
            .zip(last)
            .map(|(a, b)| (a.saturating_sub(1), (b + 2).min(sh)))
    } else {
        None
    };
    *text_rows = rows;
    let Some(plan) = compositor.gpu_plan(&f, opts, sw, ox, dw, dh) else {
        return false;
    };
    let layer = f.layer.map(|l| gl_present::ComposeLayer {
        layer: l,
        view: card_view.flatten(),
    });
    if gc.compose(plan, layer, (sw, sh), area).is_none() {
        return false;
    }
    if check {
        let mut card = vec![0u32; sw * sh];
        let mut cpu = vec![0u32; sw * sh];
        if gc.read_back(&mut card) {
            compositor.compose_with(f, opts, &mut cpu, sw, area, false);
            let diff = card.iter().zip(&cpu).filter(|(a, b)| a != b).count();
            let first = card.iter().zip(&cpu).position(|(a, b)| a != b);
            log::info!(
                "HD compose check {sw}x{sh}: {diff} pixels differ{}",
                first.map_or(String::new(), |i| format!(
                    " (first at {},{}: card {:06x}, processor {:06x})",
                    i % sw,
                    i / sw,
                    card[i],
                    cpu[i]
                ))
            );
        }
    }
    let Some(tex) = gc.picture() else {
        return false;
    };
    let r = |v: usize| (v as f64 * k).round() as i32;
    let (ww, wh) = window;
    let whole = (0, 0, ww as i32, wh as i32);
    match rows {
        Some((a, b)) => gl.present(
            window,
            &gl_text[a * sw..b * sw],
            (sw as u32, (b - a) as u32),
            (0, r(a), ww as i32, r(b) - r(a)),
            true,
            Some((tex, whole)),
        ),
        None => gl.present(window, &[], (0, 0), whole, true, Some((tex, whole))),
    }
    true
}

#[cfg(test)]
mod original_options_tests {
    use super::*;
    use atlantis_engine::MemStore;

    /// `--original` asks the engine for the original's start values of
    /// the options (OMNI 3D MODE 1, volumes 7f 6e 6e 6e) and SUBTITLES
    /// off; the default run keeps `settings.ini`'s.
    #[test]
    fn original_run_starts_at_the_original_options() {
        let store = Rc::new(MemStore::new());
        Settings {
            subtitles: true,
            omni3d_mode2: true,
            volumes: [10, 20, 30, 40],
            ..Settings::default()
        }
        .save(store.as_ref());
        let saves: Rc<dyn SaveStore> = store.clone();
        let o = options_with_settings(saves.clone(), true, Start::Boot);
        assert!(o.original_start_values && !o.subtitles);
        let o = options_with_settings(saves, false, Start::Boot);
        assert!(!o.original_start_values && o.subtitles);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod fullscreen_tests {
    use super::*;
    use atlantis_engine::options_menu::Entry;
    use atlantis_engine::MemStore;

    fn app_on(store: &Rc<MemStore>) -> App {
        let saves: Rc<dyn SaveStore> = store.clone();
        App::new(Sys::new(Mixer::new()), None).with_graphics(Graphics::Original, Some(saves))
    }

    fn stored(store: &MemStore) -> bool {
        Settings::load(store).unwrap().fullscreen
    }

    /// The window opens in full screen with `--fullscreen` or the game's
    /// "Start in full screen"; `--fullscreen` does not change the setting.
    #[test]
    fn the_window_opens_as_the_setting_says() {
        // No settings yet: a window.
        let store = Rc::new(MemStore::new());
        assert!(!app_on(&store).opens_fullscreen());
        assert!(app_on(&store).with_fullscreen(true).opens_fullscreen());
        assert!(Settings::load(store.as_ref()).is_none(), "nothing written");
        // The setting on.
        let s = Settings {
            fullscreen: true,
            ..Settings::default()
        };
        s.save(store.as_ref());
        let app = app_on(&store);
        assert!(app.opens_fullscreen());
        assert!(app.menu_values().fullscreen);
        assert!(app.with_fullscreen(false).opens_fullscreen());
        // Off: `--fullscreen` alone.
        let s = Settings::default();
        s.save(store.as_ref());
        assert!(!app_on(&store).opens_fullscreen());
        let app = app_on(&store).with_fullscreen(true);
        assert!(app.opens_fullscreen());
        assert!(!app.menu_values().fullscreen);
        assert!(!stored(&store));
        // Without a game (the game library's screen): the window's own.
        assert!(!App::new(Sys::new(Mixer::new()), None).opens_fullscreen());
    }

    /// The options menu's row, on the desktop, switches the setting and
    /// saves it with the others; the full screen keys' switch sets it too.
    #[test]
    fn the_menu_and_the_keys_save_the_setting() {
        let store = Rc::new(MemStore::new());
        let s = Settings {
            graphics: Graphics::Hd,
            ..Settings::default()
        };
        s.save(store.as_ref());
        let mut app = app_on(&store);
        app.open_menu();
        // Original graphics: Down from Graphics skips the HD rows.
        let a = app.menu.key(EngineKey::Down, app.menu_values());
        assert_eq!(a, MenuAction::None);
        assert_eq!(app.menu.selected(), Entry::Fullscreen);
        let a = app.menu.key(EngineKey::Enter, app.menu_values());
        assert_eq!(a, MenuAction::SetFullscreen(true));
        app.menu_action(a);
        assert!(app.menu_values().fullscreen && app.opens_fullscreen());
        let saved = Settings::load(store.as_ref()).unwrap();
        assert_eq!(
            saved,
            Settings {
                fullscreen: true,
                ..s
            },
            "the other settings kept"
        );
        let a = app.menu.key(EngineKey::Right, app.menu_values());
        assert_eq!(a, MenuAction::SetFullscreen(false));
        app.menu_action(a);
        assert!(!stored(&store) && !app.opens_fullscreen());
        // What F, F11 and Alt+Enter store as they switch.
        app.store_fullscreen(true);
        assert!(stored(&store) && app_on(&store).opens_fullscreen());
        app.store_fullscreen(false);
        assert!(!stored(&store) && !app_on(&store).opens_fullscreen());
    }

    /// Without the focus and with `background_run` off (`--original`),
    /// the engine is held (`Runner::hold`: the clock goes on, no step);
    /// with the focus, or the switch on, it steps.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_inactive_window_holds_the_game_with_original() {
        use std::sync::atomic::Ordering;
        let sys = Sys::new(Mixer::new());
        let steps = Rc::new(std::cell::Cell::new(0));
        let (s2, n2) = (sys.clone(), steps.clone());
        let runner = Runner::new(sys.clone(), async move {
            loop {
                n2.set(n2.get() + 1);
                s2.frame().await;
            }
        });
        let held = sys.mixer.loops_held_flag();
        let mut app = App::new(sys.clone(), Some(runner));
        let step = |app: &mut App| {
            app.next_frame = Instant::now();
            assert!(app.step_paced());
        };
        sys.set_enhancements(Enhancements::original());
        step(&mut app);
        assert_eq!(steps.get(), 1);
        app.focused = false;
        step(&mut app);
        assert_eq!(steps.get(), 1, "held");
        assert!(held.load(Ordering::Relaxed));
        sys.set_enhancements(Enhancements::default());
        step(&mut app);
        assert_eq!(steps.get(), 2, "background_run on: it goes on");
        assert!(!held.load(Ordering::Relaxed));
        sys.set_enhancements(Enhancements::original());
        app.focused = true;
        step(&mut app);
        assert_eq!(steps.get(), 3);
    }

    /// A full screen change made outside the port's keys (macOS's green
    /// button, a window manager) is saved while a game runs, once per real
    /// change; the first state seen, and any change without a game (the
    /// game library's screen), only noted.
    #[test]
    fn a_change_outside_the_keys_is_saved_in_a_game() {
        let store = Rc::new(MemStore::new());
        Settings::default().save(store.as_ref());
        let saves: Rc<dyn SaveStore> = store.clone();
        let sys = Sys::new(Mixer::new());
        let runner = Runner::new(sys.clone(), std::future::pending());
        let mut app =
            App::new(sys, Some(runner)).with_graphics(Graphics::Original, Some(saves.clone()));
        // The window opened as asked (`--fullscreen`, the setting off): the
        // first report, the same, writes nothing.
        app = app.with_fullscreen(true);
        app.known_fullscreen = Some(app.opens_fullscreen());
        app.fullscreen_seen(true);
        app.fullscreen_seen(true);
        assert!(!stored(&store), "--fullscreen is not saved");
        // The player leaves full screen, then enters it, outside the keys.
        app.fullscreen_seen(false);
        assert!(!stored(&store) && !app.menu_values().fullscreen);
        app.fullscreen_seen(true);
        assert!(stored(&store) && app.menu_values().fullscreen);
        // Reports of the same state change nothing (the file not written
        // again: removed, it stays removed).
        store.remove(atlantis_engine::persist::SETTINGS_FILE);
        app.fullscreen_seen(true);
        assert!(Settings::load(store.as_ref()).is_none());
        Settings {
            fullscreen: true,
            ..Settings::default()
        }
        .save(store.as_ref());
        app.fullscreen_seen(false);
        assert!(!stored(&store));
        // Before the window: the first state only noted.
        let mut fresh = App::new(
            Sys::new(Mixer::new()),
            Some(Runner::new(Sys::new(Mixer::new()), std::future::pending())),
        )
        .with_graphics(Graphics::Original, Some(saves.clone()));
        Settings::default().save(store.as_ref());
        fresh.fullscreen_seen(true);
        assert!(!stored(&store));
        // Without a game (the game library's screen): noted, not saved.
        let mut library =
            App::new(Sys::new(Mixer::new()), None).with_graphics(Graphics::Original, Some(saves));
        library.known_fullscreen = Some(false);
        library.fullscreen_seen(true);
        assert!(!stored(&store));
        assert_eq!(library.known_fullscreen, Some(true));
    }
}
