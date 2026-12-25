# Atlantis Native: technical notes

[Back to the README](../README.md)

## Layout

| Crate | Content |
|---|---|
| `atlantis-data` | BigFile archives, executable tables, game detection; the file layer (`FileSource`) the sequels read through |
| `atlantis-codecs` | HNM6 panoramas and videos (with Atlantis II's alpha masks), APC sound (with Atlantis III's sound rule for its cinematics); shared by the three games |
| `atlantis-engine` | the game, independent of any platform: input events in, 640x480 frames and audio out |
| `atlantis2-data` | Atlantis II: detection, the install folder and the four discs, `WAM V2.8` places, `defnames.con`, the place sprites (SPW) and the sprite banks (`SPRCRYO`), the `.db` 3D scenes and head maps, the dialog scripts, the object names of `Messages.txt` |
| `atlantis2-engine` | Atlantis II: the cube panoramas and their camera, the place animations, the cursor and the moves between views (Tibet), the dialogs (lines, voices, body videos, 3D heads, lip-sync, subtitles, music ducking), the CON script interpreter, the menus and the saves, the bag bar, the object in hand and the special objects' overlays, the Tibet mandala puzzle, Ireland's four puzzles (Brigid's cross, the skull, the ogham stones, the blackbird songs), China (the zoom of a move, the picture viewer, `NextWarpInvalide`, the demons' special events, the figurines on the floor, the chest, the five wheels, the pearl and the dragon, the turtle ring, the labyrinth's souls: all seven of its puzzles), Yucatán and Xibalba (the Maya counting grids, the Tezcatlipoca statue's hook, `AngleWarpXNow` / `AngleWarpYNow` as the original turns the view; Xibalba with all three of its puzzles: the star map, the 3D canoe puzzle, its own loop type 9 with the Atl3D database pipeline (`atl3d/ortho.rs`, `canoe.rs`), and the spider's web with its 3D creatures over the panorama (`atl3d/warp.rs`, `engine/web.rs`)) |
| `atlantis3-data` | Atlantis III: detection of the GOG.com `Game.exe`, the French, Portuguese and Czech CDs' `Atlantis3.exe` and the North American CD's `Beyond Atlantis 2.exe`, `Datas\` and the CDs' discs, the 2001 sprite blitters (`SPRCRYO`, `SPWCRYO`), the text formats, `Atlantis3.cfg`, the text saves, `.db` lights |
| `atlantis3-engine` | Atlantis III: the start-up's settings, the intro and the cinematics with their sound, the chapter scripts, the panorama (`warpBFPII`, 16 and 32 bits), the place animations and sprites, the cursor, the moves with their travel videos, the dialogs with their 3D heads, the inventory, the menus and the saves, every puzzle and map, the ending and the credits; see [Atlantis III](#atlantis-iii) |
| `atlantis4-data` | Atlantis Evolution: detection of GOG.com's `Atlantis Evolution.exe`, the language (`lang.ini`), warp packages, scenes, pictures (an exact JPEG decoder), fonts, texts, the Vorbis sounds and Theora videos decoded as the original decodes them |
| `atlantis4-script` | Atlantis Evolution: its Lua 5.1 scripts (vendored `rilua`) and the engine's bindings |
| `atlantis4-engine` | Atlantis Evolution: the warp view, the GUI layouts, dialogs, inventory, documents, the menus and the saves, the OpenAL mix, the processor's renderer; see [Atlantis Evolution](#atlantis-evolution) |
| `atlantis4-gl` | Atlantis Evolution's renderer on the graphics card (OpenGL 3.3, ES 3.0, WebGL 2) |
| `atlantis5-script` | The Secrets of Atlantis: its Lua 5.0 chunks run on the vendored `rilua` (a 5.0 loader and 5.0's operations), the `Atl_*` C functions as the program checks and converts them, the game manager's states, requests, timers and transitions, the XML saves; see [The Secrets of Atlantis](#the-secrets-of-atlantis) |
| `atlantis-app` | the window, input and audio (it picks the engine by the game the folder holds) (winit, softbuffer, cpal; in the browser WebGL 2 draws the HD view and composes the HD picture with the engine's integer formulas, bit for bit (Atlantis II's view in single precision), and presents it) |
| `atlantis-sdl` | the first game's SDL2 front end (the first game only) for handhelds and PortMaster (the program `atlantis-native-sdl`, built with `--features sdl`): the gamepad as the mouse, the on-screen keyboard, SDL audio; see [The SDL2 front end](#the-sdl2-front-end-handhelds-and-portmaster) |

The engine is one async task: where the original's loops present a frame
and poll their events, the engine awaits the next frame, and the front end
runs it one step per displayed frame. The same code runs on desktop and in
the browser.

Where the original runs its scripts from navigation (arrival and departure
scans, click scans, timers, characters and objects clicked, puzzle zones,
the inventory bar's timers, a guest's portrait clicked), the engine calls
the `ScriptHooks` trait
(`crates/atlantis-engine/src/hooks.rs`). The CON script interpreter
(`crates/atlantis-engine/src/con/`, `scripts.rs`) implements it; the dialog
lines of a section go to the `DialogPresenter` trait, which `Dialogs`
(`crates/atlantis-engine/src/dialog/`) implements: the INITDIAL table and
the camera choice, the view behind each line, the UBB talking-head videos
composited over the panorama, the voices, the subtitles
(`subtitles.rs`), the subject menu, the error box of a head that cannot be
opened and the game-over screen.

The sounds follow the original's few samples (`music.rs`, `place.rs`): the
voices play on its one voice sample, at the 22050 Hz it is set to at
start-up whatever a file's header says (ten silent lines say 44100 Hz and
so last twice as long); NewSound and a cinematic's own sound go through
its NewSound poller, at the effects volume, so a cinematic whose sound
does not open stops the NewSound that plays. The poller runs where the
original runs it: after every item a section executes (`after_item`,
`FUN_00428da8`), at every frame of a video, of a turn, of the warp
loop and the bar, of every dialog line player and of the subject menu
(`FUN_00432178`, which also keeps the ambient sounds going), so a
sound that ends during a line is seen as done before the next
`Cinema=`, which then starts its own; `NewSound=` itself only stores
the value. A music track starts at volume 0 and fades up; the sound
menu's OK (and a checkpoint load) also sets a playing NewSound to the
effects volume, and the level the music next climbs back to; a fresh
start has the original's volumes (master 127, music, effects and
voices 110) and SUBTITLES off.

Escape pressed in a loop of the original that does not end on it, the
turn before a move and the subject menu, is kept as the original keeps
it, its run flag cleared and the menu requested (`Engine::escape_request`):
the turn ends its approach there, the move's video then shows its first
frame only, and after the subject menu (whose guests are then no longer
drawn) the next voice-only line, narration or video stops at once; the
game-over narration's Escape is gated by the bar request and bow mode as
every other; the place sprites go on moving under the subject menu.
The guests' portraits are not drawn while the latch stands, by any
caller (`draw_guests` tests it, as `FUN_0042bc58` does), so not in the
rest of the turn nor on the move's video frame either. A `Cinema=`
clears it before its film (`0x0042a775`). Escape in a puzzle is
latched the same way by the puzzles' input poll
(`puzzle::assets::poll_flags`, with the right press's toggle of the bar
request and its gate), kept through the reload and /sel scan that
follow the puzzle and cleared only then (`run_puzzle_zone`): the
hexagon's right button, which turns a piece on that toggle, no longer
turns one, and the first voice-only line or game-over narration of the
scan stops at once. That is the original's behaviour, with
`fix_puzzle_escape` off; the fix (on by default) does not latch an
Escape inside a puzzle at all, the narrowest change that removes both
effects: no puzzle reads the latch, and the latch of a puzzle never
opens the menu (it is cleared before the next warp loop). A
move ends as the original's does: after the
place load one input poll whose presses are all cleared, so a click,
right click or Escape made during the video's last frame or the load
does nothing (`Engine::end_of_move_input`). A bar request left by a
timer section's line opens the bar in the next warp pass even when that
pass reads a click, which is then lost.
A click in the view ends the warp loop as the original's next loop head
does: no clock update, cursor step, timer scan or sprite step comes
between the click and its handling. The still frame of a voice-only line
(`[Seth,off]`) carries the warp cursor over what is under the pointer,
as the original's one present of it does (`Engine::still_frame_cursor`).

The 3D talking heads are in `crates/atlantis-engine/src/head/`: the dialog
video leaves the speaker's mouth empty, and the line player draws a
textured 3D lower face there every frame, posed by the head animation at
the video's frame and shaped by the line's lip-sync track at the voice's
time (`mod.rs`: animation, camera, tree walk, culling and projection;
`raster.rs`: the original's span rasteriser, flat, affine and perspective
texture fills). As in the original, the line player builds frame 0 of
each loop of the video (the first of the line) and does not show it, so
the rest pose some head animations hold there (Meljanz, Actyon, Servage,
the Queen, Gimbas) is never seen and the line opens on frame 1; an
earlier `fix_head_first_frame` drew that frame with frame 1's pose, and
a `settings.ini` line for it is now ignored. The files (`.3DC` meshes, `.3DA` animations and mouth
shapes, `.S3D` tables and cameras, `.SYC` lip-sync tracks, `.3DM` texture
maps) are parsed in `crates/atlantis-data/src/head.rs`. The arithmetic is
the original's, operation for operation (32-bit fixed point, x87 doubles
with float stores, the transcendental functions of the `libm` crate), so
the heads are drawn pixel for pixel as the original draws them, on every
platform. Three paths of the original that no shipped head and camera
reach are not ported (they log a warning): the clipping of faces at the
near plane, of edges above the top of the screen, and the slerp of
opposite quaternions.

The 2D interface is in `crates/atlantis-engine/src/ui/`: the menu files'
walk and the menu fonts (`layout.rs`), the menus, the player screen, the
load picker, the credits and the end (`menus.rs`, `credits.rs`), the
inventory bar, the object picked up, bow mode and the guests' portraits
(`bar.rs`, `mod.rs`). The players and checkpoints are in
`crates/atlantis-engine/src/checkpoint.rs`, their file formats in
`crates/atlantis-data/src/saves.rs`, the save folder and the settings file
in `crates/atlantis-engine/src/persist.rs`. A checkpoint's WAM path is
the original's 260-byte buffer whole (`Engine::set_wam_path`): rebuilt
by string copies, it keeps the case the script or the WAM record wrote
and, after its end, what a longer path left there, as the original's
files do. Every exit of the in-game menu, a load included, restarts
the clocks from the values they stood at, so Time1 does not count the
time spent in the menu.

A move shows the panorama its click named in the WAM it leaves: for a
move into another WAM that is the source WAM's picture of the
destination, which differs from the new WAM's only from BIBLION to
PALAIS3's place 192 (ATL16192, not ATN16192). A departure section that
ran a `Vue=` takes the move's tail: the place it entered is loaded
again (the warp field of view back to 75.137 after the turn, the
pointer centred) and its sprites restart.

The puzzles are in `crates/atlantis-engine/src/puzzle/`. `mod.rs` holds the
dispatcher (StartPuzzle n run by zone 1000 + n: its checks, the result
set in FinPuzzle), the cursor animation and the random generators the
puzzles share, and what the original keeps from one puzzle to the next;
`assets.rs` the PUZZLES\ files, the work screen, the input read at the
frame boundaries and the puzzle samples. On the pass that reads a click
the original's input poll returns before its message pump, which alone
moves the pointer, so the eclipse, the rotating pieces, the hens, the
snakes, the rat and the ogre handle a click (and draw that pass's
cursor) at the previous pass's pointer. Each puzzle is one file: its
state and loop, translated line for line, behind a trait of its own for
the input, drawing and sounds, which the engine implements and the tests
replay the original's runs through, pass by pass (`throne.rs`,
`taquin.rs`, `meta.rs`, `hexa.rs`, `crab.rs`, `muria.rs`).

### Enhancements

Where the port may differ from the original by choice, `Options` holds an
`Enhancements` setting (`crates/atlantis-engine/src/enhancements.rs`)
with three groups, those of the ScummVM port:

| Group | Default | What it changes |
|---|---|---|
| `fixes` (`BugFixes`) | all on | the fixes of minor bugs of the original, each its own switch (`BugFix`, below) |
| `restored_content` | off | CHAPI063's timer lines of Anna can play (each condition starts from a clear key buffer); with the 2001 and May 1997 English and French builds, a second death in a section plays the next narrator line, as the 1999 and August 1997 French builds do |
| `ui_ux` | off | the error box of the seven lines whose talking head the original cannot open is not shown (the line is skipped either way) |
| `arrow_keys` | on | the arrow keys turn the view as F5 to F8 do in the warp loop (the original's input poll reads F5 to F8 only), and the LOAD list takes Enter as OK and Up / Down as a row click (the original's list reads no key); off with `--original` |
| `background_run` | on | the game goes on while its window is not the active one; off with `--original`, as the original: its input poll pumps the window's messages while the window is not the active, foreground, unminimised one (the WM_ACTIVATEAPP flag 0x00496128), so no frame, film, line or music refill runs until it is again; its 200 Hz timer still runs (the music ring's releases, so the ring's blocks repeat, the fades), the sounds playing go on and the clocks count the time away (`Runner::hold`). Read by the desktop front ends, `atlantis-app` and `atlantis-sdl`; the browser build holds a hidden page whatever this says (see the web build) |

The bug fixes, each with its `settings.ini` key; the last nine fix a
bug of some games only (`BugFix::applies`: the build's tables, and for
two of them the game's data, `FixData`), and the options menu lists only
those of the game played (`BugFix::of_game`; the web build fetches the
few members `FixData::members` names first). The data decides for the
patch 1.01 too, whose data is the CD's it was installed over whatever
its executable's language:

| Fix (`settings.ini` key) | Builds | Where in the code | What it changes |
|---|---|---|---|
| `fix_music_loop` | all | `Engine::music_play_track` | the music loops seamlessly (the original's streaming ring has audible seams; read at each track start) |
| `fix_cinema_sound` | all | `Engine::play_transition_video` | a cinematic plays its own sound when the sound of the cinematic before it still plays, which stops (the original's NewSound poller sees the value 1 still playing and starts nothing, so the second film is silent: CINEM053's sound outlasts its film by a second and CINEM058 follows it in five sections) |
| `fix_head_overlay` | all | `dialog/mod.rs`, the SPF overlay | the SPF overlay of some talking heads (the guards' coif, the pilot's scarf) is drawn over the head (the original draws it where the next copy erases it) |
| `fix_bar_slide_out` | all | `ui::bar::slide_out_record_drawn` | the inventory bar's slide-out draws no icon once the slots are at y 506 (the original reads the y of a record from 9 on past its 9-entry slot table, so a scrolled bar leaves 1 to 4 rows of those icons at the bottom of the screen) |
| `fix_pickup_icon` | all | `ui::bar::slot_x` | after a pick-up the new object's icon is drawn in its slot (the original draws it 7 pixels left, in the hold loop and the slide-out, until the next slide-in) |
| `fix_menu_records` | all | `Engine::menu_table` | each menu keeps its own click records, from zero at every visit (the original keeps one record table for the whole session, with 16 records per menu in the May 1997 English and French builds and 20 in the others: in those two builds the sound menu's last two records spill over the ARE YOU SURE ? menu's and move its left ornament off screen for the session, and in every build the LOAD scrollbar's knob, hidden by a visit with 11 checkpoints or fewer, stays hidden on the later visits) |
| `fix_fifth_player` | all | `ui::player_screen::player_screen_exit` | with five players, OK on the fifth starts it with its name (the original runs the commit of a typed name, empty, over the fifth name: that player stays listed with no name and cannot be chosen) |
| `fix_snakes_first_win` | all | `SnakesGame::frame` | the four snakes puzzle is won only with every snake released (on a first run the original's snakes not yet released hold zeroed memory, so the first piece carried to the screen's top left corner wins) |
| `fix_puzzle_escape` | all | `puzzle::assets::poll_flags`, `Engine::puzzle_escape_latches` | an Escape inside a puzzle is not latched (the original clears its run flag and sets the menu request, which no puzzle reads and the place loop clears only after the puzzle's /sel scan: the hexagon then turns no piece on a right click, and the first voice-only line or game-over narration after the puzzle stops at once: Muria's hint, the rat's meow, the crab's /941 narration) |
| `fix_gameover_puzzle` | all | `Engine::no_click_exit`, `Scripts::play_section`, `Engine::game_over_cleared_at_once` | a game over that leaves the warp loop without a click (a timer section's, one after the inventory bar) ends the place loop's pass at once, GAMEOVER cleared as its screen ends (the original's warp loop returns the zone under the pointer whatever ended it, and its place loop runs the puzzle armed there, the view reload and a /sel scan, or the zone-999 scan, before it tests GAMEOVER, which stays set until the reload: the scan's section meets the executor's game-over test after its first line and shows the picture again; reachable in CHAPI044, whose guards' timer can fire with the throne lock armed under the pointer at view 281; the in-game menu's LOAD and QUIT take the same exit, without the puzzle: a zone 999 under the pointer runs its scan, its lines cut at their first poll) |
| `fix_any_disc` | all | `Engine::load_wam`, `Engine::read_from_drive`, `BigArchive::on_disc` | a WAM is read from whichever disc's archive holds it (the original has one archive open, the disc in the drive's, then looks in the file system: its WAM loader shows an error box "Fichier introuvable : wam\\..." for a file that disc lacks and keeps the WAM in memory; reachable in CHAPI079, disc 4, whose back gate in PALAIS3 runs `ChangeWam=atlan4.wam`, a WAM of disc 1: the original shows the box and stays in PALAIS3, with the fix the player enters the day city). The WAM loads only: the panoramas and films of a move that crosses to another disc's files are read from any disc either way (no shipped script reaches one) |
| `fix_load_order` | all | `Engine::player_checkpoints`, `ui::menus::original_load_order` | the LOAD list shows the player's checkpoints in ascending chapters, each once (the original copies the names `p<letter>*.gam` in the folder's FindFirstFile order, the first 0x80, then runs a swap pass whose two tests, strcmp and then the lengths, disagree on names of different lengths; with the fix off the port feeds the pass the NTFS listing order on every host, `ui::menus::ntfs_listing_order`, names sorted by their upper case, since a FAT volume's slot order depends on its history: `pa1` .. `pa6`, `pa9`, `pa11` are listed 1, 6, 5, 4, 3, 2, 9, 11); either way the same files are listed, a chapter-0 file left out |
| `fix_hexagon_pieces` | the 1997, Chinese, DVD and Perfect Edition builds (`hexa_forces_402` false) | `puzzle::hexa`, `force_held_402` | the hexagon puzzle always shows its pieces, as the later builds do (those builds place them only when the player enters holding object 402 or with FLAGTEMP6 = 2) |
| `fix_loadmusik` | May 1997 French (`music_load_all_or_nothing`) | `Engine::music_list_command` | LOADMUSIK copies its tracks one by one, as the other builds do, but still nothing below a current music volume of 5 (see [Game builds](#game-builds)) |
| `fix_sharp_s` | (not the Czech, Brazilian and Polish CDs, whose 0xe1 is `á` with a glyph) a text the sprite fonts draw holds 0xe1 (`FixData::sharp_s`: the credits, the menus (`*MENU.TXT`, `ERRORn.TXT`, `WAIT.TXT`; not the developers' leftovers of the Japanese DVD's `SPRLIST`) but where the build draws bytes above 0xa8 as spaces, EPI.TXT but where the LOAD list is sprites, whose Chinese double-byte names hold 0xe1): of the known data, the German CD's and the German DVD's EPI.TXT | `ui::layout::spell_sharp_s`, `MenuRules::sharp_s_as_ss` | the `ß` of the LOAD list's names (byte 0xe1, which no sprite font has a glyph for: the original draws nothing and moves on 7 pixels) is drawn as two `s` ("verläßt" reads "verlässt"), in the rows and in the centred title, and so in every text drawn with the menu, player-name and credits fonts |
| `fix_disc_revision` | some disc's copy of FONTMIN.SPR, FONTMIN2.SPR, CREDBLAN.SPR, CREDBLEU.SPR, or CREDITS.TXT with the builds that read it at each run, differs from disc 1's (`FixData::disc_revisions`): of the known data, the Dutch CD's and the May 1997 German CD's | `Engine::read_from_current_disc`, `load_fontmin_from_current_disc`, `load_credits_fonts` | the credits text, the credits fonts and the player-name fonts are disc 1's whatever the disc (the original reads them from the disc in the drive: the Dutch disc 2 holds an older revision, the German May discs 2 to 4 another credits font, see [Game builds](#game-builds)) |
| `fix_menu_line_width` | Italian CD and DVD (`menu_positioned_byte_width` 16) | `MenuRules::positioned_byte_width` | a menu line at a fixed place answers over 22 pixels per byte, as in every other build, so the whole drawn word highlights and takes the click (the original's 16 pixels per byte stop short of it: the right end of `OK` and `Annulla`, see [Game builds](#game-builds)) |
| `fix_chinese_rows` | Simplified Chinese (`CjkBreaker::Gb2312`) | `CjkSplit::row_fix` | the subtitle rows start and end between characters: the row after an ideographic space starts after the whole space, not on its second byte, and a punctuation mark is only taken where a character starts, not across two characters (see [Subtitles](#subtitles)) |
| `fix_subtitles_toggle` | Chinese (`menu_toggle_sprites`) | `MenuRules::toggle_in_step` | the options' SUBTITLES toggle record is read in step while SUBTITLES is off (the original reads it one byte out of step, so its click area takes the wrong width and height, see [Game builds](#game-builds)) |
| `fix_dos_letters` | the DVD's Dutch and Swedish builds (`dos_subtitle_texts`) | `Engine::subtitle_code_page` | the subtitles are read in the DOS code page their texts are written in (the CDs' files), so `ä å ö é` show; the original's program draws them through Windows in the Windows code page, `„ † ” ‚` in their place (see [Game builds](#game-builds)) |
| `fix_startup_logos` | the DVD's Japanese build (`startup_logos`) | `Engine::play_startup` | the two logo films its start-up plays first and the DVD does not hold are skipped without a word (the original shows an error box "Fichier introuvable" for each, see [Game builds](#game-builds)); a film that is there plays either way |

These are every use of the single `minor_bug_fixes` switch the port had
before (still read from `settings.ini`: it sets every fix whose own key
is absent). Each gates its own behaviour only: off, that behaviour is
the original's, the other fixes on or off, and every fix off is the
original game (the tests run each fix alone where the data shows it:
`ui/bar.rs`, `ui/menus.rs`, `music.rs`, `tests/dutch_cd.rs`,
`tests/spanish_italian_cd.rs`, `tests/fix_menu.rs`, which also checks
which fixes each edition lists). Each place a fix changes reads it
through one `Engine` method (`music_through_ring`, `head_overlay_drawn`,
`cinema_sound_fix`, `bar_state`, `menus_own_records`,
`keep_fifth_name`, `snakes_first_run_fix`, `puzzle_escape_latches`,
`game_over_cleared_at_once`, `hexa_forces_402`,
`loadmusik_track_by_track`, `sharp_s_as_ss`, `current_disc_copy`,
`menu_rules`, `chinese_row_fix`): `tests/fix_menu.rs` sets each fix
alone, then every fix but one, and checks that every reading follows its
own fix only, and `ui/layout.rs` does the same for `MenuRules::of_build`
with every build.

Atlantis II has its own `Enhancements` (`crates/atlantis2-engine/src/enhancements.rs`):
`ui_ux`, on by default, holds the conveniences the original lacks (the
arrow keys turn the view; the click that gives the window the focus only
takes the pointer back), and `fixes` (`BugFixes`), the bug fixes, each
its own switch (`BugFix`), all on by default:

| Fix (`settings.ini` key) | Where in the code | What it changes |
|---|---|---|
| `fix_music_end` | `music::Stream::refill`, `MusicFixes::end` | every music track is heard to its end, the next one of the `startmusik` list starting right after its last sample (the original writes it behind the play cursor and drops the last ~5.8 s of a track followed by another) |
| `fix_music_restart` | `music::Stream::refill`, `MusicFixes::restart` | a track that ends with an empty list, or with loops left, plays again from its start (the original's rewind check fails and its ring loops the last 5.9 s until another music command) |
| `fix_music_mark` | `music::Stream::seek_mark` (`goto_mark` and the refill), `MusicFixes::mark` | a random mark drawn at the `rand()` = 0x7fff edge (one draw in 32768 of a `startmusik` entry without a mark) plays the track's last mark (the original's draw is one past the marks, a fatal error: it saves and quits) |
| `fix_ireland_clicks` | `Engine::plain_value_fixed` | in Ireland's two puzzle views (Brigid's cross, view 2; the ogham stones, view 6) a click on a puzzle zone runs its puzzle and nothing else: the original also reads the zone's plain value as the index of a named zone, so that in chapter 12 the fourth stone sends the player back to Tibet as the weeping head does, and in chapter 14 the ninth, with the horse in hand, plays the water's film |
| `fix_film_subtitles` | `Engine::film_subtitles_unseen` | at 800 x 600 the subtitles of a dialog over a film (`cinema=N,M`) are seen: 1.00 and 1.01 draw them after the film frame's enlargement (`FUN_00402c30` @ 0x0040bc65, then `FUN_00480840` @ 0x0040c08e) on the 640 x 480 surface the next frame covers, and the North American CD's build draws them before it (`Build::film_subtitles_blitted`), so there the switch changes nothing |
| `fix_film_language` | `film_tracks::own_track` (`Engine::load_sound`) | films 19, 55 and 66 play `datas_a2\apc\dial\cine0NN.apc` when it fits (same rate and channels, whole, within a film frame of the `apc\` track); the original reads only `datas_a2\apc\` (`cine%03d.apc`, @ 0x0047a5c0 → 0x00402760), so its GOG.com French, German and Spanish play the English tracks and the Italian collection tracks that sound Russian. It chooses by the files, no edition or language: the CDs have no such file in `dial\` and GOG.com's English the same bytes, so nothing changes there; in the five languages' tracks the music is at the same place, sample for sample, as in the English one (`tests/film_language.rs`; below) |
| `fix_wooden_girl` | `Script` (`hideperso`, `Host::hideperso_hides_object`) | `hideperso=NAME` also hides the object named NAME (`hideobjet=NAME`). The original's `hideperso` looks for a character only (FUN_0048c6b0 matches a record's id and kind, FUN_0048c730 the show table's row): in `livre.wam` the wooden girl is the object `FILLE_BOIS` (shown at load on views 51-57 and 59-61), which `defnames.con` names as a character too, and chapter 16 hides it with `hideperso` once the goddess has answered about the statue or the poet, then shows the freed girl `FILLE_LIVRE`: in the original both are drawn in the book. `FILLE_BOIS` is the only name of both sections a script hides or shows, so nothing else changes (`tests/book_girl.rs`: both girls drawn into the cube with the fix off, the freed one alone with it on). Reported by Klaas Van den Broeck (@Klaasvdb), github.com/Klaasvdb/atlantis2-notes (original-bugs.md #14) |

The music and Ireland ones are every use of the switch the port had before (one
`minor_bug_fixes` for all, still read from `settings.ini`: it sets every
fix whose own key is absent); each gates its own behaviour only, and
with each off that behaviour is the original's, the others on or off
(`tests/music_player.rs`, `tests/sound_glue.rs` and
`tests/plain_values.rs` and `tests/display.rs` run each alone; see the Music and Ireland items
of [Atlantis II](#atlantis-ii-in-progress); `tests/book_girl.rs` for
`fix_wooden_girl`). `--original` turns them all
off there too.

Two more bugs of the original that Klaas Van den Broeck (@Klaasvdb)
reported (github.com/Klaasvdb/atlantis2-notes, original-bugs.md #12 and
#34) are real in its code but never reached with the game's data, so they
have no switch (it would change nothing); the port keeps the original's
rules:

- A dialog whose hero speaks last leaves the view turned by π: the end
  (FUN_004808a0) turns back only for a hero's line still current (an
  Escape, or another `dial`), and the angles the start saves (@ 0x006cf2c0)
  are never read again. Every dialog of every world played with the
  original's turn rule: six end turned, Ireland's 68 and China's 348-352,
  one hero line each; no chapter starts 68, and 348-352 answer a click on
  a labyrinth soul, which cannot happen; an Escape at any line leaves no
  dialog turned (`tests/dialog_turn.rs`).
- `stopmusik` (FUN_00477090, its only caller the script key) fades the
  music out but leaves `current_music` (@ 0x00673f30, written only by the
  play function FUN_0047a200) set, so a later `startmusik` of that track
  would play nothing. Each of the chapters' twelve `stopmusik` (chapters 16,
  28, 46, 75 eight times, 83) is followed by a chapter whose start plays
  another track (Tibet's 30 after Ireland's, Yucatán's or China's; 1 or 3,
  23, 11/12/15, 38 or 39 after Tibet's 30), or by the credits and the
  game's exit; the same in every edition. It also holds the [HD mode](#hd-mode) (`hd`, off by default, and
`hd_options`, the first game's `HdOptions`), which `--hd` and
`--widescreen` turn on; see the HD mode item of
[Atlantis II](#atlantis-ii-in-progress).

`--original` turns every fix and the two other groups off, for the run
only. In the first game it also starts the run with the original's
values of the menu options `settings.ini` keeps: SUBTITLES off
(0x004960a8), OMNI 3D MODE 1 (0x004960ac = 0) and the volumes `7f 6e 6e
6e` (0x00495e70..), data bytes that only the menus and the checkpoint
reader write, so every run of the original starts with them
(`Options::original_start_values`, not written back; a checkpoint load
sets its own). Otherwise they are read from
`settings.ini` (see [Players, checkpoints and settings](GUIDE.md#players-checkpoints-and-settings)),
which the first start writes with the defaults; the options menu (F10)
turns them on and off: Fix original bugs (On, Off, or Custom (n/N) over
the game's fixes; Enter turns them all on, then all off, the switches
the game does not list kept: `settings.ini` is per build, and the French
and German GOG.com editions share one), Choose the
bug fixes... (a second box drawn by the same `MenuBox` with its own
`BoxLayout`, the game named in its title: All on, All off (as the
original), one On/Off row per fix of the game's build, Back, and below
them what the original does without the selected fix; its rows are 20
pixels high instead of 24 when the build has too many fixes for 24 on
the 640 x 480 screen; Escape or a click outside goes back to the
options, F10 or O closes the menu), Restored content, Modern UI/UX. A
change in the menu writes only the switches it changed
(`Enhancements::with_changes`), so that a run's `--original` does not
overwrite the stored choices. The web build has the same menu, but for
two desktop rows: Game library... and Start in full screen (after the HD
rows; `fullscreen = on|off` in `settings.ini`, read when the window
opens and when a game starts in a window already open, and set by F,
F11 and Alt+Enter as they switch, and by a change made otherwise while a
game runs (`App::fullscreen_seen`: the state winit reports, read at the
window's resize, move, focus, scale and occlusion events and at most
twice a second at the redraws, compared with the last known one, which
starts as the state asked for when the window opens, so that Wayland's
late first report saves nothing; macOS reports its green button's full
screen as the animation starts; on X11 and Windows winit reports only
the state it asked for); `--fullscreen` forces full screen for
the run without writing it; the browser goes full screen only on a user
gesture). With both, the menu's rows are 20 pixels high instead of 24
(`OptionsMenu::layout`), to keep a margin on the 640 x 480 screen. The
bug fixes' box does the same with its rows (`OptionsMenu::fix_layout`):
24 pixels high, else 20, else 18 (`DENSE_ROW_H`), else 17
(`TIGHT_ROW_H`), with 8-pixel gaps between its groups, else 17 with
4-pixel gaps (`NARROW_GAP_H`: only the Simplified Chinese CD's box with
one of the data's fixes, sixteen fixes), the first of those
(`FIX_STEPS`) that leaves 8 pixels around the box. The
engine's own save of `settings.ini` (the game's options page) keeps the
front end's keys as stored: the graphics mode, the HD options, the
enhancements and full screen.

### HD mode

The original draws everything at 640x480, and the port shows it scaled to
the window (nearest, in its 4:3 proportions). In the HD mode (options menu,
F10, or `--hd`) the picture is made at the window's resolution:

- the panoramic view (in navigation, the turns before a move, the
  inventory bar's backdrop, the dialog lines and the subject menu over the
  panorama): the same projection as the original's, sampled from the
  panorama (its sprites composited);
- the 3D talking heads, rasterised at that resolution with the
  projection scaled;
- the subtitles (and the options menu's text), drawn from the font's
  outlines at that resolution, smoothed; the 1997 build's pixel font as
  sharp blocks, each of its pixels the size of a 640x480 pixel;
- the rest, the original's 640x480 art (the cursor, the inventory bar,
  the guests' portraits, the menus, the puzzles, the dialog videos'
  bodies, the videos), upscaled.

Atlantis II has the same HD mode for its cube panoramas, its dialog
heads and its texts (`--hd`, `--widescreen`; see the HD mode item of
[Atlantis II](#atlantis-ii-in-progress)).

The engine still draws its 640x480 frame unchanged (the scripts, the hit
tests and the tests see the same pixels, whatever the options); for a
frame that shows the panorama it also draws the HD picture and the
640x480 picture that this one stands for, and the front end shows the HD
pixel wherever the frame still shows that picture, the frame's own pixel
(upscaled) where something was drawn over it. The engine also records
the subtitle lines it draws (their places, colours and shadows, and the
picture before and after them): the front end puts back what was under
the 640x480 glyphs (the HD view, or the upscaled image) wherever the
frame still shows them, so that no blocky glyph shows around the sharp
ones, then draws the lines at the window's scale, glyph for glyph where
the original draws them. A cursor drawn over a subtitle stays.

The options (options menu, F10; `settings.ini`):

- Panorama filter, Bicubic (default) or Bilinear. Bicubic upsamples the
  panorama to twice its size with Catmull-Rom (each channel kept between
  its two central texels, so that edges do not ring), which the view then
  samples bilinearly: as sharp as a bicubic view (the view magnifies the
  panorama 1.5 to 6 times) at the cost of a bilinear one.
- Panorama sharpening, On (default) or Off: a mild unsharp mask of the
  panorama (5/8 of the difference from its 3x3 blur), each pixel kept
  within its neighbours' range, so without halos.
- Interface, Smooth (default) or Pixels. Smooth upscales the 640x480 art
  with xBR (after Hyllian's 2xBR, written for the port; twice for 4x, 2x
  up to a 1600-pixel-wide picture), then resamples it bilinearly to the
  window's size; the videos' frames (moves, cinematics), which are
  photographs, are upscaled bilinearly instead (the engine marks them),
  as the dialog videos' bodies are. Pixels shows them as the original
  mode does (nearest).
- Sharp subtitles, On (default) or Off. With the 1997 build, whose
  subtitles are an 8x8 pixel font, On draws its pixels as sharp blocks
  (no outlines to draw from); Off upscales them with the rest of the
  interface art (xBR when Interface is Smooth).
- Widescreen, Off (default) or On. In a window wider than 4:3, the bars
  beside the picture show the panorama: the view is rendered with more
  tile columns on each side (`Warp::set_side_tiles`), whose grid points
  carry the original's formulas (`FUN_00451915`'s) past the screen's
  edges; the 40 columns of the original's view are its pixels, unchanged
  (a test checks it), so the 4:3 picture, its interface and its hit areas
  stay as they are. The sides show where the frame has an HD layer (the
  panoramic view, the dialog lines over it); the videos, menus and
  puzzles keep black bars. At most 16 tile columns per side (a 2.4:1
  window). A dialog's character cut by one edge of the 4:3 picture (the
  original's often are) is moved to the wide picture's edge, with its 3D
  head and its SPF overlay, so that the cut does not show in the middle
  of the screen: its pixels are those the body video's runs draw
  (`ubb_ia_coverage`; some equal the view's), the head's and the
  overlay's, but not those the head's drawing puts back to the view.
- Video sides (with Widescreen): what fills the bars beside a video's
  frame, which has no picture past its edges. Black (default); Blurred:
  the frame's outer quarter, mirrored at its edge, averaged in 20x20
  blocks, box-blurred and darkened away from the picture; Zoomed: the
  frame enlarged to the window's width (bilinear), its top and bottom
  cut, the subtitles drawn where the 4:3 picture has them; Panorama: for
  a move's video, the side columns of the HD view the turn ended on,
  crossfading over the video to those of the destination's panorama at
  the destination angles (decoded and rendered before the video, without
  its sprites; not known for a move into another area, which keeps the
  view left), with the blurred edges weighing 4t(1 - t) in the middle;
  the cinematics get the blurred edges.
  A move's video in Zoom mode starts as the 4:3 picture beside the
  place's panorama and zooms in over the first 15% of the video (eased),
  then back out over the last 15% beside the destination's panorama: the
  whole picture is enlarged, the frame from the video, the sides from the
  panorama, so that they keep continuing each other. While the sides show,
  each join of the frame and a side is blurred over 20 pixels (at an
  800-pixel-high picture, in proportion otherwise), the more the nearer
  the join. The sides are
  rendered at the video's own angles (the transition's start angles, and
  the destination's): measured on ATLAN1's moves, a video's first and last
  frames are the panorama at those angles (scale 0.997 to 1.009, no
  offset), while the turn before the video stops a few pixels short of
  them. The video's last frame keeps its sides until the destination's
  view is shown (it stays on screen while the destination loads).
  In every mode the video's sides reach no further than the panorama's
  (16 tile columns, `hd::MAX_SIDE_TILES`): in a window wider than 2.4:1
  the zoomed frame is the 2.4:1 width and the rest stays black, so a
  video keeps the frame of the views around it.

The HD size is a multiple of the original's 40x30 grid of 16x16 tiles:
tiles of the window's picture width / 40 pixels, rounded up, at most 64 (4
times 640x480; 32, twice, in the web build). The view is rendered again
only when it changes (the angles, the field of view, the sprites, the
options); the prepared panorama (sharpened, doubled) is computed again
only in the 64x64 tiles a sprite's animation changed; the xBR art only in
the 16x16 blocks that changed and are shown. On desktop the work is split
over the processor's cores; the web build runs it on one. On an 8-thread
laptop processor (`cargo test --release --test hd -- --ignored
--nocapture hd_timings`):

| | 1280x960 | 1920x1440 | 2560x1920 |
|---|---|---|---|
| HD view, bilinear | 1.5 ms | 3.2 ms | 5.4 ms |
| HD view, bicubic (doubled panorama) | 1.7 ms | 3.6 ms | 5.4 ms |
| composition, view and a changing bar | 1.7 ms | 3.5 ms | 5.0 ms |
| composition, full-screen art, still | 1.3 ms | 6.5 ms | 4.5 ms |
| composition, full-screen art, first frame (xBR) | 7 ms | 36 ms | 29 ms |

Preparing a new panorama (sharpened and doubled) takes about 14 ms, once
per place; a sprite's animation frame about 2 ms.
`crates/atlantis-engine/src/hd.rs` holds the HD layer, the options and
the composition; `upscale.rs` the filters (bicubic weights, sharpening,
the panorama's preparation, xBR); the generalised renderer is
`Warp::render_tiles` in `warp.rs` (at 16-pixel tiles it gives the
original's pixels, which the tests check).

### Subtitles

The 2001, GOG.com, August 1997 French and German, the Spanish and
Italian, the Brazilian and the Polish builds draw their subtitles with the system's Arial at 13 pixels, not smoothed. The port draws them with Liberation Sans,
which has Arial's metrics, at the same size, rasterised by `ab_glyph` and
thresholded to one bit, so every platform draws the same pixels; the text
bytes are read in the release's code page (`TextCodePage` in
`crates/atlantis-data/src/text.rs`): Windows-1252, but for the May 1997
French and German CDs and the Dutch and Swedish CDs, whose texts are in
the DOS code page 850, and the Czech CD, whose texts are Windows-1250.
The font is bundled
in `assets/fonts`.

The Chinese CDs ask Windows for a face named `MingLi` with a 16-pixel
cell, which no Windows has: a Chinese Windows draws their subtitles with
its MingLiU (Traditional) or SimSun (Simplified), the bytes read in its
code page (Big5, GBK), in rows 18 pixels apart over the black shadow.
The port draws them with the player's own `mingliu.ttc` / `simsun.ttc`
when one is beside the game's files or the discs' images (the face of
that name in the collection), else with Noto Serif TC / SC, the same
Ming / Song style, bundled as subsets to the characters of the two
releases' scripts plus ASCII and the punctuation
(`assets/fonts/make_cjk_subset.py` reads the characters from the discs),
at 16 pixels per em, monochrome, by the TrueType scan conversion rules
(a pixel whose centre is inside the outline or on it is on; where a row
or a column of pixel centres crosses a stroke between two centres and
neither pixel is on, the one nearer the stroke is on: the dropout control
that keeps the thin horizontals of a Ming / Song face at that size). A
two-byte character the face has no glyph for (the code page's
user-defined area) draws nothing but keeps its full-width cell. The size
Windows renders the face at, and whether it drew its embedded 16-pixel
bitmaps, are not known. MingLiU before version 7.00 (Windows XP's and
older) draws right only through its hinting, which the port does not
run, and is not used. In the HD mode the sharp subtitles use the same
face at the output's resolution.

The DVD's Japanese build asks Windows for MS PGothic (`ＭＳ Ｐゴシック`,
the face of `msgothic.ttc` on every Japanese Windows) at the same 16-pixel
cell and hands it the Shift-JIS bytes of its `SCENAR\CHAPJnnn.CON` texts
(code page 932). The port draws them with the player's `msgothic.ttc` (its
face MS PGothic), from beside the game's files or, on the desktop, from
the system's fonts (`subtitles::system_font`: `%WINDIR%\Fonts`, the macOS
and Linux font folders), else with Noto Sans JP, bundled as a subset to
the characters of the Japanese folder's scripts (`make_cjk_subset.py
--jp ... --ja <side B>/FACE_B/JAP`), by the same rules. Its rows are cut at
every space (no window, no width: `subtitles::cjk::japanese_rows`), drawn
18 pixels apart from a bottom row 36 pixels lower than the other builds'
(base 0x1f2), whole up to the screen's edge (TextOutA on the screen
surface: a row past the screen is clipped there, not ended before its
first glyph past 635). Its English subtitles (the SUBTITLES button's
second state) are cut as the reference's and drawn in the same font, at
the reference's base.

The May 1997 English CD has no Windows text: it draws its subtitles with the
8x8 pixel font `DIALOG\FONTS.BIN` of the game's archives (one glyph per
byte, the IBM PC set), white over a black shadow, in rows 10 pixels apart
broken in a 75-byte window, and the port does the same (`BitmapFont`,
`split_subtitle_1997`). The original does not clip its rows: the rows
wider than the screen (two of the shipped texts', each shown as the first
line after start-up) go on at the left of the next pixel row, as they do
here. The text is broken in a 1 KB buffer that only the dialog lines and
the game-over narration write, each a NUL after its text and the rest
left as it was, and cleared once at start-up: when a text's last word
crosses the window's end the breaker reads on past the NUL, into zeros or
what an earlier, longer line left there, so a line's rows can depend on
the lines shown before it (18 English lines read in file order). The port
keeps that buffer as the original does (`SubtitleTextBuffer`, written for
every line the scripts run, shown or not). The May 1997 French CD draws
its subtitles the same way, eight of its rows wider than the screen; its
texts are in the DOS code
page, whose accented letters (`0x82` é, `0x85` à...) are those of the
font's IBM PC glyphs, so the accents show as they should, byte for byte.
So does the Dutch CD (`é ë è ï ú`), eight of its rows wider than the
screen, and the May 1997 German CD (`ü ä Ä ö Ü ß`), nine of its rows wider
than the screen. The Swedish CD (`ä å ö Ä Å Ö é`) breaks its rows another way: always
at the last space before the end of the 75-byte window, never at a space
after it, so none of its rows is over 75 bytes or wider than the screen
(`split_subtitle_1997_back`). A run of 75 bytes without a space, which no
shipped text has, makes that original fault; the port cuts it at 75
bytes.
Whatever shows these texts otherwise (the outline font, tests) reads
them as code page 850.

The Chinese CDs break their rows in a 75-byte window too, but cut after a
double-byte punctuation mark, found backwards from the window's end
without following the lead bytes (`subtitles/cjk.rs`): the Traditional
build after Big5 `，。；？！…`, the Simplified one after GB2312 `，。？！`
or before an ideographic space `　`, the next row then starting on the
space's second byte, so that row's characters are read one byte out of
step (72 rows of the shipped texts). The port does the same, row for row
(the tests compare every dialog line with the original functions run
under emulation); with the rows' fix (`fix_chinese_rows`), the Simplified build's row
after an ideographic space starts after the whole space (27 of those
rows), and its marks are only read where a character starts, so that no
mark is read across two characters (`。　` read as `！`: the other 45
rows); then every row starts and ends between two characters (the tests
compare every line with the original function run with those two
changes). The original's arithmetic is kept as it is: after the first
row the checks read one byte past the mark (with the rows' fix, in
the Simplified build, only when that byte starts a character), and a
later window without a mark gives empty rows (with the rows' fix,
in the Simplified build, the port's cut below). A first window without a mark sends the
original's scan back past the start of its buffer (one Traditional
line, CHAPI084's game-over narration, 80 bytes): what it then does is
unknown, and the port cuts that row at the last character boundary
within 75 bytes. The buffer holds the line as the dialog code copies it,
up to the CR, so the blanks that end most Traditional lines (and some
Simplified ones) count: with its final space, a text of 75 bytes is two
rows, the second mostly the space alone (17 Traditional lines, 2
Simplified ones). So do the 1997 builds' breakers (the buffer above);
the 2001 build's is given the text without them.

### Game builds

The port knows twenty-six builds of `atlantis.exe` (`ExeBuild` in
`crates/atlantis-data/src/exe.rs`), found by their size and the PE
header's timestamp (the 2001 build and the patch 1.01 build have the same
size, as have the August 1997 French, German and US builds and the Spanish
and Italian ones, the English, Dutch and Swedish 1997 retail
builds, the DVD's English, French, German, Spanish and Italian
builds, and its Dutch and Swedish ones, and the Japanese DVD's and the
Traditional Chinese CD's); the English DVD's and the Perfect Edition's executables share
size and timestamp too, and are told apart by a path string
(`ExeBuild::path_check`). Their tables are read where each build has
them, and the code differences that change what a player sees follow the
build:

| | 2001 English CD | GOG.com (1999) | English retail CD (May 1997) | French, German and US English (August), Spanish and Italian retail CDs (1997) | French retail CD (May 1997) | Traditional and Simplified Chinese CDs (1998, 1999) | DVD (1998) and Perfect Edition | Japanese DVD (1998) |
|---|---|---|---|---|---|---|---|---|
| subtitles | Arial, 14-pixel rows | Arial | 8x8 font, 10-pixel rows | Arial | 8x8 font, 10-pixel rows (DOS code page texts) | MingLiU / SimSun, 18-pixel rows (Big5 / GBK texts) | Arial, 14-pixel rows (the Dutch and Swedish DVDs' DOS code page texts read as Windows-1252) | MS PGothic, 18-pixel rows (Shift-JIS texts), cut at the spaces and 36 pixels lower; English: the reference's rows |
| SUBTITLES item | three-click cycle | three-click cycle | plain toggle | plain toggle | plain toggle | three-click cycle, on at start-up | three-click cycle | three states: Japanese, English, none (the chapter's script read again) |
| cursor ids 0x219 / 0x21a | navigate cursor | talk cursor | talk cursor | talk cursor (US: navigate cursor) | talk cursor | talk cursor | talk cursor | talk cursor |
| Rhea always on camera 2 | yes | no | no | no (US: yes) | no | no | no | no |
| second death in a section | same narrator line | next line | same line | next line | same line | next line | next line | next line |
| game-over voice | after the image | after the image | before the image | after the image | before the image | after the image | after the image | after the image |
| players.atl | 97 bytes | 97 bytes | 95 bytes; names in capitals, 0x20..0x7a | 95 bytes | 95 bytes; names in capitals, 0x20..0x7a | 114 bytes | 97 bytes | 97 bytes |
| new-player row | `#` marker, label without it | `#` marker, label without it | the label itself | the label itself | the label itself | the label itself | `#` marker, label without it | `#` marker, label without it |
| hexagon puzzle pieces | always | always | with object 402 in hand or FLAGTEMP6 = 2 | with object 402 in hand or FLAGTEMP6 = 2 | with object 402 in hand or FLAGTEMP6 = 2 | with object 402 in hand or FLAGTEMP6 = 2 | with object 402 in hand or FLAGTEMP6 = 2 | with object 402 in hand or FLAGTEMP6 = 2 |
| ogre queen reveal | 3 frames of 1 s | 3 frames of 1 s | 5 frames of 0.375 s | 3 frames of 1 s | 5 frames of 0.375 s | 3 frames of 1 s | 3 frames of 1 s | 3 frames of 1 s |
| rat puzzle pass | 5 ticks after each | 5 ticks after each | a 5-tick deadline | 5 ticks after each | a 5-tick deadline | 5 ticks after each | 5 ticks after each | 5 ticks after each |
| warp cursor animation | two steps a frame | two steps a frame | one step a frame | one step a frame | one step a frame | one step a frame | one step a frame | one step a frame |
| LOAD scrollbar (12+ checkpoints) | knob from the bar's top | knob from the bar's top | knob from y 0, not clamped | knob from y 0, clamped at the bar's top | knob from y 0, not clamped | knob from the bar's top | knob from the bar's top | knob from the bar's top |
| LOADMUSIK / DELMUSIK | as listed | as listed | nothing when the first track plays | as listed | nothing when the first track plays; LOADMUSIK only at a current music volume of 5 or more, and all or nothing on its first track | as listed | as listed | as listed |
| StartMusik of the playing track | fade-in re-armed | fade-in re-armed | fade-in re-armed | fade-in re-armed | nothing | fade-in re-armed | fade-in re-armed | fade-in re-armed |
| credits letters E b d g n t | | | | | one pixel narrower | | |  |
| `off1` dialog lines | off1 player (none in the scripts) | off1 player (30 lines) | no such player or line | no such player or line | no such player or line | off1 player (29 lines) | off1 player (30 lines) | off1 player (64 Japanese lines, 61 English) |

Two rules that the port once kept for the Chinese builds alone now follow
the original in every build: a menu's sprite record is drawn at the y the
record holds (the LOAD scrollbar's knob at the place the picker gives it,
not the menu file's), and an `off1` line is played by the off1 player
wherever the executable has it (the GOG.com scripts' 30 such lines,
which the port played as `off` lines, the view redrawn, before).

The German retail CD's build (August 1997) is the August 1997 French
build's code byte for byte, built again with German strings: everything
in that column applies to it. Its new-player row reads `NEUER SPIELER`,
and as that string is one byte shorter, its credits font table (which
the player-name font's glyphs past 101 read, see below) starts one byte
earlier. Its CON texts are Windows-1252; its menu, LOAD-list and credits
texts hold the umlauts at the DOS code page's places, where the sprite
fonts have their glyphs. Those fonts have no `ß`: the three LOAD-list
names that spell it (`verläßt` twice, `Außerhalb`) show a gap of 7
pixels in its place in the original, and two `s` in the port with the
`ß` fix (`fix_sharp_s`, see [Enhancements](#enhancements)).

The Spanish retail CD's build (August 1997) is the August 1997 French
build's code but for one line, the reference's: the rat puzzle's search
for the rat's place on its trajectory (T0023) starts again from the
trajectory's first point, where the French build searches on from where
it was. Its new-player row reads `Jugador nuevo`, one byte shorter than
the French one, so its tables are at the German build's addresses; its
credits font table holds the 2001 build's bytes (the typed `í ú ñ` of
the LOAD list advance 10, 14, 14 pixels; 17, 2, 10 in the French
build).

The Italian retail CD's build (July 1997, eleven days before the French
one) is the August 1997 French build's code but for the menu walk: a
menu line at a fixed place (`<x,y>`) answers the pointer over 16 pixels
per byte of its text instead of 22, and a menu byte above 0xa8 is drawn
as a space (no Italian menu has one). The zones fall short of the drawn
words (the zone of `OK` ends 11 pixels before the end of its `K`, that
of `Annulla` 18 pixels before its end), so the right end of those
buttons neither highlights nor takes a click; the port does the
same, and with its fix (`fix_menu_line_width`) gives them the 22 pixels of every
other build (see [Enhancements](#enhancements)). Its new-player row
reads `Nuovo Giocatore`, which moves its credits font table one byte up
from the French build's.

Both have Windows-1252 CON texts (the Spanish `¡ ¿ á é í ñ ó ú ü`..., the
Italian `à è é ì ò ù`), broken into rows as the 2001 build breaks them;
their menu, LOAD-list and credits texts hold their letters at the DOS
code page's places, where the sprite fonts have a glyph for each.

The US retail CD's build (Interplay, August 1997, built two days after
the French one) is the August 1997 French build's code with two of the
2001 build's rules, its only code changes: the warp cursor shows the
navigate cursor, not the talk cursor, over the characters 0x219 and
0x21a, and Rhea (character 0x230) is always on camera 2 in the dialogs.
Everything else in that column applies to it. Its new-player row reads
`New Player`, four bytes shorter than the French one, so its credits
font table, inventory and guest tables are four bytes up from the
French build's (with its bytes: the typed 0xa1, 0xa3, 0xa4 of the LOAD
list advance 17, 2, 10). Its data are the August 1997 revision (the
French August discs' scripts, fonts and menu files) with English texts:
the May 1997 English CD's dialog texts with 31 lines corrected or in
American spelling, a few script changes of that revision (chapters 15,
47 and 70, two sprite offsets), CON texts in ASCII; its discs hold the
same copy of every member they share.

The Dutch retail CD's build (June 1997) is the English May 1997 build's
code: everything in that column applies to it, but for the names typed
on the player screen, taken from 0x20 to 0xa7 and kept as typed (as the
later builds; not in capitals). Its new-player row reads `Nieuwe
speler`, which moves its credits font table 3 bytes and its inventory
and guest tables 4 bytes up from the English build's. Its start-up
plays the R&P Electronic Media logo (`UBB_VUE\LOGORP.HNM`, 60 frames,
silent) after the Cryo logo and its one-second pause, before PREINTRO,
at the cinema pace. Its texts are in the DOS code page.

The Swedish retail CD's build (June 1997) is the English May 1997
build's code too, with every table at the English build's address: its
new-player row reads `Ny spelare`. It has the Dutch build's name entry
(0x20 to 0xa7, kept as typed) but not its R&P logo, and three changes
of its own: the subtitle rows are broken at the last space of the
75-byte window (see [Subtitles](#subtitles)); the name entry also takes
`Ä Å Ö ä å ö` and stores them as the DOS code page bytes the player-name
font draws (0x8e 0x8f 0x99 0x84 0x86 0x94); the LOAD scrollbar's knob
starts at y 0 but is clamped at the bar's top, and a row click counts
the list's offset, as in the later builds. Its texts are in the DOS code
page.

The German retail CD's first pressing (May 1997) has the English May
1997 build's code too (825 of its 829 functions, built two days
earlier): everything in that column applies to it, and its texts are in
the DOS code page (`ü ä Ä ö Ü ß` at 0x81 0x84 0x8e 0x94 0x9a 0xe1),
which its 8x8 font (the English `DIALOG\FONTS.BIN`) shows as they are.
Its new-player row reads `NEUER SPIELER`, which moves its tables as in
the Dutch build (the credits font table 3 bytes, the inventory and
guest tables 4 bytes up), and its credits font draws `b` one pixel
narrower than the English build's. It is the only build whose
developers' keys were left in: its input poll toggles a debug panel
(46 rows of engine variables in the 8x8 font, drawn by the frame
presenters of the menus, the warp view, the puzzles and the videos)
with `T`, and while `R`, `F1` or `F3` is held flips the ogre game's
queen flag, the edge-scroll look mode and an unread flag once per
frame. The port does not model these keys (a choice left open). Its
disc 1 holds other copies than discs 2 to 4 of the CD, error and wait
texts, two menus, EPI.TXT and the credits font CREDBLAN.SPR (whose `b`
is drawn 2 pixels further left on disc 1): the original loads the
first at start-up, from disc 1, and the credits fonts at each credits
run, from the disc in the drive, as the port does (below). Its scripts
are the 2001 build's but for a DELMUSIK at the start of chapter 35 (the
2001 build's has none) and a second STARTMUSIK in chapter 36, which the
port runs as written.

The Traditional Chinese 4-CD release's build (July 1998) and the
Simplified Chinese one's (March 1999) are the French August 1997 build's
code moved toward the 2001 build by an intermediate 1998 build (the
three-click SUBTITLES item, the LOAD scrollbar's knob and clamp, the rat
puzzle's restarted search, the 2001 credits widths), with changes of
their own; the Simplified build is the Traditional one with another
subtitle breaker. Their tables are at the same addresses (the
new-player row `New Player`, no `#`), and their texts are double-byte:
Big5 (code page 950) and GBK (code page 936), decoded with `encoding_rs`.
Their discs are detected, whether copied or as images (the Simplified
discs name their files in lower case), and the game runs. Their own
rules (`ExeBuild::cjk_breaker`, `subtitle_row_step`,
`menu_sprite_banks`, `menu_toggle_sprites`, `load_list`,
`cinema_captions`, `subtitles_on_at_start`, `players_names_block`,
`off1_player`) are fields of their build entries; their subtitles are
described in [Subtitles](#subtitles). Their discs are the ones ScummVM
detects by the md5 of the first 5000 bytes of `atlantis.exe` and
`BIGCD1.BIG` and the archive's size (a disc test checks it); the port,
as for every build, tells them apart by the executable's size and PE
timestamp.

Their interface is drawn as theirs: the menus are sprite records of
SPRCHI1.SPR (SPRCHI2.SPR on the hovered record, labels included), the
options toggles are sprite records too (while SUBTITLES is off the
original reads its record one byte out of step: the record keeps the
place an earlier walk gave it, with a wrong width and height; the minor
bug fixes read it in step);
the LOAD list shows EPICHI1.SPR frame *n* on row *n* (EPICHI2.SPR when
hovered) whatever checkpoint the row holds, and a row loads the chapter
of the executable's table at its position, its title centred by the
table's width, and the scrollbar's knob is drawn at the place the
picker gives its record (the original reloads a sprite record's stored
y, as every build does); the opening cinematic (`CINEMA=20`) has its
captions from SUBCHINE.SPR on the 200 Hz ticks of the original, over
that video only (the original keeps the CINEMA number 20 until the next
CINEMA command and frees the bank after the video, so another video
played within 94 s of the opening's start, when it is cut short, would
be drawn over from the freed bank: what shows is not known); SUBTITLES is
on at every start-up; `players.atl` is 114 bytes (a 102-byte names
block, a deletion with four players keeping the New Player row past the
count, as the original does); an `off1` dialog line (29 in each
release's scripts) is played by the off1 player: off0's, with the screen
buffer (the first IX buffer, what the last video or LOADMUSIK copy left)
copied to the screen once the voice has loaded. The 2001 code line has
that player too (the GOG.com scripts' 30 `off1` lines), the 1997
executables not (`off1_player`).

The original opens one archive at a time, the inserted disc's. What it
loads at start-up (the menus, the CD and error texts, EPI.TXT, the menu
font, PREINTRO.TGA, and in the 2001, 1999 and August 1997 builds
CREDITS.TXT) comes from the disc it starts from, disc 1 in the port;
what it reads when it uses it comes from the disc in the drive: the
player-name fonts FONTMIN / FONTMIN2 (on entering the LOAD list and the
player screen), the credits fonts CREDBLAN / CREDBLEU (at each credits
run, in every build) and, in the 1997 builds of the English May code
(English, French May, German May, Dutch, Swedish), CREDITS.TXT. The
archive keeps the copies of each disc (`BigArchive::set_disc_copy`), and
the port reads these members from the current disc's archive. Only two
CDs have copies of these that differ (the Swedish discs 2 to 4 hold
older CD texts, EPI.TXT and SELEMENU.TXT, which the original never
shows, and the same CREDITS.TXT and fonts as disc 1). The Dutch disc 2
holds an older revision (the menus at fixed places, EPI.TXT's typos,
`Musiek`, CREDITS.TXT one line shorter, PREINTRO.TGA without the R&P
and Cryo logos, FONTMIN fonts with other `j` and `'` hotspots); the
German May discs 2 to 4 another CREDBLAN.SPR (the hotspot of `b`). So
while such a disc is in use, its copies show, as in the original; with
the fix (`fix_disc_revision`), disc 1's, whatever the disc.

Cryo's Windows patch 1.01 (`AT1CDINT.EXE`, December 1999) replaces
`atlantis.exe` (and `cryo.dll`) in a CD installation, English, French,
German, Dutch, Swedish, Spanish or Italian, and keeps its `BIGCD1.BIG` … `BIGCD4.BIG`. Its executable is the
1999 build that GOG.com later edited for its release: everything in the
GOG.com column applies to it, and its tables are at the GOG.com build's
addresses. Its interface is French whatever the CD (the new-player row
reads `NOUVEAU JOUEUR`), so the options menu shows *CD, patch 1.01,
French (1999 build)*. Over the Dutch, Swedish or May 1997 German CD,
whose texts are in the DOS code page, it draws them as Windows-1252, as
it passes them to Windows: the accented letters show as other signs (the
Swedish and German `ä` as `„`), and its name entry has no Swedish letters. GOG.com's own edits of that build (no pause when
the window is inactive, no free-space checks, a delay before each row
copy, no start-up CD scan, an immediate exit on closing) concern how the
original runs on a later system, not the game; the port handles the
window, the disk and the pace in its own way for every build.

The Czech CD (Bohemia Interactive, 2000; the same discs, disc 1 with a
PDF manual added, in the magazine re-issue GAME4U Speciál 2, 2001) ships
that 1.01 program as its `atlantis.exe`, byte for byte, over archives of
its own: the US August 1997 discs' (the same scripts, films and English
voices) with Czech dialog texts, menus, chapter names and credits, the
six sprite fonts (FONTMAX, FONTMAX2, FONTMIN, FONTMIN2, CREDBLAN,
CREDBLEU) redrawn with a glyph for each byte up to 0xff, and an end
picture of its own (`IMAGES\END.TGA`). Since the executable cannot tell it from the patch, the port
recognises the release by its player screen's menu
(`SPRLIST\SELEMENU.TXT`, `ZVOLTE JMÉNO HRÁČE`) and plays it as its own
entry, `atlantis-cd-cs-714240` (`exe::CS_CD`: the patch build's every
field but the name, which keeps its saves apart, and the code page), shown
*CD, Czech (Bohemia Interactive, 1999 build)*. Its texts are
Windows-1250: the program passes the subtitles to Windows in Arial asked
in the default character set, which a Czech Windows reads in code page
1250 (`č ř ů ě ť ď ň`, where a Western Windows reads `è ø ù ì` and other
signs), and the port reads them so. The rows are the 2001 build's,
as its breaker is. The menus and the LOAD list draw the Czech letters
from the fonts' new glyphs, at the widths the program reads for them: as
the original's tables have 137 FONTMAX widths and 101 FONTMIN advances,
the bytes past them read on in the table that follows (FONTMIN's after
FONTMAX's, the credits font's after FONTMIN's), and the port reads them
the same way. The program's French new-player row (`NOUVEAU JOUEUR`)
stays, and its name entry takes the Windows-1250 letters up to 0xa7
(`Š Ť Ž š ť ž`). Its 0xe1 is `á`, which the Czech fonts draw, so the
`ß` fix does not apply to it.

Cryo's DVD-ROM of 1998 holds eight builds of the 1998 program the
Chinese builds descend from: every flag above is the Chinese builds' but
where those changed it (their
text, menus, LOAD list, captions, players.atl and SUBTITLES at start-up),
plus each language's own rule: the Italian build's 16-pixel menu zones
(as the Italian CD, `fix_menu_line_width`), the Swedish build's name
entry that stores the Swedish letters as DOS code page bytes (as the
Swedish CD), the Dutch build's R&P logo (`LOGORP.HNM`, as the Dutch CD).
The Perfect Edition's executable is the English DVD's with its paths made
relative. Each language's tables were located by the instructions that
read them (the credits widths of the German, Dutch, Spanish and Italian
builds are their own: the reference's 180 bytes cut to 177 or 179 by the
inventory table after them, whose bytes the original reads for the codes
past them, as the port does). The DVD's builds read the shared folders
(`CYCLO`, `DIALOG`, `PUZZLES`, `UBB_VUE`, `WAM`) at the root of the
disc's side (`\face_a\...`, `\face_b\...`) and the others in their
language's folder; `atlantis_data::dvd::DvdFiles` serves a language that
way from a copy of a side, the drive, or the images of the sides (their
ISO 9660 tree, which lists every file of the UDF bridge discs). The
Dutch and Swedish DVDs ship the CDs' subtitle texts, written in the DOS
code page for those CDs' bitmap font, which the 1998 program draws
through Windows as Windows-1252: the port shows them so by default, and
in the DOS code page with `fix_dos_letters`. The DVD's scripts keep the
CD's `ChangeCd`, `LoadMusik` and `DelMusik` lines (GOG.com removed them):
the port takes them as it takes the CDs' (no disc prompt; the copies'
trace in the video buffer). Every dialog line's subtitle rows of each
DVD language were checked against that build's breaker run under
emulation.

The Japanese build is the Chinese builds' parent: the 1998 program with
the LOAD list's rows and title drawn from sprites (`EPI1.SPR` /
`EPI2.SPR`, 74 Japanese chapter names, the Chinese builds' chapter table)
and the opening film's 13 captions (`SUBINTRO.SPR` over `CINEMA=20`),
both by the code the Chinese builds kept, at their own addresses; its menus
and voices are English. Its SUBTITLES button has three states
(`ExeBuild::subtitle_languages`), kept in the three-click counter:
Japanese (`CHAPJnnn.CON`), English (`CHAPInnn.CON`, the English DVD's
texts) and none; each click reads the chapter's script again in the
language of the new state (the port does it when the in-game menu
closes, `ScriptHooks::reload_con_text`: nothing reads it meanwhile), the
menu shows the state's word (`//JAPANESE&&ENGLISH&&NONE`), and a subtitle
is shown while the state is Japanese or English whatever SUBTITLES is
(the drawer has no test of its own). Its start-up plays two films the DVD
does not hold, `\face_b\ubb_vue\logogaga.hnm` and `logospik.hnm` (its
Japanese publishers' logos), before the Cryo logo: the player's open fails
and shows the error box "Fichier introuvable : " and the path, which the
port shows as the original (its own box, OK to close), or skips with
`fix_startup_logos`. The Japanese scripts lack the two chapters no script
reaches (10, 86).

The Italian *Atlantis Collection* DVD (2014) installs an unpacked tree
equal to GOG's Italian one, with a 714240-byte `Atlantis.exe`: the 1.01
patch program (same size and PE timestamp, so played as
`atlantis-patch-fr-714240`, shown *CD, patch 1.01, Italian (1999 build)*)
with three code edits for the original's platform (no CD scan, no
free-space checks, `.\` drive strings) and the row `#NUOVO GICATORE`,
as spelt in GOG's Italian executable. No table differs from the patch's.

The Brazilian CD (*Atlantis: A Lenda Perdida*, MSD Multimídia, 1997, 4
CDs, dubbed) has its own build, `atlantis-cd-pt-692736` (December 1997,
shown *CD, Brazilian Portuguese (MSD, December 1997 build)*): the 1998
program's code line as a Spanish build of October 1997 has it, which
plays as the DVD column above but for its player list, which is the
August 1997 builds' (the new-player row `Novo Jogador` is the label
itself, the rows read up to it) over the Chinese builds' 114-byte
`players.atl`, with the August builds' deletion. Its archives are the
August 1997 discs' with Portuguese voices and lip-sync, texts
(Windows-1252), chapter names, credits, an end picture and the six
sprite fonts redrawn with a glyph for each byte up to 0xff; its
executable holds the widths of those fonts (`ExeBuild::menu_widths`: 224
FONTMAX widths, 191 FONTMIN advances, then the credits widths), which the
port's menu walk, label measure and FONTMIN drawers read
(`FontMaxWidths`, `FontMinAdvances::of_build`). Every dialog line's rows
were checked against its breaker under emulation. Its name entry, as the
original's, takes the bytes up to 0xa7, so `ã`, `ç` and the other
letters above it are not taken; its 0xe1 is `á`, so the `ß` fix does not
apply to it.

The Polish CD (*Atlantis: Zapomniane opowieści*, IPS Computer Group, 4
CDs, dubbed) has its own build, `atlantis-cd-pl-661504` (6 November
1997, shown *CD, Polish (IPS Computer Group, November 1997 build)*): the
1998 program's code line, which plays as the DVD column above but for
its player list, the August 1997 builds' (the new-player row `Nowy
gracz` is the label itself) over their 95-byte `players.atl`. Its texts
are Windows-1250, drawn by GDI in Arial asked in DEFAULT_CHARSET
(FUN_0041a850). It was read from disc images whose volumes are dated
September 1999; their credits name IPS Computer Group for the Polish
version. Its fonts have 224 glyphs, its executable 223 FONTMAX widths:
from byte 0x99 on an entry is its own glyph's width or the next glyph's
(0xe5's is neither), and eight Polish letters, `Ó Ż ą ć ę ś ź ż`, take
the next glyph's (`ź` 2 pixels for a 17-pixel glyph); the port keeps it.
Its tables and the code rules in `PL_CD` were read in its disassembly;
no line was run under emulation. Its name entry, as the Brazilian one,
takes the bytes up to 0xa7.

In every build the player-name font (FONTMIN) has advances for 101
glyphs, and the original reads those of the glyphs past them from the
credits font's table that follows it; the port does the same with each
build's table (in the August 1997 French build a typed `£` advances 2 pixels,
in the 2001 build 14). Likewise the menu font (FONTMAX) has 137 widths, and
a byte past them reads the FONTMIN advances that follow; only the Czech
CD's menus hold such bytes (the Brazilian CD's program has tables of its
own, of 224 and 191 bytes, and the Polish CD's, of 223 and 191).

The May 1997 French build is the English May 1997 build's code, compiled five
days earlier against an older `cryo.dll`, with its own music copy rules.
By default the port follows them; with the LOADMUSIK fix (`fix_loadmusik`, on by
default) LOADMUSIK copies its tracks one by one as the other builds do,
so that a list whose first track is there leaves no other listed track
uncopied; it still copies nothing below a current music volume of 5. The
playing track's StartMusik does nothing in either case. As for every
build, playback reads the archives, so a track the original would not
have copied still plays. For the seven dialog lines whose talking head
has no INITDIAL record, that build's `cryo.dll` reports the failed open
differently and what the original then does is not established; the port
does what it does for the other builds (the error box, the line skipped).

The port's cursor animation steps every 80 ms for the two steps a frame
of the later builds, every 160 ms for the 1997 builds. Where the analysis
of the 1997 builds leaves an effect open, the port keeps the 2001 build's
behaviour: the English one's DelMusik also deletes the playing track's
(open) file, both builds' rat puzzle trajectory search past the end of a
trajectory, a LOAD row past the list. The English one's game-over
narration is started at entry from the current dialog letter, which is
the 2001 build's letter for every game over of the shipped scripts.

### The desktop front end and the game library

`crates/atlantis-app/src/main.rs` decides what the window starts with:
the game folder of the command line, else the game library
(`library.rs`, the file `games.txt`) through `session::startup`: its one
game, the first-start flow of `desktop.rs` (detection, explanations, the
folder picker, the copy from the discs) when it is empty, or the
library's screen (`launcher.rs`, the state, input and drawing on the
640x480 screen; `session.rs` carries out its actions). The `App` can
drop its engine and start another without restarting the process:
`App::stop_game` drops the `Runner` (the engine's async task: the
engine runs on the event-loop thread and its worker threads are scoped
to each frame, so nothing is left running) and closes the sound stream,
frees the pointer and closes the menu; `App::install_game` takes the new
`Sys` and `Runner`, reopens the sound stream on the new mixer, and puts
the new release's title, icon and settings store (one per build) in
place. A test checks that the old `Sys` is freed. The web build keeps
its single folder picked in the page.

The library holds Atlantis II's and Atlantis III's folders beside the
first game's (`games.txt` stays one folder per line; the game is told from the
folder's files each time). `setup::kind_of` decides: Atlantis Evolution
first (`Atlantis Evolution.exe` beside `3D/OnGameEnter.lua`, or that
script and `Texts/` alone, refused then with what is missing; see
[Atlantis Evolution](#atlantis-evolution)), then Atlantis III
(see [Atlantis III](#atlantis-iii)), then Atlantis II when
`atlantis2_data::files::holds_atlantis2` says so (`atlantis2.exe`, or
`Game.exe` beside `wam` and `scenar`), else the first game when the
folder holds `atlantis.exe` or CD images that are not all Atlantis
II's discs (one image that opens and is not one of them is enough, so
a folder of both games' images is the first game's; images that do not
open count for the first game unless one of Atlantis II's discs is
beside them). `setup::find_root` looks a few levels down for either game (or
one of them), and never looks into the other game's folder, so neither
detection takes the other game's folder; `setup::candidate_folders`
reads the GOG.com product ids from the registry (both views; the first
game's 1207658944, Atlantis II's 1207658951, Atlantis III's 1207658958,
Atlantis Evolution's 1294416884)
besides the usual folders.
`desktop::open_any` opens either: the first game's `Game`, or Atlantis
II's build (`A2Files::open_dir`, which needs its discs in the folder or
a folder inside it: the library keeps no `--discs`). Atlantis II has
its own `ApplicationHandler` (`a2.rs`), and a program makes one winit
event loop: chosen in the library (or the library's one game), the
session keeps its folder (`Session::take_atlantis2`), the window is
hidden and the loop ends; `main.rs` runs the first game's `App` with
`run_app_on_demand`, drops it (its window, its sound) and runs Atlantis
II on the same event loop (`a2::run_window_on`). Its options menu then
has the "Game library..." entry, and Shift in its first two seconds
(the library's one game, started without the screen) does what it does
for the first game; either one ends that run with `a2::Ended::Library`,
and `main.rs` makes a new `App` showing the library's screen and runs
the loop again. Atlantis III and Atlantis Evolution run the same way
(`a3.rs`, `a4.rs`: `a4::run_window_on`; see [Atlantis III](#atlantis-iii)
and [Atlantis Evolution](#atlantis-evolution)). The first start (`desktop::first_of_each_game`) looks
in `setup::candidate_folders` only, as before, and opens folders until
it has the first one of each game: one game found is offered as
before, two or more are added to the library. A folder picked in the
folder picker that holds two games or more (`setup::find_roots`) asks
which of the first two. The web build finds any of the four games among
the picked files (see
[Atlantis II in the browser](#atlantis-ii-in-the-browser)).

Cryo's DVD is one disc of eight languages: each is its own edition and
its own library entry, the language's folder below the disc's root
(`<root>/FACE_B/ITA`), `<root>` being a copy of a side, the drive, or a
folder of the sides' images (the entry's path then names no folder on
disk). `desktop::dvd_locations` lists the languages a picked folder gives
(the root, its `FACE_x` folder, a language's folder, or folders of both
sides' copies side by side), `desktop::open_with_kind` opens an entry
(`desktop::dvd_language_of`: the language and its root; the folder's
files, else the images in it), and a language whose side is not there
while the other is gives `GameError::DvdOtherSide` (shown as *on the
other side of the DVD*, as the original's AUTORUN.EXE says it). Add a
game folder, the first start and Find installations add every language
found; Locate keeps the entry's language.

### The SDL2 front end (handhelds and PortMaster)

`crates/atlantis-sdl` runs the first game through SDL2, for the devices
PortMaster serves (handhelds on ArkOS, ROCKNIX, muOS, Knulli; Batocera):
most have no desktop, so SDL draws through KMS/DRM (or under Wayland or
X11 when there is one). It is based on Klaas Van den Broeck's (@Klaasvdb)
R36S front end, [atlantis-native-handheld](https://github.com/Klaasvdb/atlantis-native-handheld)
(GPL-3.0-or-later), whose gamepad-as-mouse code and on-screen keyboard he
agreed to bring into Atlantis Native; the files taken from it say so in
their headers.

- `main.rs` (needs SDL2, `--features sdl`; linked dynamically against the
  system's `libSDL2-2.0.so.0`): the 640x480 RGB565 frame in a streaming
  texture, scaled to the screen keeping 4:3; the SDL audio callback pulls
  the engine's mixer; the saves and `settings.ini` in `saves/<build>`
  next to the program (or `$ATLANTIS_SAVES`); the port's options menu
  (`OptionsMenu` without its HD, full screen, library and support
  entries) on Select, F10 or O, the game paused while it is open.
- `pad.rs`: the SDL devices. A pad SDL maps is read as a game controller,
  another as a raw joystick numbered by a preset chosen from its name,
  GUID vendor and button / axis counts (`config::Preset::for_device`:
  the Linux evdev order for an Xbox-style pad with 10 or 11 buttons and 5
  axes or more, such as an Xbox Wireless Controller over Bluetooth, which
  SDL does not map; the R36S's numbering otherwise) and changed by
  `controls.ini`; only the events of
  the pad in use count; an unplugged pad lets go of what it held (its
  mouse button or key released in the game) and the next connected one
  takes over; one plugged in later is taken.
- `buttons.rs`: the buttons' meaning (A left click, B right click, X
  Space, Y Enter, Start Escape, Select the on-screen keyboard in a game
  menu or the options menu elsewhere, Select + Start quit); a release
  reaches the game only for a press it had.
- `motion.rs`: the pointer and the panoramic view. The sticks' dead zone
  is a circle (default 6000 of 32767 for a mapped pad, 4000 for a raw one;
  `deadzone` in `controls.ini` for both), the tilt beyond it squared. The
  speeds are per second (pointer 420 px/s, view 600 px/s at full tilt,
  `pointer_speed` and `look_speed` in `controls.ini` scale them) and
  applied once per engine frame for that frame's duration, so the motion
  does not depend on how often the main loop turns (Klaas's applied a
  per-frame speed at every turn of its loop, about every 4 ms: three to
  four times too fast, and slower when the device was busy). The D-pad
  starts at 30 % of full tilt and reaches it in half a second; the view
  held near full tilt doubles its gain at full tilt and speeds up to three
  times after a third of a second, over 1.5 s.
- `osk.rs`: the on-screen keyboard, a grid of 4 rows of 13 cells over the
  top of the frame (above the player screen's title): A..M, N..Z, the
  digits and `- . '`, then four wide keys (the case switch, Space, Erase,
  Done). Every key is within every build's name entry (0x20..0x7a: the
  English 1997 build stores a..z as A..Z, the others keep the case and
  take up to 0xa7). The D-pad or the left stick (its larger axis) moves in
  two dimensions, wrapping at the edges, held moves repeat; on the last
  row a wide key covers its columns and going up returns to the column
  left. A presses the key, B erases, X types a space, Y switches the case,
  Start or Done send Enter and close it, Select closes it. Drawn with a
  5x7 font at 3x (the wide keys' labels 2x) into the 640x480 frame, which
  the screen only scales. Klaas's one-row strip, made a grid.
- `config.rs`: `controls.ini` and the raw presets.

`packaging/portmaster/` holds the PortMaster port (`atlantisnative`, laid
out as in PortsMaster/PortMaster-New: launcher, `port.json`,
`gameinfo.xml`, README, the project's icon as cover and screenshot, the
game's own files in `atlantisnative/gamedata/`) and `build.sh`, which
cross-compiles for 64-bit ARM Linux with glibc 2.31 (cargo-zigbuild)
and adds the licences; its zip is laid out as PortMaster-New's
`build_release.py` lays out a port's (the launcher at the root;
`port.json`, `gameinfo.xml`, the screenshot and the README as
`atlantisnative.md` inside `atlantisnative/`). SDL2 is never bundled: the
device's is used. The workflow's `portmaster` job runs it on GitHub's
64-bit ARM runner (zig and cargo-zigbuild from PyPI, the runner's
libSDL2 to link against, a check that no symbol needs a glibc newer than
2.31) and publishes the zip as `atlantis-native-portmaster.zip` on the
nightly and the numbered releases (and the `portmaster` itch.io channel
of a numbered one). 32-bit ARM (armhf) is not built: the devices
PortMaster serves today are 64-bit.

Atlantis II is not in this front end yet: its window code
(`crates/atlantis-app/src/a2.rs`: the game clock held in menus, the
picture composition and scaling, its options menu, the mouse lock and the
3D scenes' cost on a handheld) would need porting to SDL first.

### The web build

`web/build.sh` builds it (`atlantis-native-web.zip` on the nightly
release holds the result); serve the folder over HTTP (for example
`python3 -m http.server -d web 8000`), the page asks for the game folder. The engine
reads the player's files through an asynchronous loader that fetches each
archive member before it is read, so the browser runs the same game as the
desktop. The Chinese and Japanese subtitle fonts (about 0.5 MB and
0.25 MB) are not built into the web program as they are into the desktop
one: `web/build.sh` copies them into `web/fonts`, and the page fetches the
one a Chinese release or the Japanese DVD needs once the release is known,
before the game starts, unless the picked folder holds the player's own
`mingliu.ttc`, `simsun.ttc` or `msgothic.ttc` (its first bytes those of a
font), which the engine draws with; the other releases never load them. A browser grants
the pointer capture only on a click: until then the view turns with the
pointer's own motion. The browser asks for one redraw per screen refresh
(`requestAnimationFrame`: 60, 120 or 144 a second, 30 under a power
saver); each runs the engine steps of 1/60 s due since the last, each at
the time it was due (`web_pace::steps_due`: due within 4 ms, at most four
a redraw, a longer backlog dropped as the desktop's gate drops it), so
that the frame-counted rules (the turns, the bar's slide, F5..F8) keep
the desktop's pace whatever the screen. The game is held and silent while
the page is hidden (`document.hidden` at winit's `Occluded`; the sound
output also checks it), its clock stopped; another pause of the redraws
over 250 ms is not game time; the keys held are let go when the page
loses the focus (the browser sends their release to no one). Sound starts
on the first click or key (a browser allows sound only after one); until
then the mixer is played out silently at the game's clock, so that a
line's voice ends on time and the sounds started before are not heard
all at once at the first click. Under the pointer lock the motion is
asked for unaccelerated (`requestPointerLock({unadjustedMovement:
true})`, Chromium; asked for again without the option where it is
refused), and winit's motion is brought back to the page's
`movementX/Y` in every browser (`web_pace::motion_scale`: winit
multiplies Firefox's and Safari's by `devicePixelRatio`, not
Chromium's); Atlantis II and III take the same motion. For Cryo's DVD
(the drive or a copy of a side picked), `start` refuses a DVD of several
languages with their list (`LANGUAGES:`), the page asks which one and
calls `start` again with its folder, and the picked files are mapped as
`DvdFiles` maps them (the side's shared folders, the language's own).

In the browser the graphics card does the HD mode's heavy work, with the
engine's own integer arithmetic so that the picture is the same, pixel
for pixel:

- The HD view: a fragment shader runs `Warp::render_tiles`'s tile
  interpolation and the bilinear samplers on an integer copy of the
  prepared panorama, sent whole for a new panorama and by its changed
  tiles otherwise (`PanoramaPrep::take_changes`). Where the engine needs
  the view's pixels (a dialog's head is composed over it, the widescreen
  video sides) it draws them on the processor on demand.
- The composition: `HdCompositor::gpu_plan` prepares a frame as `compose`
  does (the text uncovered, the scale maps, the xBR art brought up to date
  and its changed blocks); a shader runs `compose`'s loop per output pixel
  with the maps sent as integer tables, the layer being the card's view or
  the engine's pixels. The sharp text is still rasterised by the
  processor, into a premultiplied overlay over the rows it uses. A video's
  widescreen sides are composed by the processor.
- The presentation: the composed frame, at most 1280x960 pixels (no
  taller than the HD view), is enlarged to the canvas by the card.

`localStorage["atlantis-native/gpu-view"]`: `off` keeps all of it on the
processor; `check` reads the card's view and composition back and logs
how many pixels differ from the processor's (0 in every test so far).

#### Atlantis II in the browser

The page's `start` decides which game the picked files hold from their
paths alone (`crates/atlantis-app/src/web_layout.rs`, tested natively and
in WebAssembly): Atlantis II's installed folder is the shallowest one
holding `atlantis2.exe`, or `Game.exe` beside `wam` and `scenar`; its
disc candidates are the folders holding a `datas_a2` folder and the CD
images (`web_layout::is_image`: `.iso`, `.bin`, `.img`, `.mdf`, `.nrg`)
among the installed folder, the folders directly inside it, the picked
folder and the folders directly inside that (the desktop's
`disc_candidates`, in its order: a folder's copy, then its images in name
order; GOG.com's installation is its own four discs). A folder of both
games answers `GAMES:` and the page asks, as for the DVD's languages.
The four discs are required at once: the desktop's CD page looks in its
folders again for a disc asked for, the browser cannot be given one.

The CD images are read by the desktop's reader
(`atlantis_data::disc_image`: the layouts, ISO 9660 and Joliet, the
disc markers then decide which disc an image is, as on the desktop),
over the picked file: `DiscImage::from_bytes` takes an `ImageBytes`
(the desktop's is its file; the browser's `web::PickedImage` reads the
parts the reader asks for at once, as `PickedDir` does, never the whole
image: opening one reads its volume descriptors and its directories, a
few KB). A raw image (2352-byte sectors) is read by spans of sectors,
1024 at most a read, the 2048 user bytes of each taken from it, so that
a part costs one request whatever the layout; a part read ahead
(`FileSource::read_ahead`, a cinematic read by parts) is passed on as
the span of the image the read then asks for, which `PickedDir`'s
background reads serve (`read_ahead_part`). Atlantis III's French CD
takes its candidates the same way (`web_layout::a3_discs`: the entries
of the installed folder in name order, a copy or an image, the other
folders' entries after them; then the picked folder's), and the first
game the images of the shallowest folder holding some
(`web_layout::image_folders`; picked as files with the page's second
picker, they are at the top), when the picked files hold no
`atlantis.exe`: its CDs' images (a `DiscSet`), or Cryo's DVD's sides,
the language asked for as from the copies (`LANGUAGES:`; `DvdFiles` over
the images). The program and the first MiB of each archive (its directory,
which `BigArchive::mount` reads entry by entry: two requests an entry,
minutes in all) are fetched first and kept, as from the copies. Its engine awaits its loader before a scene's reads, as
with the copies (`WebLoader`): `ImageLoader` asks the image reader for
the parts of the images that hold the members (`read_ahead`, collected
rather than started) and fetches them in the background
(`Blob.arrayBuffer`), the engine's reads then served from them; what
was not fetched is read at once. Images of Atlantis II's or III's discs
picked without the installed game are told so (`A2_DISCS_ONLY`,
`A3_DISCS_ONLY`). Tested: the reader over a source that records its
reads (`disc_image`'s `reads_by_parts_give_the_same_bytes`: every layout,
parts of 1 byte to 512 KB give the whole file's bytes, a part read ahead
is the span then read, a raw read never over a batch), the layouts with
images (`web_layout`'s tests), and the players' images on disk read as
the browser reads them (`web_layout::tests::on_disk`: Atlantis II's
French, Polish, German, Spanish, Swedish, Czech and North American CDs with
`ATLANTIS2_DATA[_PL|_DE|_ES|_SV|_CS|_US]` / `ATLANTIS2_DISCS[_PL|_DE|_ES|_SV|_CS|_US]`
and the Taiwanese release's two installs with `ATLANTIS2_DATA_ZH`,
`ATLANTIS2_DATA_ZH_EN` / `ATLANTIS2_DISCS_ZH` (the disc 1 in each one's
language taken), a cinematic of disc 1 by parts of 512 KB as
the desktop's whole read; Atlantis III's French CD with
`ATLANTIS3_CD_FR` / `ATLANTIS3_DISCS_FR`, disc 2 for a new game; the
first game's ISO, raw `.bin`, `.mdf` and Nero images with the
`ATLANTIS_ISO_*` / `ATLANTIS_BIN_*` / `ATLANTIS_MDF_ES` /
`ATLANTIS_NRG_IT` folders, the edition the desktop's, and the DVD's
sides with `ATLANTIS_DVD_A` / `ATLANTIS_DVD_B`).

Atlantis II's engine reads a file when it needs it and waits for it, as
the original does (138 places, the `FileSource` of `A2Files`), where the
first game's engine is a task that awaits its loader. A page reads a
picked file only asynchronously, but for one synchronous way: an
`XMLHttpRequest` of a `blob:` URL of the slice (`File.slice`), with
`overrideMimeType("text/plain; charset=x-user-defined")` (a synchronous
request of the page's thread may not ask for an array buffer); an inline
function copies the text's low bytes straight into the engine's buffer
(`web.rs`, `PickedDir`, by parts of 8 MB; a read over 50 ms is logged).
The engine reads only the files and the parts it asks for, as on the
desktop, which reads its videos and sounds whole when they start: a
request costs about 1.5 ms, then about 12 ms a MB (Edge; a 4 MB intro
53 ms, a 39 MB cinematic about half a second). So the web build reads
the cinematics of Atlantis II and III by parts
(`atlantis2_engine::film_file`, on in WebAssembly only): the decoder
reads its file through `atlantis_codecs::HnmBytes`, the whole file
(the desktop, unchanged) or `HnmParts`, which reads 512 KB at a time as
the superchunks are reached and lets the bytes before go; each read
announces the next part (`FileSource::read_ahead`, passed on by the
CD's `CdSource` and Atlantis III's page source), which `PickedDir`
reads in the background (`Blob.arrayBuffer`, four parts kept) and
serves when the decoder asks for it. Measured in headless Edge, two
runs each, from the new game's click for 10 to 14 s (`PerformanceObserver`
long tasks, the longest gap between redraws, and the sound output's late
buffers, `underruns` in `atlantis2_state` / `atlantis3_state`), GOG.com's
folders: the opening film of Atlantis II (`cine069.hnm`, 16.9 MB) was
read in 200 ms, a 217 ms task as it started; the first film of Atlantis
III's new game (`cine093.hnm`, 16.6 MB) in 199 ms, a 216 to 236 ms
task. Read by parts, no task over 50 ms is left at either start (the
first part, read at once, takes about 7 ms) and every later part of
Atlantis II's film was at hand when the decoder reached it; the late
sound buffers went from 11-12 to 5 (Atlantis II) and from 21-25 to 13
(Atlantis III). What is left is the click's own work (Atlantis II's new
game 147 to 158 ms; Atlantis III's 336 to 369 ms, of which 134 ms read
the Hoggar's music, `Muzik04.apc`, 10.7 MB, still read whole). The decoded frames, sound and times are
the same either way (`atlantis-codecs`
`files_read_by_parts_decode_as_whole`: one file in twenty of Atlantis
II's four discs by parts of 64 KB, three dialog videos with `AL` masks
by parts of 1 and 1000 bytes; `atlantis3-engine`
`a_cinematic_read_by_parts_plays_as_read_whole`: the intro and the 34 MB
`cine001.hnm`, 16 and 32 bits). The other ways were
weighed: `FileReaderSync` exists only in a worker (the engine, WebGL and
the sound would move there); `SharedArrayBuffer` with `Atomics.wait`
needs a cross-origin isolated page, which GitHub Pages cannot serve.

The engine keeps its saves, `atlant2.cfg` and its music copies in a
store (`crates/atlantis2-engine/src/store.rs`: `Engine::set_store`; on
the desktop `set_data_dir` puts the data folder's `DirFiles` there, the
same files as before), the browser's `localStorage` under
`atlantis-native/atlantis2/` (`WebStore`, one key per file as for the
first game, in base64), `settings.ini` too. A save is its `ZapFile` (the
first one in Tibet 632 bytes, 844 characters in the storage; 1 to 2 KB
further on), so the 5 MB or so a browser gives a site's `localStorage`
(5.24 million characters in Edge) hold thousands; a write the browser
refuses (a full storage) is logged, as the original logs a save it
cannot write, and shown at the top of the page (`show_notice`). The
window of the desktop (`a2.rs`) runs in the browser with its web side in
`a2_web.rs`: the canvas fitted to the page as the first game's
(`web::fit_canvas`), at each of the browser's redraws the passes due
since the last, each at its due time (4 ms early allowed, at most four a
redraw: `web_pace::steps_due`, the first game's rule), so that a screen
below 60 Hz keeps the game's pace, the game held while
the page is hidden (another tab, the browser minimised:
`document.hidden` at winit's `Occluded`) as the desktop holds it without
the focus, its clock stopped and its sound silent (the browser's sound
output goes on when the redraws stop), any other pause of the redraws
over 250 ms not counted as game time, `atlant2.cfg` written when it
changed (checked every two seconds: a page has no exit), the game's quit
back to the page's start. The pointer lock is asked for on a click only
(a gesture) or as the game leaves one of its menus (granted without a
click where the page let the lock go itself or a click has just been
made; refused, the next click only takes it back, with the interface
conveniences on), its loss is seen from `document.pointerLockElement` (the
next click then only takes it back), and a request not granted within
600 ms is a refusal: clicks then act at once and the arrow keys turn the
view. The sound starts on the first click or key; until then the voices
are played out at the game's pace without a device, as the desktop does
without one.

In the HD mode the graphics card draws the view (`gl_cube.rs`, the
engine's `CubeRenderer`): a shader of `HdPanorama::render` for one pixel
on the prepared atlas, sent whole or by its changed tiles. The card
computes the ray in single precision where the engine uses double, so a
coordinate may fall on the other side of a 64th of a texel: with
`gpu-view` = `check`, 300 to 1700 pixels of 691200 differ, by 1 to 3
levels. A head line's picture is composed there too
(`CubeRenderer::compose_dialog`): `atlantis_engine::hd::compose_dialog`
is split into its plan (`dialog_plan`: the character's pixels, the head's
footprint, the widescreen shift, the overlay) and its loop
(`compose_dialog_plan`), which a shader runs with the engine's integer
arithmetic over the card's view (0 pixels differ in the check). The
picture is then composed by the first game's `compose_on_card`, Atlantis
II's own sharp texts drawn into its overlay; while the options menu is
open the processor composes it (its texts over the game's). The web
spider's creatures are drawn by the engine over its own view.

Frame times (headless Edge, i7-9700K and Radeon RX 6700 XT, the page
1600 x 1200, the frame 960 x 720 in HD; each pass and its presentation,
in ms, mean (95th percentile)):

| Frame | Original graphics | HD, all on the processor | HD now |
|---|---|---|---|
| Tibet's view 2 turning (arrow key) | 1.5 (1.6) | 23.6 (25.6) | 3.8 (4.4) |
| the shaman's greeting (dialog 360, his 3D head) | 4.4 (5.9) | 18.5 (38.2) | 11.1 (16.3) |

In widescreen (1920 x 1080) the turn takes 3.8 ms and the dialog 11.5.
The steps: the view on the card (23.6 to 7.4 ms), large buffers compared
by 64-bit words, `same_pixels` (WebAssembly's `memcmp` is a byte loop,
7.4 to 5.4), the composition on the card (5.4 to 3.8); in the dialog,
the character's pixels decided once per 640 x 480 pixel (18.5 to 17.1),
then the dialog's picture on the card (11.1). What is left in a dialog
frame is the head's two rasterisations (640 x 480 and HD), the
original's cube and the faces' preparation. In headless Firefox (which
composites the page in software) the original graphics take 2.8 ms
(view) and 7.0 ms (dialog); in HD its presentation is that compositor's
(24 ms), so HD in Firefox with a graphics card has not been measured.
Safari has not been run. Atlantis III and Atlantis Evolution were run
end to end in headless Firefox too (WebDriver BiDi, the files set one
by one; atlantis-re's `ffdrive.py` with the page's `atlantis3` /
`atlantis4` testing aids): GOG.com's Atlantis III and the French CD
(the start page, a new game's film, the Hoggar's first view, from disc
2 for the CD, a save through the game's menu, the page loaded again and
the save continued), GOG.com's Atlantis Evolution (the start page, the
intro film and its skip button, the boat's first view, the autosave
`save.xml` in the storage, the page loaded again and *Continue*) and
the 2004 CD's program (its logos, the start page, a new game's film,
the cabin's first view, a save and its load); none showed a
difference from Edge.

A pass is due every 16.7 ms (60 a second). Headless Chrome measures the
same (original graphics 1.5 and 4.5 ms, HD 3.8 and 11.7 ms). With the
processor slowed down by the DevTools protocol
(`Emulation.setCPUThrottlingRate`, from the turn's measure on; the
page's own work slowed too), standing for an ordinary or an old PC:

| Frame | Slowed 2x, original | Slowed 2x, HD | Slowed 4x, original | Slowed 4x, HD |
|---|---|---|---|---|
| Tibet's view 2 turning | 4.3 (4.8) | 8.7 (10.6) | 8.8 (13.9) | 19.1 (27.8) |
| the shaman's greeting | 10.5 (14.6) | 25.6 (36.1) | 24.7 (37.3) | 74.5 (113.2) |

So the original graphics keep the full pace on a processor half as fast
as the i7-9700K, and the turn in HD too; the HD dialog does not (about
40 passes a second there: the game, whose 15 Hz task counts the passes,
then runs slower), nor, on a processor four times slower, the original
dialog. The HD dialog's frame is spread over the faces' preparation
(`PanoramaPrep::update`), the original's cube, the head's two
rasterisations and the presentation; no single part of it dominates.

The end-to-end runs drive a headless Edge through the DevTools protocol
(the folder picked with `DOM.setFileInputFiles`; Firefox through
WebDriver BiDi, which sets files one by one: `start` then takes their
paths, `window.atlantisTestOpen`): from the start-up intro (a double
click) through the player menu, a new game and its film, Tibet's view 2
and the first click (chapter 75), the walk to view 7 and the shaman's
greeting, on GOG.com's installation, the French CD's installed folder
with copies of its four CDs, and the same patched to 1.01; a save
through the menus, the page loaded again and the save continued, then
the storage filled up: the save refused and the page's notice; the page
hidden for 3 s in the dialog (`document.hidden` and `visibilitychange`
as a browser sends them: the game's clock and the line stood still, and
went on once it was shown); the options menu, HD and widescreen. The
testing aids are `atlantis2_state` (the game's state, the menu page's
buttons, the game's clock and the frame times, as JSON) and
`atlantis2_test` (`aim <view>` turns the view onto the move zone to that
view; the click is the runner's own).

Comments cite addresses in the original `atlantis.exe` (`FUN_0042844c`,
`0x00496570`, ...) so that each behaviour can be traced to the original code.

## Atlantis II (in progress)

A folder holding `atlantis2.exe` (or GOG.com's installation, with its
`Game.exe`) opens Atlantis II (`crates/atlantis-app/src/a2.rs`):
the player menu comes first, as in the original (five symbols: a symbol
continues that player's newest save, or starts a new game). As the
original's start-up (@ 0x0049d680, last two calls), the player page is
built first and the intro videos then take the screen over it
(`Engine::start_intro`, @ 0x0049d9c0): `intro%02d.hnm` from 00, each with
its `intro%02d.apc` on voice 2 at the effects volume, the next one started
when one ends (@ 0x0040c0ee), until a file the current disc does not have;
then the video loop gives the screen back to the loop type it started
from (@ 0x00616890), the menu, whose frame draws the player page. So disc
1 plays two videos and the other discs one (the same as disc 1's second);
no music plays, no cursor is drawn. A left click ends the current video
at the next tick and the next one starts; a double click ends them all,
since the video end clears the click flag but not the double click's
(@ 0x0040c0c7); Escape does nothing in the video loop. They play at every
start: nothing records that they were seen. `--no-intro` skips them;
`--intro` plays them in a headless run (which otherwise starts a new game
at once) or with `--menu player`. A new game
runs the chapter scripts as the original's start-up and menu do:
chapter 0's `/INIT` sets the world, the
place and Tibet's first view (`tibet.wam` view 2 at yaw −90°, pitch 0),
plays the opening film with its sound track and then starts the music;
the mouse or the arrow keys turn the view within the script's limits
(pitch ±70° by default, yaw free), the place animations play, the cursor
at the screen centre tells what is under it, a left click on a move zone
walks to the next view as the original does (the turn, the transition
video, the arrival), and the scans of the warp frame run the scripts: the
first click sends the game to chapter 75, the first arrival in view 7
plays the shaman's greeting (dialog 360) and the section goes on after
it. A left click ends a film and goes to a dialog's next line (at the
dialog's next tick); Escape ends a dialog at once, and a click no tick
has taken yet is then the next panorama frame's, a click on the world,
as the original's one click flag (@ 0x006569c9) leaves it; in the
panorama Escape opens the main menu (options, volumes,
load and save, quit; below); the right button opens and closes the bag
bar; a left click on a character with subjects opens the menu of the
subjects to ask him about (below). The mandalas are laid in the shaman's
hut (below). Ireland's boat laid there leaves for Ireland (world 1,
below), which plays to its end with its four puzzles (Brigid's cross,
the skull, the ogham stones and the blackbird songs, below) and sends the
game back to Tibet with Ireland's mandala. China's boat leaves for China
(world 3, below), which plays to its end with its puzzles (the
figurines, the chest, the incense, the five wheels, the pearl and the
dragon, the turtle ring and the labyrinth's souls, below) and sends the
game back to Tibet with China's mandala (the lantern), or at once by its
gong. Yucatán's boat leaves for Yucatán (world 2, below), which plays
with its counting grids and sends the game back to Tibet by its brazier;
the priestess's yes leads into Xibalba (world 6, below), whose three
puzzles (the star map, the canoe, the spider's web) are played, and the
soul it gives ends Yucatán with its mandala. Each world's ball (the
shaman's) leads to the space-travel hub and back (below). The six
mandalas laid, the crystal laid in the hut leads to Shamballa and
Atlantis (world 4, below), which play to their end with the fireflies
(the six lit in the order the mandalas were laid) and the octopus fight;
the octopus's death sends the game back to Tibet, and the
crystal laid again to the hub's last view, the films, the credits and the
end of the game.
`--headless <folder> [frames] --screenshot
<file.png>` plays a new game for that many passes (59.94 a second) and saves the
screen;
`--view <id>[,<yaw>,<pitch>]` starts in another view, `--dialog <n>`
plays a dialog at once and `--menu <page>` shows a menu page (`player`,
`main`, `options`, `sound`, `load`, `credits`; testing aids, which go
through the new game's music copy page when the data folder holds no copy
yet, then end the opening film first),
e.g. `--view 7,-164.394,14.96 --dialog 360`; `--take <object>[,...]` puts
objects in the bag and `--hold <object>` one in the hand (by their
`defnames.con` names, through the scripts' `sacados` and `objetenmain`),
`--bag` opens the bar, `--pointer <x>,<y>` places the mouse pointer and
`--talk` clicks the character under the centre (e.g. `--view 7,70,5
--talk --pointer 475,329`: the shaman's menu, the pointer on a subject);
`--command <commands>` runs script commands before the view entry (e.g.
`--command "(monde=1)(changewam=bigile1.wam)(vue=1)(chapter=3)"`: Ireland,
`--command "(monde=3)(changewam=chine.wam)(vue=10)"`: China,
`--command "(monde=2)(changewam=yucatan.wam)(vue=10)"`: Yucatán,
`--command "(monde=6)(changewam=xibalba.wam)(vue=122)(chapter=39)"`:
Xibalba's statues); `--seed <n>` gives the C runtime's `rand` the
start-up seed n instead of the clock (the same draws on every run); `--hd`,
`--widescreen` and `--size <w>x<h>` give the HD mode at that window size,
and a headless run's screenshot is then the window's picture at that size
(and its HD timings are printed). `Engine::new_game` keeps the
start without the scripts (the view `/INIT` names) for the tests against
the original's moves. The example `cargo run --release -p atlantis2-engine
--example tibet_tour <install> <discs> <out>` writes pictures of three
views with their animations and a recorded walk from the first view to
view 4; `--example menu_png <data folder> <prefix>` draws the menu pages
after a short game with three saves; `--example ireland_tour <install>
<discs> <out>` lays Ireland's boat and draws the trip (the departure
film, the arrival's dialog, Liam and his subject menu, a transition
with its sprites, the cross's view, the cross laid on its place, the
goddess, the way back to Tibet) into `ireland-*.png`; `--example
china_tour <install> <discs> <out>` lays China's boat and draws the trip
(the departure film, the arrival, the gardener master's menu and answer,
the turtle room and its picture, the miniature garden and its map, a
move's zoom, chapter 59's door, the labyrinth and a demon's special
event, the gong's way back to Tibet) into `china-*.png`; `--example
yucatan_tour <install> <discs> <out>` lays Yucatán's boat and draws the
trip (the departure film, the arrival, the king's hall turned by
`AngleWarpXNow`, a character's menu, the priestess, the pyramid's first
grid with marbles laid, the Tezcatlipoca statue's menu, the brazier's way
back) into `yucatan-*.png`.

- **Builds:** `atlantis2.exe` of the French CD (1.00, version 3.15, 1999,
  2199552 bytes, PE timestamp 0x38030926), the official 1.01 patch's
  `atlantis2.exe` (version 3.18, 2183168 bytes, PE timestamp 0x38328ed1,
  one file for the French and the English releases) and GOG.com's
  `Game.exe` (the 1.01 executable with 18 byte patches of GOG's),
  and the North American CD's `atlantis2.exe` (*Beyond Atlantis*,
  DreamCatcher, version 3.18, 2199552 bytes, PE timestamp 0x38eb4fb3),
  recognised by size and timestamp and confirmed by MD5
  (`crates/atlantis2-data/src/exe.rs`). The North American build is 1.01's
  code relinked (`Release::V101`), its listener table at its own address;
  its additions are reached by no English `Font.txt` (`[Language]`: a
  Japanese line break, intros for four other languages), and one change
  shows: a film's dialog is drawn inside the film frame, before the 800 x
  600 enlargement (`Build::film_subtitles_blitted`, `fix_film_subtitles`).
  Its data is GOG's English but for `Menu.txt` line 72, a line of the
  credits, the disc-request sprites, the intro (`intro00` a silent logo
  with no `.apc`, the two films as `intro01` and `intro02`, the latter
  re-encoded without the *Atlantis II* title, the same sound),
  `chine.wam` without its ambient `ronfle` (no script names it), and seven
  `pz_araig` models whose materials and textures have no accents. GOG's build manifests show one
  `Game.exe` for its English, French, German and Spanish installations
  (in the language-independent depot of its build "1.0 w10 hotfix",
  2022-07-13); its two older builds ("1.0", 2018, and "1.0 w10",
  2022-06) each have another `Game.exe` (MD5s
  `f8340e5a011fd2207c5bb78b4c2a9636`, `8c24ad437d9e994f657ad7751b626718`),
  compared byte for byte with the current one: "1.0 w10" keeps the two
  `WM_FONTCHANGE` broadcasts the hotfix removes, and "1.0" is 1.01 with
  five of GOG's patches only (fixed drives as the CD and its empty root,
  the two free-space tests, the CD page closing at once). The port
  models none of the patches they lack, so all three play alike
  (`tests/gog_languages.rs` checks the bytes). The Italian *Atlantis
  Collection*'s `Game.exe` (`4534c355a9be896c3507b475e4b5a570`, the same
  size and timestamp) is GOG's 2018 file but for one byte, @ 0x004054c7:
  `cmp eax,5` (the drive scan keeps CD drives, as 1.01), where GOG has 3
  (fixed drives). It takes any CD drive for the empty root, so the original
  wants one to be present; the port looks for no drive, and models the same
  CD page as GOG's (`Build::gog`). Beside it `atlantis2.exe` is an AutoRun
  Architect 2.20 program (446464 bytes) whose `Launch\Settings.ini` starts
  `\Game.exe`; nothing reads that file but the launcher, and
  `exe::LAUNCHER_SIZES` passes over both launchers. Its data is GOG's English
  files but for `loc\`, the voices, the three film tracks below, a second
  name `HNM\intro02.hnm` of `INTRO01.HNM`, which the chain `intro%02d` plays
  (three films), and a `music\` holding only an empty `Muzik39.apc`: the
  folder the original's music copies need, a missing copy counting as an
  empty one (the load's open fails, then `CopyMusikToDrive`, @ 0x004771f0,
  0x00477856). The streams are in `DATAS_A2\APC\MUSIC\`, read as for GOG. Its
  `cine019/055/066` in `DATAS_A2\APC\`, the ones films read, match none of
  GOG's four languages' voices nor its own `APC\DIAL\CINE*`, which the
  original never reads; by ear the former sound Russian and the latter are
  Italian (`fix_film_language` plays the latter). The Polish CD's
  `atlantis2.exe` (4 CDs, 1999; `atlantis2-cd-pl-2183168`, 2183168 bytes,
  PE timestamp 0x3815d8ef, MD5 `f2b6f7bfa3c1952dceddfa1a662ebb84`) carries
  the French CD's version string 3.15 but is 1.01's code and link layout,
  built three weeks before the patch: `Release::V101`, none of GOG's
  patches, 1.01's listener table (atlantis2-re
  `binaries/atlantis2-cd-pl-2183168.md`). Its install (`data1.cab` of
  CD1) is the French CD's but for `atlantis2.exe` and `loc\` (Polish
  texts, GOG's `Atl_Font.ttf` and `Font.txt` heights, no
  `[CharacterSet]`); its discs are the French CD's but for the dubbed
  voices of `datas_a2\apc\dial\`, two film tracks and seven `pz_araig`
  files (the spider's textures renamed without accents and its models
  rewritten to them). Its texts are Windows-1250: the original passes them
  to `TextOutA` in fonts made in `DEFAULT_CHARSET`, so they are read in the
  system's code page, 1250 on the Polish Windows the edition was sold for.
  The port reads the code page from the language
  (`edition::Language::text_code_page`, `A2Files::text_code_page`):
  `SubtitleFont::load` looks each byte's glyph up in it, Windows-1250 for
  Polish and Czech, code page 950 for Traditional Chinese, Windows-1252
  for every other edition (`tests/pl_cd.rs`). The
  German CD's `atlantis2.exe` (4 CDs, 1999, the discs also in the
  compilation *Die Legende Atlantis I & II*, 2000;
  `atlantis2-cd-de-2432347`, 2432347 bytes, MD5
  `8550d510492f7f992a15a623bbefd322`) is the French CD's executable
  inside a copy protection wrapper: the same PE timestamp 0x38030926 and
  version string 3.15, `.rdata` and `.data` byte for byte the French
  CD's at the same addresses and file offsets, the wrapper's sections
  after them (atlantis2-re `binaries/atlantis2-cd-de-2432347.md`). The
  port tells it by its size and MD5, reads its tables through the section
  table as for any build, and never runs it: `Release::V100`, the French
  CD's listener table. Its install is the French CD's but for
  `atlantis2.exe` and `loc\` (German texts, Windows-1252, GOG's German but
  for `menu.txt`'s CD line, which names the language; the French CD's
  `Font.txt` and font); its discs are the French CD's but for the German
  voices (GOG's German, byte for byte) and the German tracks of films 19,
  55 and 66 in `datas_a2\apc\`, where the films read them, so
  `fix_film_language` finds nothing to change (`tests/de_cd.rs`,
  `tests/film_language.rs`). The Spanish CD's `atlantis2.exe` (4 CDs,
  1999, distributed by Friendware; `atlantis2-cd-es-2415963`, 2415963
  bytes, MD5 `881e461cc4d0f765cb2942bd826aba8d`) is the Polish CD's
  executable inside the same kind of wrapper: the same PE timestamp
  0x3815d8ef and version string 3.15, `.rdata` and `.data` byte for byte
  the Polish CD's at the same addresses and file offsets (atlantis2-re
  `binaries/atlantis2-cd-es-2415963.md`). Told by its size and MD5, never
  run: `Release::V101`, 1.01's listener table, no GOG patch. Its install
  is the French CD's but for `atlantis2.exe` and `loc\` (Spanish texts,
  Windows-1252, GOG's Spanish but for `Menu.txt`'s CD line, which names
  the language; the Polish CD's `Font.txt`, with 1.01's heights; the
  French CD's font); its discs are the Polish CD's layout (the spider's
  textures renamed without accents, a distributor's logo as
  `intro00.hnm` on disc 1 with no track, here Friendware's, GOG's
  `INTROESP.HNM`; the two intro films as `intro01` and `intro02`) with
  the Spanish voices (GOG's Spanish, byte for byte) and the Spanish
  tracks of films 19, 55 and 66 in `datas_a2\apc\` (`tests/es_cd.rs`).
  The Swedish CD's `atlantis2.exe` (*Legenden fortsätter…*, 4 CDs, 1999,
  IQ Media Nordic; `atlantis2-cd-sv-2183168`, 2183168 bytes, MD5
  `d879726ab178570b5ab5069be98f0570`) is the 1.01 patch's file but for
  the PE header's timestamp, 0x382834c1 (1999-11-09, eight days before
  1.01's 0x38328ed1): every other byte the same, version string 3.18, no
  copy protection (atlantis2-re `binaries/atlantis2-cd-sv-2183168.md`).
  `Release::V101`, 1.01's listener table, no GOG patch. Its install is
  the Polish CD's but for `atlantis2.exe` and `loc\` (Swedish texts,
  Windows-1252, the only known Swedish `Menu.txt`, which names the
  language; the Polish CD's `Font.txt` and font, which has `å ä ö`); its
  discs are the Polish CD's layout with the Swedish voices (no other
  edition's), the Swedish tracks of films 19, 55 and 66 in
  `datas_a2\apc\` and IQ Media's logo as `intro00.hnm` (60 frames, no
  track; GOG's `INTROSWE.HNM`, which GOG ships unused) (`tests/sv_cd.rs`).
  The Czech CD (Bohemia Interactive, 2000, 4 CDs; read from its 2002
  re-issue with the magazine *GAME4U Speciál 3*, raw Mode 2 `.bin`
  images) ships the North American CD's `atlantis2.exe` byte for byte
  (MD5 `0f634c4620680dfea6782645c79dc84c`) and that CD's installed files
  but `loc\`: so its build is `atlantis2-cd-us-2199552` and the edition is
  told by the data, the only known Czech `Menu.txt` naming the language
  (`Language::Czech`) and the pair (build, language) the edition's name
  (`edition::LANGUAGE_EDITIONS`: "Atlantis II, Czech CD (Bohemia Interactive, 2000)"). Its
  `Font.txt` says `[Language] CZE`, which none of the build's language
  branches tests (`jpn` for the line break; `dut`, `esp`, `ita`, `swe` for
  the intro), so it plays as the North American CD. Its texts are
  Windows-1250 (`š` 0x9a, `ž` 0x9e, `ť` 0x9d, `č` 0xe8, `ě` 0xec, `ř`
  0xf8, `ů` 0xf9...): the program makes its fonts in `DEFAULT_CHARSET`, so
  they are read in the system's code page, the one of the Czech Windows
  it was sold for, as for the Polish CD; the font (GOG's `Atl_Font.ttf`)
  has every Czech letter. Its discs hold the Czech voices (no other
  edition's), the Czech tracks of films 19, 55 and 66 in `datas_a2\apc\`
  and Bohemia Interactive's logo as `intro00.hnm` (90 frames, no track)
  (`tests/cs_cd.rs`). The Taiwanese release (亞特蘭提斯2, Interwise, 2000,
  4 CDs) has two disc 1s, each with its InstallShield installer
  (`setup.lid` `0404` and `0009`), and discs 2 to 4 shared, the North
  American CD's files; the voices and film tracks are English on every
  disc. The Traditional Chinese disc 1 installs the 1.01 patch's
  `atlantis2.exe` byte for byte (MD5 `255310e7d6bd7f823f680e2bd3be8b7f`)
  with the Polish CD's files but `loc\` and `scenar\chapi083.con`; the
  English one installs the Polish CD's program (MD5
  `f2b6f7bfa3c1952dceddfa1a662ebb84`) with GOG's English texts (its
  `Menu.txt` asks for "any Atlantis 2 CD") and the French CD's font. Both
  are told by their `Menu.txt` (`Language::TraditionalChinese`,
  `Language::English`) and named by `LANGUAGE_EDITIONS` ("Atlantis II,
  Taiwanese CD, Traditional Chinese (Interwise, 2000)", "Atlantis II,
  Taiwanese CD, English (Interwise, 2000)"). Of two images of one disc,
  `A2Files` keeps the one whose `setup.lid` names the installed language
  (`installer_language`, a port addition: the original reads the disc in
  the drive). The
  Chinese texts are Big5 with `[CharacterSet] MBCS` and
  `[PartitionCode] 0x20,0xA148,0xA141,0xA143,0xA149` (comma-separated,
  which 1.01's parser reads as five codes: the space, `？`, `，`, `。`,
  `！`). Their `Font.txt` names the face of the shipped `atl_font.ttf`,
  "HG-Gothic-M Medium", a Japanese font (code pages Latin 1 and JIS, 94
  of the texts' 1350 ideographs missing); the fonts are made in
  `DEFAULT_CHARSET`, which a Traditional Chinese Windows takes for Big5,
  so GDI's mapper answers with the system's Big5 face, `VARIABLE_PITCH`
  asked: PMingLiU (inferred, as for the first game's Chinese CDs).
  `SubtitleFont::load` then draws with `system_cjk_face`: the player's
  `mingliu.ttc` beside the game's files (its PMingLiU face), else the
  bundled Noto Serif TC (cut to both games' Chinese characters); `Height`
  pixels per em in a cell of `Height` (MingLiU's em is its cell), lines
  `Height` + 1 apart, each lead byte read with the next as one character
  in the measure and the drawing; code page 950's user-defined pairs (four
  Windows-1252 apostrophes before a letter in `Credits.txt`) have no
  glyph. The line breaking is 1.01's MBCS path, checked against the
  original under emulation with a model of MingLiU's widths
  (`golden/subtitles_101_zh.txt`: all 1214 lines; a row may end one
  ideograph past W − 20 when that one is a break, 40 rows touch the
  screen's edge so). The disc's `intro00.hnm` is Interwise's logo (90
  frames, no track) before the European `intro01` and `intro02`; the
  English disc 1 holds those two films alone, as `intro00` and `intro01`
  (`tests/zh_cd.rs`). The languages differ only in data: `loc\` (texts,
  `Font.txt`), the voices of `datas_a2\apc\dial\` and the manual; the
  language shown with the edition ("Atlantis II, GOG.com, German (patch
  1.01)") is told by the MD5 of `loc\Menu.txt`
  (`crates/atlantis2-data/src/edition.rs`). The four languages were
  played (`tests/gog_languages.rs`): every subtitle as the 1.01
  executable lays it out, every letter (French `œ`, German `ß`, Spanish
  `ñ ¿ ¡`...) a glyph of the one font, the same 1199 of 1214 voices in
  each. Films 19, 55 and 66 read their track from `datas_a2\apc\`
  (`cine%03d.apc` → the sounds' folder, @ 0x0047a5c0 → 0x00402760 in
  `Game.exe`), where GOG put the English tracks: every language plays
  them in English in the original, and here with `fix_film_language` off
  (each language's own track lies unused in `apc\dial\`; the fix plays it:
  every track is 22050 Hz stereo of the same length, its music at the same
  samples as the English track's, only the voice passages differing; in
  Spanish film 55 is the one mixed differently, its whole sound at twice the
  level). GOG's folder holds an
  `atlantis2.exe` too, a 20,992-byte splash-screen launcher: the
  executable is the first of `atlantis2.exe` and `Game.exe` that is a
  known build. 1.01 moved most of the code and data; the one table the
  port reads from the executable, the place sounds' listener table
  (@ 0x005dd2c0 in 1.00), is read at each build's own address (0xf60
  lower in 1.01, the same 5780 bytes). What 1.01 changes that a player
  sees, reproduced when a 1.01 executable is found (GOG's or a CD
  installation patched to 1.01), the CD's 1.00 keeping its own behaviour:
  - `loc\Font.txt`'s new `[CharacterSet]` section (`SBCS` / `MBCS`):
    only with `MBCS` is a byte with the high bit set a lead byte, so with
    the French files (no such section) an accented letter is a character
    of its own and the space after it a break; 1.00 always glues it to
    the next character;
  - a font's `Height` is a cell height (`CreateFontA(+Height)`, no longer
    −MulDiv(Height, 96, 72)): GDI takes the largest size whose `VDMX`
    height fits (GOG's `Font.txt` asks 22 for the dialogs: 15 pixels per
    em, a 21-pixel cell; 16 for the popups: 11 pixels per em; the CD's 12
    and 10, below the font's smallest `VDMX` cell, give 7 pixels per em
    in a cell of the height asked: subtitle lines 13 pixels apart). These
    sizes are Windows' own, measured on Windows 11 and Windows 98 SE
    with `GetTextMetricsA` at every height from 2 to 40; Windows 98
    differs only below the smallest `VDMX` cell (a 9-pixel cell whatever
    the height), and the port follows Windows 11, where the GOG edition
    runs;
  - the subtitles' and the credits' lines are `GetTextMetricsA`'s
    `tmHeight` + 1 apart (22 pixels with GOG's files), no longer
    `Height`;
  - a font file that is missing is replaced by a system font (1.01 logs
    it; 1.00's `AddFontResourceA` fails and GDI substitutes a face the
    same way): here the port's Liberation Sans;
  - Alt+Enter, which switches 1.00 between full screen and window (the
    main Enter while the left Alt is down: the key table's modifier slot
    is `DIK_LMENU` once DirectInput runs), does nothing (F11 is the
    port's own key, with both).

  GOG's own patches change how the program talks to Windows (its install
  folder taken for the CD, no free-space check before the music copy, no
  `WM_FONTCHANGE` broadcast, DirectInput re-acquired on any error,
  `WM_ACTIVATE` for the window's activation), which the port has no use
  for, and three things a player could see: the fonts are drawn without
  antialiasing (`NONANTIALIASED_QUALITY`), as the port draws them with
  every build; a video ends at its frame count only, as the port's do;
  and the CD page, should it open, closes at the first 15 Hz tick without
  looking for the disc, the current disc unchanged, which the port does
  with GOG's executable. The subtitles of 1.01 are checked against its
  own subtitle function run under emulation on the CD's and on GOG's
  files (`golden/subtitles_101_cd.txt`, `golden/subtitles_101_gog.txt`,
  `tests/dialogs.rs`), with the font sizes and widths measured on
  Windows 11 as the harness's GDI.
- **Files:** the install folder holds the places, scripts, texts and
  sprite banks; everything under `datas_a2\` comes from the current CD.
  The discs (images or copies) are found in the game folder, in the
  folders directly inside it and in each `--discs <folder>`, and told apart
  by the original's marker files (`datas_a2\spf\sphex.spr`, `cerceris`,
  `bousier`, `mante`). The current disc follows the `MONDE` rule (worlds
  1..4 on discs 1..4, 6 on disc 4, Tibet on the disc of the first drive
  holding one); Native plays as one drive whose disc is changed when the
  game asks, so Tibet keeps the disc already in. Six files differ between
  the discs, so a file is read from the current disc first
  (`crates/atlantis2-data/src/files.rs`). Other files missing from the
  current disc come from another one, except the sounds of
  `datas_a2\apc\`, read from the current disc only as the original
  reads them: film 44 (chapter 27, disc 4) has its track on disc 2 only
  and plays silent, as in the original; film 62 on the way back from
  Shamballa (chapter 78, `monde=5` with disc 4 in) plays its track from
  disc 4. The discs' long names are
  in their Joliet trees, which the disc-image reader now reads. GOG's
  installation holds every disc in one `DATAS_A2` folder of its install
  folder, with the four discs' markers: a folder (or image) holding all
  four counts as each of the discs 1 to 4, so no disc is ever asked for
  and the music is copied from it as from the disc of the world (the
  original would take it for disc 4 alone; GOG's executable is patched to
  use it for every disc). Its data is the European DVD's: upper-case
  folder names (no matter, the lookup ignores case), one copy of each of
  the six files that differ between the discs, 8.3 copies beside the long
  names, and the ten file names with accents of the discs only without
  their accents (`TR-D-tete araignee.tga`) or as 8.3 names
  (`TR_B_TET.TGA`), while the spider's and the canoe's `.db` files name
  them with their accents: a name not found is looked for with its
  accents folded, then as its ISO 9660 level-1 name. Film 44 has its
  track there, so it is not silent as on the CD. GOG's texts are a
  corrected edition (spelling and typography), and its chapter 83 plays
  dialog 398 over film 66 (`/set(cinema=66,398)`, a line the CD's texts
  hold but its script never shows); both come from the data.
- **Places:** `WAM V2.8` is a stream of tagged chunks (views, moves, 3D
  click zones with their corners, sounds, links, entities and their
  states), read in file order; the zone under the screen centre is the
  first whose edges all hold the centre's direction
  (`crates/atlantis2-data/src/wam.rs`).
- **Panorama:** a cube of six 512x512 faces (the HNM's six frames, `bk dn
  ft lf rt up`), drawn every frame as six textured quads with a 76° field
  of view and a near plane at z = 2 (`crates/atlantis2-engine/src/warp.rs`).
  The original picks its rasteriser by CPU (C, P5, MMX, PII, K6-3D), and
  they differ by a texel here and there. The port draws with a
  transcription of the Pentium II one (`warpPII`, `warp/pii.rs`), which
  every Intel CPU since the Pentium II used: hand-written x87 and MMX code,
  a fan of triangles ordered by their integer rows, perspective every 32
  pixels and at the span's last pixel, 1.31 fixed point texel coordinates
  stepped in 16-bit words in between (so the texel wraps within the face),
  nearest texel; its span buffer holds rows of up to 4320 pixels, the
  widest screen it draws. The C one (`warpC`: perspective every 32 pixels, 24.8
  fixed point in between), which AMD CPUs used, is transcribed too and
  kept for a later option.
- **HD mode** (`crates/atlantis2-engine/src/hd.rs`, `engine/hd.rs`; the
  window's side in `a2.rs`, `Picture`): the first game's
  [HD mode](#hd-mode), its layer, options, panorama filters and
  composition reused (`atlantis_engine::hd`, `atlantis_engine::upscale`).
  It is `Enhancements::hd` (off by default; `--original`, which turns the
  bug fixes off, leaves it as `settings.ini` has it, as the first game's
  `--original` leaves its graphics mode), turned on by `--hd`, with the widescreen option by `--widescreen`
  (`hd_options.widescreen`), or by the options menu (F10, below), which
  keeps it in Atlantis II's `settings.ini`. With
  it off the engine does none of this. With it on, the engine's 640x480
  frame is still the original's, pixel for pixel (the scripts, the picks
  and the goldens see the same frames; a test plays the four worlds' views
  both ways); after the cube is drawn, the same view is drawn again at the
  window's resolution from the same faces (the place animations in them)
  and the same camera floats, with the 640x480 cube it stands for (the
  layer's `base`). The size is the first game's: 40 x 30 tiles of the
  picture's width / 40 pixels rounded up, at most 64 (2560x1920), for
  any picture wider than 640 pixels (`tile_for_output`: 960x720 has tile
  24, the default 1280x960 window tile 32); only a window of 640x480 or
  less shows the 640x480 frame alone.
  The view evaluates the original's projection at each of its pixels: the
  original projects a camera point to sx = fx·x/z + cx, sy = fy·y/z + cy
  (fx = fy = 640 / (2 tan 38°) = 409.58, (cx, cy) = (320, 240),
  `FUN_004a49c0`, `FUN_0045c030`) and samples its pixel i at i + 0.5 (the
  0.5 the set-up adds, @ 0x0057b3c7); the HD pixel (X, Y), at s = tile / 16
  times the size, is the screen point ((X − side + 0.5) / s, (Y + 0.5) / s),
  its ray ((sx − cx) / fx, (sy − cy) / fy, 1) is turned to the world by the
  camera's matrix as `FUN_0045adf0` turns the centre's, and the face it
  meets gives the texel coordinates 1 + 510·t of the corners' 1/512 and
  511/512 (`FUN_0045c790`; the same mapping as the sprite pick's texel
  under the centre). Tests check it: at the screen centre the ray is the
  camera's (the zone and sprite picks); for 74000 screen points on 168
  views the cube point projects back by the original's formulas to the
  point (within 0.001 pixel), past the 640 columns too; drawn with the
  original's nearest texel at the original's pixel centres, the view is
  `warpPII`'s frame in 82.75 % of the pixels on the synthetic faces whose
  pixels name their texel, the others one texel away (83 % of them lower:
  its 16-bit steps truncate) but for 740 pixels in 103 million two texels
  away, where its affine spans (a division every 32 pixels) stray most;
  `warpC` is the same in 87.06 % of them (310 pixels two texels away; a
  test checks each). Where the original takes the nearest texel, the view
  samples the faces bilinearly, by default bicubically (the faces
  doubled with Catmull-Rom) and sharpened, the first game's filters
  (`PanoramaPrep`, on the six faces with a border of 4 texels of each
  face's own edge, so that no filter reads the next face; only the tiles a
  sprite's frame changed are computed again). Widescreen: in a window
  wider than 4:3, tile columns of view on each side (at most 16 a side, a
  2.4:1 picture), screen points past 0 and 640 on the same formulas: a
  wider horizontal field of view (92° at 16:9, against the original's
  76°), the vertical one (60.7°), the angles and their limits unchanged;
  the centre is the same, so is what is under it. What the original draws
  over the cube (the cursor and the object in hand at the centre, the bag
  bar, the subject menu, the overlays, a dialog's body video, the
  subtitles) and the frames without a cube (the films, the transition
  videos, the menu pages) are its 640x480 pixels, at their places and in
  their order: the first game's `HdCompositor` shows the HD view wherever
  the frame still shows the cube (`base`), and upscales the rest, xBR for
  the art and bilinearly for a video's frame (black bars beside a video or
  a menu page); they cannot be improved (pictures made at 640x480).
  The dialogs, as the first game's HD heads: a head line's frame
  (@ 0x00461430) draws the body video through its `AL` mask over the
  panorama, then the head; the engine keeps the picture under the body,
  the body's pixels (alpha not 0), the frame before the head and after it,
  and draws the head a second time into a frame of 40·tile x 30·tile
  pixels with the same pipeline (`Head::draw_scaled`): the same pose,
  mouth, blink texture and control word (the one the original draw started
  under), the camera's projection scaled by s = tile / 16 (fx, fy, cx, cy
  times s, so the camera point the original projects to (sx, sy) goes to
  (s·sx, s·sy), the frustum slopes of @ 0x004a4e8d from the larger
  viewport), the vertices, back faces, Z rule (2³¹ / z, the later face
  winning a tie) and texture those of the original, and the rasteriser
  of the variant (the Pentium II's or the C one) with its viewport the
  larger frame; it samples the nearest texel at the larger frame's pixel
  centres. Tests check it: at tile 16 it gives the original's frame and Z
  buffer bit for bit (three heads, both variants, every camera, 14 poses);
  at tile 48 the HD pixel at the centre of each original pixel is the
  original's texel in 98.7 to 99.3 % of them (the 32-pixel perspective
  steps and the fixed point fall elsewhere over more pixels), no HD pixel
  lies off the original's footprint and its neighbours, and the head has
  nine times the pixels; the original's draws after an HD draw are those
  of a head never drawn in HD (frames, Z buffers and control word, both
  variants). The layer is then the first game's dialog picture
  (`compose_dialog`, its rows now shared out among the cores): the HD
  view, the body upscaled over it (bilinearly), the HD head where the original's head was
  drawn and the pixels next to it, and with widescreen a character
  touching one edge of the picture moved to the wide picture's edge; the
  dialog's view is drawn once and kept while the camera, the faces and the
  options are the same. The texts (the subtitles @ 0x004611e0, the menus'
  tooltips FUN_0046d750 and save lists, the bag's names, the credits'
  pages): every `TextOutA` call is recorded with its font (`AtlFT_Dialog`
  or `AtlFT_POPUP`), and the 640x480 pixels its glyphs set with what was
  under them (`HdTexts`, the first game's `HdText`); the compositor puts
  back what was under the 640x480 glyphs, and the call is drawn again at
  the window's size (`SubtitleFont::draw_hd`): each glyph at its pen
  position of the original (the `hdmx` advances, the line breaks of the
  original's layout, the `VDMX` ascent), scaled, the outline rasterised at
  16 (or 13) pixels per em times the scale and blended by its coverage.
  The window draws them again exactly where the compositor uncovered the
  640x480 glyphs (`HdCompositor::uncovers_texts`: sharp subtitles, or a
  video zoomed to the widescreen sides), so no option leaves a text
  undrawn (a test composes every option against it). Only `--hd` and
  `--widescreen` reach Atlantis II's `hd_options` for now (no
  `settings.ini` key or menu yet): its other options keep the first
  game's defaults (the bicubic, sharpened panorama, the smoothed art,
  sharp subtitles, black bars beside a video). The
  credits' texts fade with their pages: the old page's at 255 − alpha, the
  new one's at alpha, over the pictures blended without their texts (the
  original blends the pictures with their texts; the two differ by a
  fraction of the fade where both pages have text). A test plays dialog
  360 both ways, with the Pentium II's routines and the C ones (the
  640x480 frames the same, the layer the frame before
  the subtitles, the subtitles the original's calls, the HD head in the
  layer), and the bag's names, a menu tooltip and the credits likewise;
  others check the recorded texts' pixels and, at three sizes, that every
  sharp glyph pixel is within a pixel of the original's glyphs, scaled. A window
  pixel is the 640x480 pixel the composition shows there
  (`window_to_screen`: ⌊(x − ox)·640 / dw⌋, the compositor's nearest map),
  so a click in the menus, the bar or the subject menu lands on the
  original's pixel (a test checks every pixel of six window sizes). The
  window does this with the HD mode off too, where it draws the frame
  with the same nearest map: before, a position was divided by the float
  scale from an offset that could fall on half a pixel, and some clicks
  named the pixel next to the one drawn under them (one pixel away at
  most; a test in `a2.rs` compares the two).
  With the options menu (F10) open over a subtitle, the game's texts are
  drawn again before the menu's, so the menu stays on top. The test
  `hd_widescreen_plays_as_the_original` (`a2.rs`, with the game) plays a
  new game's first view, the shaman's dialog clicked through (the options
  menu over one of its lines), Ireland's and China's first views turned
  around and the main menu with a tooltip at once with HD widescreen in a
  1920x1080 window and with the original graphics: every pass gives the
  same 640x480 frame and the same script events, the HD picture fills the
  sides where the original graphics leave black bars.
  Timings (release, Intel i7-9700K, 8 cores, nothing else running; the
  middle of three headless runs of 300 frames, `--hd` or `--widescreen`,
  `--size <w>x<h> --headless <game> 300` with `--command
  "(monde=3)(changewam=chine.wam)(vue=10)"` (China's view 10), `--view
  7,70,5` (Tibet's view 7) or `--dialog 360` (the shaman's first line),
  which print the pass, the HD view's part of it and the window's
  composition; measured on `a2/m0` with the three HD branches merged):

  | | 1920x1080 | 1920x1080 widescreen | 2560x1440 | 2560x1440 widescreen |
  |---|---|---|---|---|
  | China's view 10: pass (HD view) | 3.7 ms (2.5 ms) | 4.0 ms (2.9 ms) | 4.4 ms (3.2 ms) | 5.1 ms (3.9 ms) |
  | composition | 2.1 ms | 2.2 ms | 3.4 ms | 3.8 ms |
  | frame | 5.7 ms | 6.3 ms | 7.8 ms | 8.9 ms |
  | slowest frame (the view's first) | 32 ms | 33 ms | 41 ms | 46 ms |
  | Tibet's view 7: frame | 6.4 ms | 7.0 ms | | |
  | dialog 360: pass (HD view and dialog composition) | 11.1 ms (4.2 ms) | 11.3 ms (4.4 ms) | 13.7 ms (5.5 ms) | 13.9 ms (5.6 ms) |
  | composition (the sharp subtitles included) | 2.2 ms | 2.4 ms | 3.1 ms | 3.4 ms |
  | frame | 13.3 ms | 13.7 ms | 16.8 ms | 17.3 ms |
  | slowest frame (the line's first) | 45 ms | 51 ms | 58 ms | 63 ms |

  A still view redraws only what its animations change; a turn redraws
  the whole HD view, which `cargo test --release -p atlantis2-engine
  --test hd -- --ignored --nocapture hd_timings` times alone on synthetic
  faces: 4.6 ms at 1440x1080, 6.1 ms at 1944x1080, 7.5 ms at 1920x1440,
  10.1 ms at 2592x1440 (bicubic or bilinear alike), so a turning frame
  takes about 8 ms at 1920x1080 (9.5 ms widescreen). The faces'
  preparation for a new view takes 13 ms (bicubic; 4.8 ms bilinear),
  hence the first frame of a view's 30 to 45 ms; then 0.6 ms when nothing
  changed, 1.8 ms for a sprite's frame. Every case stays under the 16.7
  ms of 60 frames a second at 1920x1080; a dialog at 2560x1440 is just
  over it (about 58 frames a second). Without the HD mode the same runs
  take 1.0 ms a pass in the panorama (3.2 ms in the dialog) and 1.1 ms to
  scale the picture to a 1920x1080 window; the main menu in HD widescreen
  0.7 ms a pass and 3.6 ms to compose. The view is
  computed in blocks of 64 columns by 32 rows, shared out among the cores
  (one on the web); the projection and the face choice take about a third
  of it, the bilinear sampling the rest. A frame's HD pass is printed by
  a headless run with `--size`. The body video and the head's pose of a
  dialog change 15 times a second, the mouth at every frame. The HD head
  alone (`cargo test --release -p atlantis2-engine --test hd_heads --
  --ignored --nocapture hd_head_timings`, `Ais1.db`, the Pentium II's
  routines, its pose included) takes 5.7 ms at 1440x1080 and 8.1 ms at
  1920x1440, against 2.6 ms for the original's draw: the rasteriser is
  the original's, transcribed with its x87 rounding, on one core (its
  faces are drawn in order, the later winning a Z tie).
- **Camera:** the orientation is a float quaternion turned by axis-angle
  rotations built through 3x3 matrices, transcribed operation by
  operation under the x87 control word (`fpu.rs`, `camera.rs`): the matrix
  is the original's to the last bit, residues included. `warpPII` loads
  the control word 0x0e7f (53-bit precision, rounding toward zero) and
  never restores it, so after its first frame the camera's arithmetic
  rounds toward zero too; the port models every operation in that mode
  (the exact error of each sum, product, quotient and square root tells
  which way the double was rounded). Before it, the process's word
  applies: 53 bits to nearest (0x027f, Win32's default, the port's
  choice). The game's own Direct3D start-up was measured with the RGB
  software device on Windows 11 (0x027f kept) and Windows 98 SE with
  DirectX 6.1 (0x023f, the same arithmetic): it does not load the single
  precision (0x007f) the DirectX documentation describes. A hardware (HAL)
  device, the one a 3D-accelerated machine of the time would have used,
  was not tried; under it 0x007f may apply (the engine's `Fpu::Single`
  models it). No assembly routine runs before the first view, so a new
  game's first view is entered under the process's word.
- **Turning:** the mouse adds dx / 2000 and −dy / 2000 radians to two
  speeds, which decay × 0.8 a frame; the limits stop the turn (`look.rs`).
  The port turns once per frame, at its 59.94 frames a second (below).
  The arrow keys stand for 8 mickeys a frame each (a port convenience,
  the `ui_ux` enhancements: the original's key callback has no turn key).
  The original reads the mouse once a pass (DirectInput's state, a button
  newly down is a press), so the press that activates its window is a
  click: so is every press here, the pointer free or held, but with
  `ui_ux` the one that gives the window the focus only takes the pointer
  (a press before the next frame: after it the pointer is taken by the
  frame, or cannot be, and a press is a click).
  The window opens in full screen when `atlant2.cfg`'s byte 8 says so (1,
  the original's default: its start-up's mode, both releases), or with
  `--fullscreen`; F11 and 1.00's Alt+Enter switch it and write the byte.
- **Frame rate:** the original's frame task has no period, but in full
  screen (its default) it shows each frame with `Flip(NULL, DDFLIP_WAIT)`
  on a chain of one back buffer (@ 0x0058fdec, the chain made
  @ 0x0058f86c..0x0058f8b2), a flip that waits for the vertical blank:
  one pass per refresh of the screen, at the rate the display mode was
  set to (`SetDisplayMode` with rate 0, the display's default,
  @ 0x0058f81b..0x0058f82a). In a window it copies the frame with an
  asynchronous blit and is not paced. The port runs its passes as on a
  60 Hz screen at the VGA 640 x 480 timing: 800 x 525 pixels at
  25.175 MHz, 16.683 ms a pass, 59.94 a second (`engine::PASS`; the
  window's `FRAME`, the headless mode and the tests). The original on
  another screen ran its per-frame quantities (the turns, the zooms, the
  blinks, the puzzles' steps) at that screen's rate.
- **Time:** as in the original, the frame dispatcher runs once per
  drawn frame (`Engine::pass`: the music's state machine, then the loop
  of the moment: panorama, video or dialog) and a 15 Hz task
  (`Engine::tick`, @ 0x0040caa0) paces the videos, the place animations,
  the cursor, the music fades, the dialog's lines and the script clocks.
  The music's state machine (FUN_00476fc0) also runs where the
  original calls it again through its thunk @ 0x0047a280: first in each
  menu frame (@ 0x00486ecf, so twice a pass in the menus: a fade that
  reaches its target moves the machine on in the same pass, and the ring
  is refilled twice), on each new tick of the video loop (@ 0x0040c071)
  and first in the dialog's 15 Hz step (@ 0x004801e8) (review N1,
  `tests/sound_glue.rs`); its calls while the heads load (@ 0x004626b0,
  0x00463a90) are not made (the port loads a dialog's heads at once).
  It runs as the original's scheduler runs it (@ 0x00584a00): due when
  the pass's time is past its next time (strictly), at most once a pass,
  its next time then the pass's time + its period, `1.0 / 15.0` kept as
  a float (0.0666666701…, a little over 1/15 s; the sum under the x87
  control word of the moment). There is no catch-up: a late pass delays
  every later tick. So the task's rate depends on the passes': on the
  port's 59.94 passes a second it is due every 4th pass (14.985 Hz); on
  the original the scheduler's golden (`tests/golden/scheduler.txt`,
  the game's own scheduler under emulation) gives every 4th or 5th pass
  on a screen of exactly 60 Hz (the counter's rounding decides), every
  5th at 72.8 Hz, every 5th or 6th at 75 Hz, every 6th at 85 Hz and
  every 34th at 500 passes a second, 12.5 to 15 Hz. In a pass the frame
  runs first and the 15 Hz task after it (the frame task's next time is
  the previous pass's, earlier in the time-ordered queue; the golden's
  frame task runs before the 15 Hz task in every pass):
  `Engine::set_clock` finds whether the task is due and `Engine::pass`
  runs it after the frame, so a click, a film's start or a dialog's
  start handled in a frame sees the ticks of the passes before it, and a
  tick's effects are drawn in the next pass. The window runs a pass at
  the time it was due (as the original's passes keep the screen's pace),
  not at the time its event came. A move's turn is counted in frames, as
  in the original (`engine.rs`). While the window does not have the
  focus the game is held, as the original's 15 Hz task (@ 0x0040caa5)
  and frame dispatcher (@ 0x0049ce25) return at once unless its window
  is active (FUN_0058ff10): no frame runs and the clock stands still (the
  time away does not count, as the scheduler moves the task's last run
  on while it returns). The sound differs, a port choice: the original
  only stops hearing its DirectSound buffers (made without the global
  focus flag), which play on unheard, so a voice, a film's track or the
  music has moved on by the time away when the focus comes back; the
  port's voices stand still while silent and play on from where they
  were (`atlantis-app/src/a2.rs`, as for the options menu).
- **Place animations:** the SPW files of `datas_a2\spw\` are banks of
  frames with up to six sprites each, one per cube face, in the first
  game's sprite rows and blend (`c + dst × (32 − f) / 32`), drawn into the
  512x512 faces before the cube (`crates/atlantis2-data/src/spw.rs`). At
  each view entry every state of every entity shown in that view gets a
  slot (at most 34): first frame, end, click kind, shown or not; the
  show / hide table (a taken object) overrides "shown". Each tick moves
  every shown slot one frame on; at its end a slot restarts (its first
  play one frame shorter, as in the original), stops, or, for a state
  with a weight, draws among the weighted states of its entity, and
  hands over after playing to the end of its file (`anim.rs`); a state
  with a random pause (only `yucatan.wam` view 39's lizard) waits a
  number of ticks drawn at each end. The draws use the game's one `rand`
  (MSVC's; the original's single thread has one state, shared with the
  dialogs, the music, the place sounds and the puzzles): seeded at
  start-up with the clock as the original seeds it with `GetTickCount()`
  (its earlier `srand(time(0))` counts for nothing), again with the 15 Hz
  count at each music start; `--seed N` gives the start-up seed, and the
  tests keep `srand(0)` or their own (`Engine::seed_rand`). The pause and
  the hand-overs are compared with the original's step under emulation
  (`spw_chains.txt`). The faces are drawn on and put back after every
  frame (the original clips each blit to the face's visible rectangle,
  FUN_004daad0; the renderers sample no texel outside those rectangles,
  `tests/centre.rs`, so the pictures are the same). While a character
  speaks in a dialog, the place animation of one of the speaker's
  `[IdText]` names is hidden, and shown again when the speaker changes
  or the dialog ends: the names in their order, and for the first one
  with a shown slot, its lowest (@ 0x0046191d..0x0046195e).
  The horse (`CHEVAL`'s object index) keeps its frame across views as
  the original does: each tick writes its slot's new frame into the
  script variable `FRAMECHEVAL` (@ 0x0047d84d) and a view entry starts a
  new slot of that id at it (@ 0x0047c764); neither tests the slot's
  kind. `ADDFRAMEOBJET=CHEVAL` past the slot's end zeroes the range
  (record +0x20, +0x24) on the loaded WAM's state record itself
  (@ 0x00483565..0x00483574), so it lasts until the next `changewam`:
  view 27's horse plays its whole file at its next entries. A state that is not one animated frame (record +0x2c ≠ 1: only
  Ireland's puzzle pictures in the ported places) draws, instead of its
  current frame, the frames of its 128-byte list (signed bytes, in list
  order up to 0xfe, 0xff skipped; empty at load), which the puzzles' code
  fills: `Anim::add_frame` (@ 0x0047c880: at the end of the list of every
  slot of the id; false with the original's warning when no slot has it
  or the last one's list is full), `Anim::sub_frame` (@ 0x0047c910: in
  the first slot of the id whose list has an end, the last entry equal to
  the frame takes the list's last entry, which becomes the end: the order
  changes) and `Anim::has_frame` (@ 0x0047c9c0: any of the 128 bytes,
  past the end too; @ 0x0047ca50, which returns the frame itself when one
  holds it and −1 otherwise, is the same test, used by the ogham stones).
  Such a slot is hit under the centre only when its list drew a frame
  (the draw @ 0x0047ce60 returns 0 otherwise). The clear (@ 0x0047ca10)
  is `Anim::clear_frames` (the star map's entry). Not ported:
  the removal's two writes when the
  list that ends its walk has its end at index 0 (a match index carried
  from a full list of an earlier slot of the id, or frame −2 matching
  that end byte): the byte below the list into the matched entry and the
  end into that byte, @ 0x0047c979..0x0047c988 (no data reaches them).
  State chains are ported: a state whose WAM record names a next state
  (+0x1c, `A1`) keeps that state's record when its slot is loaded
  (FUN_004123b0: the entity's first state with that letter and number),
  so the slot hands over when it ends, and after the view's loads each
  such slot chains to the slot loaded from that record (FUN_0047c820 /
  FUN_0047c850). The only chained states are Chac's animations 1 and 2 in
  Xibalba's view 123 (both to animation 1): animation 1 loops on itself,
  and after `playanimp=CHAC,2` animation 2 hands back to animation 1
  instead of leaving the pond empty. Checked against the original's loads
  and steps run under emulation, with chapter 37's commands on Chac
  (`tests/xibalba.rs`, `golden/spw_chains.txt`). The odd-tick flag
  (+0xc0) is ported with the pearl and dragon puzzle, its only writer
  (the transparent cloud, @ 0x00494bed).
- **Cursor:** the frames of `spr\interfac.spr` (a `SPRCRYO` bank,
  `crates/atlantis2-data/src/spr.rs`: the shade-run state machine of
  the sprite library's `AFF_SPR` and `AFF_SPRTRS50` (the 50 % mode of the
  subjects already asked, the bag bar's and the canoe's pointed tile) and
  their tables for RGB565, the last row and
  column of the screen never drawn; the one bank with a 0x400-byte
  (B, G, R, x) colour table, `Ponpirog.SPR`, converted as the DLL does
  for RGB565; the library is the one the original loads on a Pentium II,
  `spr_p6.dll` (@ 0x0059cb93: CPUID family 6), whose 50 % shade runs are
  `shade(dst, f)` and `half(dst)` where `spr_p5.dll`'s, a Pentium's or
  an AMD K6's, are `shade(dst, f >> 1)` and `half(dst) +
  half(half(dst))`; `Engine::spr_dll` chooses `spr_p5.dll`'s) at the
  screen centre: 1..12 over a move zone, 25..39 over
  another zone (none from type 1000 on), 13..24 or 25..39 over a
  clickable object or character, 25..39 over a creature of the spider's
  web, one frame on per tick, chosen after the
  frame is drawn so it shows on the next one. The object in hand (its
  sprite in the world's objects bank, `spr\objtibet.spr` for Tibet) is
  drawn under the cursor; right after a take the cursor itself shows the
  object for one frame. Then the 5-pixel cross of the "centre marker"
  option (on by default) in the colour of what is under the centre
  (zone type or sprite); its two lines are drawn end points included
  [inferred]. The texel under the centre that the sprite test uses is
  the original's (FUN_0047db60, `Camera::texel`): the centre unprojected,
  turned into the world by the camera's quaternion, turned back by each
  face's quaternion in turn and projected by the face's camera (focal
  254.99998, centre 256), truncated, the first face whose 0..511
  rectangle holds it; every operation in the control word's precision and
  rounding (2520 directions against the original's function under
  emulation, `centre_texel.txt`; the cube mapping it replaced differed by
  a texel in 102 of them). Everything after it (the box test, the cursor,
  the hand, the marker, the take) is checked against the original frame
  by frame.
- **Moves:** a click runs the zone click of the original (@ 0x0049ca80):
  a sprite under the centre takes it (an object of click kind 1 is taken:
  hidden for good, in the bag list and the hand); otherwise a move zone
  sets up the move (@ 0x0049cc40): the destination's start and arrival
  angles or the zone's aim, and a turn (@ 0x0045b690 / 0x0045b910) in a
  straight line in (yaw, pitch), 0.2° more per frame up to 2.2°, braking
  over the last 15°, snapping within 0.1°, transcribed with its float
  stores and x87 rounding. A click on a move whose start angle is already
  the view's direction does nothing, as in the original (the first view
  of a new game). When the turn ends the new view is entered at the
  arrival angles and the destination's video starts at 15 frames a
  second (its first frame at once); a click or a double click (two clicks
  under 0.2 s, which also skips the video before it starts) ends it; a
  video on no disc is a cut (14 of Tibet's 16). The arrival is noted for
  the scripts at the first frame after it, after the per-view reset
  (@ 0x00483ce0): `CLICPERSO`, `CLICZONE`, `CLICOBJET` and the object in
  hand cleared, the limits back to ±70° in pitch and none in yaw, and
  that frame's click dropped (no click scan). A click on a sprite sets
  `CLICOBJET` (an object) or `CLICPERSO` (a character) for the click
  scan, which clears them after. With the scripts (below) the departure
  scan runs with `DEPARTVUE` = the target and `ABORTDEPART` (or a section
  that drops the click) ends the click there, `NEXTVUE` replaces the next
  move's view, `UDADA` skips the transition video, `TrajSound` plays with
  the next transition (the music at 20 %), and the arrival scan runs in
  the frame after the arrival; without them (`Engine::new_game`) the
  scans are only recorded as events. A zone click in view 10 runs the
  mandala hook between the departure scan and `CLICZONE` (below). On a
  character with subjects the click opens the subject menu instead and
  runs no click scan (below). A type-2 zone moves to another place file
  by its link (@ 0x0049cbf0, @ 0x0040fc60): the first link of the
  place from the current view to the zone's value; with a destination to
  that view the change waits for the move's end (the destination's turn,
  made pending at once when none is needed, the file loaded when the
  move completes, its view entered with an arrival scan, `LASTVUE` = 0,
  the video looked up in the new file), without one the file is loaded
  and the view entered at once (no arrival scan, no video). A
  `changewam` forgets the current view too, so the next `vue=` sets
  `LASTVUE` = 0. The transition sprites (`datas_a2\spf\<prefix><from><to>.spr`,
  one bank per character or object a destination names, unless the
  show / hide table hides it; at most 10) are loaded after the arrival
  and drawn over the video: frame k of each bank at its default position
  over the video's frame k, until the bank runs out; the video's end
  frees them, and a move without a video leaves them for the next film,
  as in the original (@ 0x0047c100, 0x0047c200, 0x0040bc58); an empty
  sprite draws nothing. The transition sprites, the type-2 zone at once
  and two deferred place changes are compared pass by pass with the
  original's frame code under emulation (`links.txt`, `tests/links.rs`). The video
  of a move to another place is the destination old → new looked up in
  the new place's file (@ 0x0045a518): between `chine.wam`,
  `salletortue.wam` and `miniature.wam` there is none (the old view's
  record in the new file has no destination), as in the original. **The
  zoom of a move** (`ZoomStart`, China's two moves into and out of the
  miniature garden's view 10; `turn.rs` `Zoom`): FUN_0045b350 sets the
  step (value × 0.01, a float product) and, when none is pending, the
  field of view to 76° and the target to 35°; the turn's set-up turns
  even under 0.1° while a zoom is pending, and each turn step lowers the
  field of view by the step while above the target, the move waiting
  until the turn and the zoom have both ended; at the target with the
  turn ended, both go back to 76° and the next warp frame skips its draw
  (FUN_0045b390, FUN_0045b680) (@ 0x0045babe..0x0045bb40). Under 0x0e7f
  the step is 0.99999994 and the field of view lands on 35 without that
  reset; under 0x027f it is reset to 76. Checked frame by frame against
  the original under both words (`tests/moves.rs`,
  `scripts_worlds_zoom.txt`). The turn step's comparisons are the x87's:
  a NaN counts as below (`test ah, 1`), which keeps a turn at its end
  while a zoom holds it (the braking divides by 0 there).
  `ZoomPsychoStart=a,b` (chapter 81, every move of the ring) is the same
  zoom (towards b°, a / 100° a frame) with a roll, when none runs (the
  roll's sum and step both 0, FUN_0045b3b0): the step −0.16 rad (the
  float 0xbe23d70a), and while it is not 0 the turn's yaw and pitch are
  not applied (@ 0x0045ba0a..0x0045ba1b; the turn still counts its way
  and ends), the camera turns about its own Z axis by the step after the
  zoom's part, the step summed (@ 0x0045bb45..0x0045bbae); the zoom's end
  undoes the sum and clears both (FUN_0045b400). The view's direction is
  kept, so the move's video and arrival come from where the click aimed.
  Checked frame by frame against the original under both words
  (`scripts_worlds_zoom.txt`'s `ZoomPsychoStart` sections: the field of
  view, the summed roll, the read-back angles).
- **Mandalas** (`engine/puzzles.rs`): the puzzles' click hook
  dispatcher of the original (@ 0x0049b910) sends a click on a zone of
  type 3, 4 or 50 of a view whose warp name starts with `TI` (any case)
  and whose number is 10 to the mandala hook (@ 0x004954f0), after the
  departure scan and before `CLICZONE` is set (on the sprite path, after
  it); the hook never takes the click. It reads `ObjetEnMain` once, then
  for each of six (object, zone, variable) rows in its order (the Irish,
  Chinese and Yucatán boats on `ZONE_IRB`, `ZONE_CHB`, `ZONE_YUB`, the
  three worlds' mandalas on `ZONE_IRA`, `ZONE_CHA`, `ZONE_YUA`), when the
  zone's name is the row's (byte for byte, case included) and the hand is
  the row's object: `RunOneCommand("(NewSound=400)")` (`sound400.apc` on
  voice 2), `NbMandalaPosed` + 1, and the row's `OrdreMandala1..6` = the
  new count, so each holds the rank its mandala was laid at (the order
  the Shamballa fireflies later test). No guard: the same placement twice
  counts twice (the scripts empty the hand in the same click). Chapter
  75's click scan then does the rest: the `pose..` flag, the laid
  mandala's sprite shown, the hand and the bag emptied, and for a boat
  the world change, the music stopped, the departure film
  (`cine001` / `021` / `040`) and the trip, which stops at its
  `changewam` (Worlds, below). These variables and the show table are in
  the save. Against the original's emulated run (`tests/mandala.rs`,
  `tests/golden/mandala.txt`): the hook on every zone, wrong objects,
  name variants, twice, four whole orders and each mandala laid last; the
  click with chapter 75 for the six placements, an empty hand and the
  crystal (with and without the six flags), line by line up to the
  place change; the dispatcher's choice of the hook for 47 warp names,
  view numbers and zone types. The solution log the original's exit hook
  writes to `atlantis2.log` (@ 0x00495650, from LAB_0049d820 before
  `atlant2.cfg` is written: `--- Solution Mandalas ---`, then `Mandala k :
  numero` the value of `OrdreMandala` s_k for the fixed list s = (4, 6,
  5, 1, 3, 2), not the fireflies' answer, then an empty line) is written
  to the log at the info level when the game quits
  (`Engine::mandala_solution_log`, `Engine::at_exit`; the golden's `D log`
  rows). The fireflies that read these ranks
  are Shamballa's (below).
- **Skull** (`engine/puzzles.rs`, Ireland's views 40-42 of
  `bigile1.wam`): the view entry of the three views (@ 0x00493cb0, from
  the entry dispatcher @ 0x0049bd50) keeps `CRANE_SPRITE`'s object index,
  takes frames 0..6 out of its slot's list once each when there, then
  adds, for each of the seven characters of the puzzle's state in order,
  the frame c − '0' when it is 0..8 ('9' hides). The state starts as
  `0199999` (frames 0 and 1 shown) and nothing resets it but a load
  (a new game finds it at that value: the original starts a new game
  only from the player menu, which it builds once, at start-up:
  FUN_00486af0's one caller is FUN_0049d680). A
  click on a zone of type 3, 4 or 50 in view 42 (@ 0x00493d40, from the
  click dispatcher, which never takes an Irish click) runs five blocks
  in order: when the zone's value is `CRANE_ZONE`'s index (its name and
  type are not tested) and `OBJETENMAIN` (read again in each block) is
  `CRANE_CROIX`, `CRANE_RUCHE`, `CRANE_PUIT`, `CRANE_CHAPELLE` or
  `CRANE_W18`: frame 2, 3, 4, 5 or 6 added to the list of the index the
  last entry kept, the cursor pair cleared, that digit written at that
  position of the state, `RunOneCommand("(NewSound=7)")`. No variable is
  written and the object stays in hand: chapter 7's click scan of the
  same frame counts `fincrane`, empties the hand, takes the object from
  the bag and plays sound 3 (which stops sound 7 on voice 2 in the same
  frame, as in the original); the fifth object plays film 2, then shows
  Ailill and hides the skull. No guard: the same object twice is listed
  twice. The state is save entry 30. Against the original's emulated run
  (`tests/skull.rs`, `tests/golden/skull.txt`): the frame-list functions
  on three slots, a full list and no slot; the entry per state string
  (lists given before, no slot, two slots); the click per object, wrong
  objects, an empty hand, zone variants, twice, all five, before any
  entry; the dispatchers' choice by warp name, view and zone type; the
  click and the scan of chapter 7 for three orders of the five objects,
  line by line, with the bag, the variables, the list, the state and the
  two slots shown; the drawing of the lists of the three sprite files
  into six faces (md5 of each face, pixels, the slot hit with the centre
  on a listed frame). `the_skull_played_with_the_mouse` plays it from
  chapter 3's view 28: the walk to views 40, 41, 42 (chapter 7), each
  object picked from the bag bar and laid with a click, film 2, then
  Ailill clicked: dialog 31. Not known: whether sound 7 is heard at all
  on the original (it is replaced by sound 3 in the frame it starts; to
  settle by listening to the original in the Windows 98 machine) and the
  box a listed frame equal to the file's frame count would take (read
  past the frame table; only a crafted save holds such a digit; to settle
  by emulating FUN_0047cb30 on such a frame).
- **Ireland** (world 1, disc 1; `bigile1.wam`, `livre.wam`,
  `ilepoete.wam`, `ilepoete2.wam`, `puit.wam`; chapters 2-9, 11-17, 19,
  20 and 24): laying Ireland's boat in the shaman's hut runs chapter 75's
  section as the original does: the world (disc 1, `objeire.spr`,
  `sujeire.spr`, the Irish dialog texts and heads), the departure film,
  `bigile1.wam` view 5 and chapter 2, whose `/INIT` plays the first
  arrival's dialog. The chapters' sections then run on the same engine
  as Tibet's (every key they use is handled, `tests/script.rs` checks
  each of their 653 `/set` lines against the original's handler), and
  chapter 16 sends the game back to Tibet's view 7 with Ireland's mandala
  in the bag once the story sets its flag. **Brigid's cross** (view 2,
  chapters 19 and 16, `engine/cross.rs`) is ported as the original
  plays it: Liam gives the cross in chapter 19; laid on one of the
  view's 25 places (action zones of type 4, values 1..25) it is drawn
  there (frame value − 1 of `CROIXBRIGIT_SPRITE`'s frame table), leaves
  the hand and the bag, and sounds 8 then 9 play; a click on the place
  that holds it takes it back (hand, bag, sound 9); any other click on a
  place plays sound 9. On the place of value 1, `FINCROIX` = 1 and a
  scan: chapter 16's section plays the goddess's film, then her dialog
  56. Kept as the original: the state is the place's value (@ 0x006d26b4,
  save entry 32), which no instruction but the hook's writes, so the port
  resets it nowhere: a load sets it from the save, and a new game finds
  it at 0, its start-up value, since the original starts a new game only
  from the player menu (menu state 10 of FUN_00486eb0), which it builds
  once, at start-up (`AtlMenu_start_Player` FUN_00486af0, whose one
  caller is the start-up's FUN_0049d680, called by the game's init
  FUN_0049d350; review L36, settled 2026-10-26); the view entry draws the
  cross from it;
  the hook has no guard (laid again while laid elsewhere, by a script
  giving it again, the older picture stays for good); the two sounds of
  a placing play on voice 2 after the scan, so at the win sound 8 stops
  the film's track and sound 9 stops sound 8: the goddess's film plays
  with sound 9 instead of its own track [read in the code and in the
  order of the emulated calls; not yet heard in a run of the original:
  listening to the win on Windows 98 would settle it]. Checked against the original
  (`tests/cross.rs`, the hooks, the zone click with its scans, the
  drawing of every frame, a played game from chapter 19). The skull
  (views 40-42), the ogham stones (view 6, with `COUTEAU_AILILL` in
  hand) and the blackbird songs (view 73 of `ilepoete.wam`) are ported
  too (below); each hook that runs is noted (`Event::PuzzleRan`, the
  original's function). The original's dispatcher never takes an Irish
  click (@ 0x0049baba, @ 0x0049bcf8): the click goes on to `CLICZONE`,
  the click scan and the move as in the original. The zones of views 2
  and 6 are of type 4, whose values (1..25 for the cross, 1..18 and 99
  for the stones) `CLICZONE` takes as they are (@ 0x0049cb9b; the load
  fix-up FUN_00410020 turns only type-3 values into indices of the named
  click zones), and no Irish section names a view: so in the original a
  zone of value N there answers for the named zone of index N, in both
  views: 1 `CRANE_ZONE` (chapter 7, a skull in hand: laid), 4
  `TETE_PLEURANTE` (chapter 12: empty-handed, back to Tibet; the jug:
  filled), 5 `MENHIR` (chapter 8, the ogham staff: film 5), 6 `NUADA`
  and 7 `FILLE_LIVRE` (chapter 5, the pencil, with their flags), 8
  `HAUT_CROIX` (chapter 9, the fork), 9 `EAU` (chapter 14, the horse:
  film 6), 10 `PUIT_ZONE` (chapter 20, while dowsing). With the Ireland
  fix (`fix_ireland_clicks`, [Enhancements](#enhancements)) a click on those zones
  leaves `CLICZONE` as it was, so it runs its puzzle hook and nothing
  else (`irish_plain_value_zone`; `tests/plain_values.rs`: every type-4
  zone of both views in every Irish chapter, with an empty hand and each
  object an Irish `cliczone` condition names, both ways, the fix alone
  and every other fix without it). The move-zone hooks of
  views 2, 6 and 42 clear the cursor pair (FUN_0047bef0(0, 0), whatever
  is in hand) until the next cursor choice; view 73's is the blackbird
  game's leave (below). A headless game plays the whole of Ireland with
  the mouse (`tests/flow.rs` `a_game_from_tibet_to_ireland_and_back`:
  the view turned by mouse moves, every action a click, every object
  picked from the bag bar, from the arrival to the way back), each
  puzzle solved as a player does (the skulls found and laid, the ogham
  stones by the original's shortest path, the horse caught as it runs
  past, the blackbird songs by ear, the cross laid, taken back and laid
  on its place), and every chapter it goes through (2-5, 7-9, 11-16, 19,
  20, 24) is left by one of its own `chapter=` lines; chapters 6 and 17
  hold sections no line leads to. `demo.wam` (chapter 1) is not
  ported: no script reaches chapter 1 and its panoramas are on no disc.
  One place animation of `bigile1.wam` (`woA1001001.SPW`, a shadow in
  view 1, hidden at load) is on no disc; it is skipped with the
  original's message. The place sounds of `bigile1.wam` play (Sound,
  below).
- **China** (world 3, disc 3; `chine.wam`, `miniature.wam` loaded by the
  scripts, `salletortue.wam`, `labysol.wam`, `labyplaf.wam` reached by
  their links; chapters 42-48, 55-60): laying China's boat in the
  shaman's hut runs chapter 75's section as the original does (the world
  on disc 3, `objchine.spr`, `sujchine.spr`, the Chinese texts and heads,
  film 21, `chine.wam` view 10, chapter 42 and its music); the gong taken
  in view 6 or 7 and struck on its zone in view 5 (chapter 42), or the
  lantern brought back (chapter 46: films 32 and 33, `chine.wam` view
  200, dialogs 346 and 347, China's mandala in the bag, the hand empty
  at the arrival as in the original), sends the game back to Tibet's
  view 7 and chapter 75. Every key of the Chinese chapters is handled; their
  1035 `/set` lines (with Yucatán's 820 before them, the state carried
  from chapter 1 as the original's run did) match the original's handler
  (`tests/script.rs`, `scripts_worlds_china.txt`). New for China:
  the zoom of a move (above); **the picture viewer** (`ViewBigSpr`, loop
  type 11, `LoopType::Picture`): FUN_0048c9d0 loads `spr\<bank>` (the
  name up to `)`, a CR or 63 characters; a bank still loaded is freed
  with the original's warning) and the section goes on; each frame
  FUN_0048ca50 draws the panorama with its place animations and their
  step (FUN_0045a930), frame 0 of the bank with its hot spot at the
  screen centre, and a click goes back to the panorama (loop type 0, not
  the previous one), the bank freed, the turn speeds stopped; Escape
  opens the main menu as from the panorama (the key callback's default);
  **`NextWarpInvalide`** = 1: the next view entry is skipped (@ 0x0045a01a:
  the view current, no panorama, camera, animations nor sounds; the
  variable 2), and the warp frames draw nothing while it is 2 (the
  screen frozen) until a `vue=` or a move to another place clears it, as
  chapter 59's door uses it over `miniature.wam` view 122, whose
  panorama is on no disc; the centre's zone is then picked in the old
  view's zone list, which only a real entry replaces (@ 0x0045a092) and a
  place's load clears, so a click in the arrival frame takes view 22's
  door zone again; **the special events** (`TestSpecialEvent`,
  FUN_00484880, `script/frame.rs`): events 1-6 are the labyrinth's six
  demons (view and frame each), events 7 and 8 Yucatán's `CHAC`; checked
  case by case against the original (`scripts_worlds_events.txt`) and
  played in chapter 60 (the rat given a form: sound 203 at frame 51 when
  voice 2 is idle then, the event's end at frame 60, the stamped form
  back, the remembered dialog; the test mixes each tick's sound so the
  voices end, and runs it with the view's souls, whose passage sound 220
  holds voice 2 at frame 51, and without them, when 203 is heard; the
  mouse-played chapter 60 checks the same rule at each demon's stamp).
  **The five wheels and the bridge** (`SS` views 12-13, chapter 55,
  `engine/wheels.rs`) are ported as the original plays them: the five
  discs `DISQUE1..5` (the figurines' gifts, chapter 48) are laid on the
  axle's five places (the zones `AXE_5ROUES1..5` of view 13); each disc
  has its own wheel sprite `RoueK<k>` (one frame per place) and its
  variable `pos_roue<k>` (the place, 0 when not laid). The view entry of
  views 12 and 13 (FUN_0048d080) keeps the five wheels' records (the
  first record of each id, any kind; none is the original's fatal) and
  places them from the variables: hidden at 0, otherwise held still at
  frame place − 1. The click (FUN_0048d170, on zone types 3, 4 and 50,
  never taking the click) does nothing once `findisque2` is 1 or on a
  zone whose name does not start with `AXE_5ROUES` (a case-sensitive
  `strncmp`); the place is the name's 11th byte − '1'. Every wheel shown
  there is taken off (its variable 0), then the disc in hand is laid
  (its wheel at that frame, the disc out of the hand and the bag, its
  variable the place) and the check runs; the disc taken goes to the bag
  and the hand: a disc laid on a taken place swaps. The check
  (FUN_0048d310): the order 1 2 3 4 5 with `findisque1` 0 hides
  `Pont_Leve`, shows `Pont_Moitie`, sets `findisque1` and plays film 24;
  then 5 3 1 4 2 with `findisque2` 0 hides `Pont_Moitie`, shows
  `Pont_Baisse`, sets `findisque2` and plays film 25; chapter 55 then
  lets the move from view 12 to 14 go on to chapter 56 instead of
  aborting it. The wheels need the place animations' playing byte
  (record +0xbc, set at load): the 15 Hz step moves a slot's frame only
  when it is set (`Slot::playing`); the wheels clear it, and so does
  `ANIM_THE_FRAME` 0, now ported on it (no chapter uses the key; a value
  other than 0 or 1 is the original's `SetVariables(): ANIM_THE_FRAME !=
  0 ou 1`, the byte written after it). Kept
  from the original: two discs on one place (only a script could put
  them there) are both taken and only the last reaches the hand and the
  bag. Checked against the original (`tests/wheels.rs`,
  `tests/golden/wheels.txt`: the entry, the click on every kind of zone
  name, the check with its film's music and sound track, the engine's
  dispatcher on each golden row, `ANIM_THE_FRAME` on the held wheels,
  the zone clicks with chapter 55's
  scans, every wheel frame drawn, a game played with the mouse from
  chapter 48 to chapter 56 across the bridge, the wheels drawn again
  after a load). The first click outside views 1-7 while the chest's
  puzzle mode (5) is set only clears the mode (@ 0x0049b96d, the
  dispatcher returns before any hook, golden row `D ss0013.hnm 13 3 mode
  5`), as the chest's port does.
  The figurines on the floor and the chest (`SS` views 1-7), the pearl
  and the dragon (`SS` 31), the turtle ring (`CH` 40-64) and the
  labyrinth's souls (`LA` 1-60) are ported too (below): every Chinese
  hook the original's dispatchers call (`chinese_click_hooks`,
  `chinese_entry_hooks`) runs, and none takes a click (the dispatcher
  returns 0 for all of them), so every click reaches `CLICZONE`, the
  scans and the moves as in the original. The testing aid that wrote
  the puzzles' wins is gone: every win is played. The turtle ring and
  the souls write no variable (the turtle
  room's way out is the scripts' count of arrivals, the labyrinth's the
  scripts' form and fan). The incense sticks are the scripts' alone
  (`GOTOFRAMEOBJET`, `showobjet`) and play as written. Four view records
  stand only for a link's other end and have no panorama on any disc
  (`miniature.wam` 47 and 122, `salletortue.wam` 32, `labysol.wam` 123);
  one place animation (`1mA1024025.SPW`, renamed `.err.SPW` on disc 3)
  is skipped with the original's message; music 21, which chapter 75's
  trip copies, is on no disc and no list plays it. The place sounds of
  `chine.wam` and `miniature.wam` play. The space travel from China
  (chapter 56, `miniature.wam` view 16) leads to the hub and back
  (below). A headless game plays the whole of China with the
  mouse only (`tests/flow.rs` `the_whole_of_china_with_the_mouse`, about
  50 s): from a new game, China's boat laid in the hut, then chapters
  42-60 stage by stage (the shadow, the abbot and the gardener master's
  ritual, the turtle room: the ring turned, the turtle laid, the master's
  eight-move walk to the dragon gate; the chest's chopstick and the
  incense; the figurines taken in the grass and each tried on the floor
  until one holds; the coins for the discs; the five wheels in their two
  orders; the arrow turned to the hunter; the pearl won in five rounds
  as it hides in the order ABBAB; the door passed three times, the
  immortal; the labyrinth's forms stamped in the fan's order, the
  mushroom; the lantern), a save and a load through the menus after the
  wheels, and the way back with the lantern (the pearl taken back from
  the mechanism, film 27, down the garden to the turtle room's link and
  view 40's link: films 32 and 33, Tibet's view 7, China's mandala).
  Every chapter it goes through is left by one of its own `chapter=`
  lines, every Chinese puzzle hook runs, none is noted, and every
  Chinese `/set` line it reports is one the original runs. A shorter one
  (`a_game_from_tibet_to_china_and_back`) asks the gardener master and
  the worried monk all they offer and goes back by the gong. With
  `ATLANTIS2_PNG_DIR` set both write their screens (`china-*.png`, the
  puzzles' `pz-*-flow-*.png`). And
  `tests/china.rs` runs every Chinese chapter's `/INIT`, enters every
  view of the five places with its hooks, moves along every link,
  plays the lantern's way back from the turtle room (chapter 46's
  section from the move, its `/set` lines all the original's), plays
  all 115 dialogs the chapters start, checks the subjects, objects and
  musics on disc 3, and loads a game saved in the turtle room.
- **Yucatán** (world 2, disc 2; `yucatan.wam` loaded by chapter 75's
  trips, `salleroi.wam` (the king's hall) and `pyratez.wam` (the
  pyramid) reached by the links of `yucatan.wam` views 39 and 34;
  chapters 25-34): laying Yucatán's boat in the shaman's hut runs
  chapter 75's section (the world on disc 2, `objyuc.spr`, `sujyuc.spr`,
  the Yucatán texts and heads, film 40, `yucatan.wam` view 10, chapter 25
  and its music); laying it again later (chapter 75's second-trip
  section) goes back. Every key of chapters 25-34 is handled (their `/set`
  lines match the original's handler, `tests/script.rs`). New for
  Yucatán: **`AngleWarpXNow` and `AngleWarpYNow`** as the original turns
  the view, read and emulated (`tests/golden/turn_now.txt`, both control
  words, the camera's quaternion and the angles read back bit for bit):
  `AngleWarpXNow` (FUN_0045ad40) **sets** the camera's rotation about the
  vertical axis relative to the scene root, dropping the pitch (the
  angles read back are 90° − the angle and 0), `AngleWarpYNow`
  (FUN_0045ada0) pitches the camera from its current orientation (both
  data uses are 0). The port's earlier guess (the yaw set, the pitch kept)
  is replaced; chapter 26's arrival in the king's hall (270), chapter
  32's in view 63 (360) and chapter 33's in view 67 (180) use them. **The
  Tezcatlipoca statue** (FUN_0049b910's `YU` view 122 branch,
  @ 0x0049bb62..0x0049bbbc, `engine/yucatan.rs`): a click on the zone
  `ClicTezStatue` while `TEZ_STATUE` is not hidden (FUN_00484d90, the show
  / hide table, as for the transition sprites) makes the statue the
  clicked character (`CLICPERSO`), sets the cursor pair to
  `interfac.spr` frame 40 and opens its subject menu, whatever is in hand
  and whatever its subject count; `CLICZONE` is set as for any action
  zone and no click scan follows (the menu is open); the menu then works
  as a character's. The statue stands in Xibalba's `xibalba.wam` (chapter
  39, below): `tests/yucatan.rs` loads the place to play it alone (the
  click, the menu, a subject's answer, dialog 193; hidden, nothing), and
  `tests/flow.rs` reaches it as a player does. **Yucatán's other hooks** (the `YU`
  branches of both dispatchers, `yucatan_click_hooks`,
  `yucatan_entry_hooks`): the Maya counting grids of `pyratez.wam` views
  55, 64 and 75 (their entries, their clicks on zones of type 50, their
  leaves on move zones) run (below); none takes the click, as in the
  original, so every click reaches `CLICZONE`, the scans and the moves.
  Xibalba's hooks under the same prefix all run (below): the star
  map's (view 121), the canoe's (view 402), the canoe's view taking the
  click while `enable_pz_pirog` is not 1, as in the original (the
  dispatcher's own return of 1), and the spider web's (view 198, and
  every view in its puzzle mode 1), the dispatcher returning the web's
  move click's value (1 takes the click). Yucatán's end (chapter 28's
  arrival in the king's view 86 with the soul `CHULEL`: film 55 with
  dialog 168 over it, Yucatán's mandala, Tibet's view 7) needs the soul,
  which only Xibalba's chapter 39 gives (below). **The way back to Tibet
  without it** is chapter 30's brazier (`yucatan.wam` view 35, a click
  with an empty hand: Tibet's view 7, chapter 75); the space travel of
  view 22 (chapter 25) leads to the hub and back (below). Every
  panorama of the three places is on disc 2; one place animation
  (`w3A1078078.SPW`, the closed jaw of view 78) is on no disc and is
  skipped with the original's message; the place sounds of `yucatan.wam`
  play. `tests/yucatan.rs` runs every Yucatán chapter's `/INIT`, enters
  every view of the three places with its hooks, moves along every link,
  plays chapter 26's turned arrival, the brazier, the end with the soul
  put in the bag, all 70 dialogs the chapters start, checks the
  subjects, objects and musics on disc 2, the place sounds, and loads a
  game saved in the pyramid. The game with the mouse is described with
  Xibalba's below.
- **Xibalba** (world 6, disc 4, chapters 35-41; the views keep Yucatán's
  `YU` prefix, the objects, subjects and texts are Yucatán's): `bat.wam`
  (the bat's island, chapter 35), `riviere.wam` (the river, 36),
  `xibalba.wam` (Chac's pond, 37; the statues' clearing, 39) and
  `toile.wam` (the spider's web, 38); 40 and 41 hold only an empty
  `/INIT`. The way in is the priestess's yes (chapter 27, once she has
  the bloody bands and is asked about Tezcatlipoca: the prince and the
  high priest hidden, world 6 on disc 4, film 43, `bat.wam` view 403,
  chapter 35, whose `/INIT` sets `flag81` and plays dialog 171), and
  later the bat of her view (film 44); the way out, the zone `BackToS27`
  of view 403 (film 45, world 2, the king's hall's view 85, chapter 27).
  `riviere.wam` and `toile.wam` are reached by the links of `bat.wam`
  view 404, `xibalba.wam` views 117 and 124 and `riviere.wam` views 300,
  301, 311 and 314; chapter 35's `nextvue=404` (once the canoe is won)
  sends the move from view 403 to 504 on to 404. Every key of chapters
  35-41 was already handled (their `/set` lines match the original's
  handler, `tests/script.rs`); new here are only their places: Chac's
  special events 7 and 8 (view 123, his animation 2 to its frame 60:
  dialogs 185, 186), `ChangeAnimGotoPerso=CHAC,1,1`, the zones of the
  statue's view enabled and disabled by name, `ShowBarque` (stored,
  never read), `LIMITEANGLEWARPY` in view 121. Every panorama and place
  animation of the four places is on disc 4, as are the musics 13, 14 and
  16 and films 43-52; the place sounds of `xibalba.wam` and
  `riviere.wam` play (`bat.wam` and `toile.wam` have none). A save in
  Xibalba loads (chapter 39 runs its `/INIT` again at a load, as in the
  original); a save made in the web (views 198-265) loads in view 198, as
  the original's load sets it (@ 0x0048f450..0x0048f494), with the
  stage's variables from the prey in the bag (the web's load hook,
  below). **The star map** (`engine/stars.rs`, `xibalba.wam`
  view 121, chapter 39) is ported: the seven stars `ETOILE102..115`,
  taken in the clearing's views 102-115, are laid on the 17 holes of a
  stone, the view's zones of type 50 (values 0..16); each hole is a
  frame of `Etoiles_Puz`'s frame list and a variable `etat_etoile<hole>`
  (the star there, 0 when empty: the save holds nothing else). The
  entry (@ 0x00494e00) keeps the object's id, holds its first slot at
  frame 0, shown (+0xbc = 0, +0x10 = 0, +0x30 = 1), empties the id's
  frame lists (FUN_0047ca10, `Anim::clear_frames`) and adds frame h for
  each hole h whose variable is not 0. A click on a hole (@ 0x00494e80;
  nothing once `etoiles_fini` is 1) lays a star in hand on an empty hole
  (any object between `ETOILE102` and `ETOILE115` by index: frame h
  added, `etat_etoile<h>` = the star, the star out of the hand and the
  bag, `(pz_etoile_started=1)`, `(NewSound=115)`) or takes back the star
  of a full hole with the empty hand (frame taken out, 0, the star into
  the bag and the hand pair, not the cursor pair: `(NewSound=114)`),
  then always runs the win test (@ 0x00494f60): the holes 0, 2, 6, 8,
  11, 13, 16 all not 0 (any star in any right hole) set
  `Etoiles_JustFinished` and run a scan, whose film 49 drops the click
  scan of that frame; chapter 39 shows the statue and enables its zones.
  `pz_etoile_started` is read by chapter 35's `/INIT`: the bat offers its
  subject about the stars (dialog 177 / 178) once a star was laid even
  with none left in the bag. `tests/stars.rs` compares the original's
  entry, click, win test, dispatchers, the clicks with chapter 39's
  scans and the drawing of the map's 17 frames (`tests/golden/stars.txt`;
  after a fatal error the original's game quits, so its rows past one
  are compared up to it), and plays the map with the mouse from chapter
  39: the stars taken, a wrong lay taken back, all seven on wrong holes,
  a save loaded, the bat's subject in chapter 35 (dialog 177), the stars
  moved to the right holes (the win: lines 27-33, film 49), the HD view
  of the last hole before and after its star (where the 640x480 frame
  changed, the HD view shows the new pixels), the statue asked through
  its zone; `tests/hd.rs` aims at each right hole of the map entered with
  and without the seven stars: the map's frame list is the seven holes,
  and where the frames differ the HD view shows the star. Which constellation the right holes
  draw, and where the game hints at it, was not looked for. **The canoe runs** (`bat.wam`
  view 402: its click taken while `enable_pz_pirog` is not 1, then
  FUN_0049c010(1), the 3D canoe's own loop type 9, below, and the click
  goes on). **The spider's web runs** (below). No testing aid is
  left: every win is played.
  **A headless game plays Yucatán and Xibalba with the mouse only**
  (`tests/flow.rs` `yucatan_with_the_mouse`, about 90 s in release):
  from a new game, Yucatán's boat taken in view 5 and laid in the hut,
  then chapters 25-34 stage by stage (the prince and the high priest
  asked in the king's hall, the priestess and her clean bands, the king,
  his daughter and the counsellor asked, the priestess again, the king
  given the bands (film 41), the hall asked again, the bloody bands, the
  hall in mourning, the bloody bands back to the priestess (film 42), her
  question declined twice and her other subjects; the obsidian of view
  40; the pyramid's first guard and his riddle, the way on barred, the
  walk back to the king's hall for the Maya numbers' subject, the first
  grid played with a wrong try (three dots) before its answer (a bar and
  four dots), the guard's pass; the second guard's riddle, the second
  grid laid with 81 and the third with 6561 (the riddles' numbers written
  in Maya digits from the units' group up), the entrance door barred,
  opened, closed and opened by its buttons, the crocodile's foot, which
  closes the door behind, the two mirrors and the secret door back to
  view 28, the foot and the obsidian taken back), a save and a load
  through the menus, the way back to Tibet by the brazier and the second
  trip; then the priestess's yes and Xibalba (the bat asked about
  everything, the canoe's zone clicked and the canoe played with the
  mouse to its win (each tile taken to its square and turned upright,
  the stage clicked, the river paddled), the web's first round played
  (the caterpillar), the caterpillar given to Chac (event 7), the
  priestess visited by `BackToS27` and the way back by the bat of her
  view, the seven stars taken and laid on the star map with the mouse
  (one on a wrong hole first and taken back), the
  statue asked before and after the obsidian is laid on the small
  statue, the crocodile's foot laid on its own (films 50, 51: the
  serpent), the serpent asked (the feather), the web's second round (the
  grasshopper, the second spider) and the grasshopper given to Chac
  (event 8), the third round (the feather laid, the sword, its blow on
  the big spider: film 48, the skull),
  the skull given to the serpent (film 52: the soul)), a save and a load
  in Xibalba through the menus, the way back with the soul (the bat,
  `BackToS27`, the priestess, the king: film 55, Yucatán's mandala,
  Tibet's view 7) and Yucatán's mandala laid on its zone, the game
  left in Tibet with the three puzzles' end variables set and every
  puzzle function of Xibalba a player reaches seen to run. Every
  character is asked about everything he offers at each step; the
  dialogs of chapters 25-41 it plays are 101-123, 125, 129, 132, 134-136,
  138-143, 145-167, 169-176, 184-186, 190-202, 204 and 210 (168 over film
  55; the others belong to a click on a spider, which the rounds avoid,
  187-189, to the canoe started and not won, 208, or to the priestess's
  and the bat's answers at other stages; 144 does not exist). The web's
  rounds are those its golden plays (`tests/golden/web.txt` section F),
  each move clicked once the spiders stand, the screen's centre off them.
  Every chapter it goes through is left by one of its own `chapter=`
  lines, no world is refused, no puzzle hook is noted (each
  runs: `Event::PuzzleRan`), and every `/set` line of
  chapters 25-41 it reports is one the original runs. With
  `ATLANTIS2_PNG_DIR` set it writes its screens (`yucatan-*.png`,
  `xibalba-*.png`, `pz-web-*.png`). `tests/xibalba.rs` also
  runs every Xibalba chapter's `/INIT`, enters every view of the four
  places with its hooks, plays the click hooks (the canoe's view taking
  the click, then the canoe started; a star laid on the map), moves
  along every link (the web's only with a transition video), plays the
  canoe with the mouse to its first and second wins and quits one with
  Escape, checks it at 800 x 600, plays the web's first round with the
  engine's clicks, plays all 34 dialogs the
  chapters and the web start (171-202, 204, 208), checks the subjects,
  objects, musics and films on disc 4 and the place sounds, and loads a
  game saved in the statues' clearing and one saved in the web.
  `tests/hd.rs` checks Xibalba's four places, and the star map with its
  seven stars drawn, with the HD mode as the others (the 640x480 frames identical pass by pass, the HD view's
  colours the panorama's). Not checked against the original running
  Xibalba (Wine / Win98): the pictures, the place sounds' mix, Chac's
  events' timing on screen.
- **The space-travel hub** (`planetes.wam`, chapter 83, prefix `PL`;
  its panoramas, videos, music 39 and films 200 and 201 are on every
  disc): the world is kept (no `monde` line; the objects bank and the
  texts stay the traveller's). The shaman's balls (chapter 75's subject
  `SHAMAN`: `BOULE_SHAMAN` and one per world, moved to worlds 1-3) open
  the ball overlay; a click on the zone the ball names (Tibet's view 4,
  `ilepoete.wam` / `ilepoete2.wam` view 70 / 170, `yucatan.wam` view 22,
  `miniature.wam` view 16) sets `SpaceTravel`, whose sections in chapters
  20, 25, 56 and 75 play film 200, load the hub (view 1) and its
  chapter, with `SourceWorld_SpaceTravel` and, the first time from that
  world, `TravelXXDone` and one more `SpaceDeep`. Chapter 83's `/INIT`
  disables the move from view `SpaceDeep` to the next (1..4) and enables
  those before it; 0 is the scripts' trap (a fatal error, as the
  original's). Each move's departure section names its sound
  (`TrajSound`), played with the video. In view 4 the four balls become
  the four crystals, once. View 1's zone 10 is the way back: film 201,
  the source world's place, view and chapter (Ireland's second island
  once `flag70` is set). View 5's last zone (value 77450, no view) is the
  end: `monde=4`, the music stopped, films 68 and 66, the credits
  (`credits=1`: the menu loop's credits page, a resume point left), then
  film 99 and `exit=1` (the game quits). A click or Escape in the credits
  quits at once (the menu's key action), without film 99, as the
  original. Two view records have no panorama on any disc: 10 (the way
  back's destination, which the departure section leaves before the
  move) and 11 (a record no zone leads to).
- **Shamballa and Atlantis** (world 4, disc 4; chapters 78, 80-82 and
  201; `voiles.wam` loaded by chapter 75's crystal (its section needs the
  six `pose*` flags and `flag261` = 0; with `flag261` = 1 the crystal is
  the hub's last trip), `rhea.wam`, `annulair.wam`, `atlantis.wam` loaded
  by chapters 78, 80 and 81, and reached by the links of `rhea.wam` view 3
  and `annulair.wam` view 5): `voiles.wam`'s six move zones of view 1 are
  the fireflies (each departure shows its firefly and starts the zoom;
  the zones lead to views 1..6, of which only view 1 is in the place: a
  move's end without a view runs FUN_0045a630, which in `voiles.wam` sets
  the field of view back to 76° and, the puzzle won, sets
  `Puzzle_Lucioles_AutoWin` and scans: film 62, `rhea.wam`). The vortex
  (`TOURBILLON`, click kind 3) leads back to Tibet's view 10 before the
  win, to Rhea after. Rhea (view 6) answers seven subjects; the shadow's
  (`OMBRE_SHAMB`) opens the link of view 3 (film 67, the ring). The ring
  (`annulair.wam`, 16 views round, `ZoomPsychoStart` on every move): its
  sixteen objects (`*_LA`) are taken by a click, nine characters answer
  a click with a dialog (399-407); `ETOILE_LA` in hand on view 5's stone
  (`ZONEPOSEETOILEPIERRE`, a link of type 2) is the way to Atlantis (film
  63; the sixteen objects leave the bag); without it the departure is
  aborted. Atlantis (chapter 82, `EnergieJoueur` = 10): views 1-18, the
  sunken crystal (`CRISTAL_ENGLOUTI`) in view 18. Its ends are the octopus
  fight's: the hero's death (chapter 201: film 64, view 8 and chapter 82
  again) and the octopus's (chapter 200: film 65, Tibet's view 7, chapter
  75, `flag260`, whose section plays dialog 372, counts a trip and sets
  `flag261`). Three of Atlantis's view records have no panorama on any
  disc: 802 and 810 (they hold the octopuses' and the plankton's
  animations, which the fight loads) and 19 (a destination of view 18
  that no zone leads to). Of the transition videos of the four places
  only `rh001002.hnm` is on a disc: the other moves are cuts, as in the
  original (whose video start fails the same way).
  **The fireflies** (`engine/shamballa.rs`, `Engine::fireflies_click`,
  catalogue row 17): the dispatcher's `SH` branch (`shamballa_click_hooks`:
  `SH` view 1, any case, zone types 1 and 2) runs FUN_00495210, which
  does nothing for a type 2 and, for a type 1 of value v in 1..6, adds 1
  to `NbLucioleAllumed` and stops the turn's speeds; then, whatever v, it
  compares the count with `OrdreMandala<t[v]>` (t the byte table
  `FIREFLY_MANDALA` @ 0x005e1d38: 1:4, 2:1, 3:2, 4:5, 5:3, 6:6, read
  first the count, then the rank) and, equal at the count 6, sets
  `Puzzle_Lucioles_Fini`; then it runs `(NewSound=300)`, whose
  `sound300.apc` is on no disc (it plays nothing; `Event::FireflySound`
  notes it). Only the sixth click is tested: the firefly of the mandala
  laid last in Tibet wins, whatever the five before; the count is reset
  by chapter 78 only (its `/INIT` and the vortex's section), so after six
  wrong ones the vortex back to Tibet and the crystal laid again are the
  way to try again. A value outside 1..6 (no zone has one) warns and
  ends on `DefName_GetIdName`'s fatal error, the name read around the
  table not being a variable (`OrdreMandala%d` of the signed byte @
  0x005e1d38 + v: `OrdreMandala0` for 0 and 7, `OrdreMandala40` for 8).
  The port has the executable's bytes 0x005e1d28..0x005e1dd8 (v in
  -16..160); for a v beyond them, the byte the original reads (another
  string, the `.data` it writes at run time, or an unmapped address) is
  unknown to the port, whose message names the byte's address instead. The click is not consumed: the move goes
  on; the win's move end (a firefly other than view 1's) runs the
  automatic way on (film 62, Rhea), a win on view 1's own firefly waits
  for the vortex. The puzzle draws nothing of its own (each lit firefly
  is chapter 78's `showObjet`). `tests/fireflies.rs` compares the click
  alone (every type, value, count, the turn's speeds), whole games (the
  720 orders for six placements), the move end under both control words,
  the place test, the dispatcher, and the clicks played in the place
  with chapter 78's lines, with the original's
  (`tests/golden/fireflies.txt`); `tests/flow.rs`
  `shamballa_s_fireflies_with_the_mouse` plays a wrong order, the vortex
  back to Tibet, the crystal again and the win with the mouse. Not
  checked against the original running (Wine / Win98): the pictures of
  the lit fireflies.
  **The octopus fight** (`engine/octopus.rs`, the original's module
  `pz_poulpe`, puzzle mode 6) runs: the entry in every `AT` view 1-19
  (the crosshair `viseur.spr`, the camera's reset, the records), the
  tick once per warp frame (the view's yaw in four sectors, the
  countdowns, the strikes at the tentacles' frame 44, their blows at
  frame 62 with the shake and `EnergieJoueur`, the shots with
  `CRISTAL_ENGLOUTI` in the bag, `BigTenta<k>Died`, the two `chapter=`
  ends), the cursor in the warp draw instead of the centre marker
  (`CentreDraw::Crosshair`), the quit (also in a load's reset). As in
  the original: only view 16's big octopus is ever loaded (the module's
  table enables no other: the small octopuses of the other views, their
  death and `PoulpeWarp<v>`, are dead code, and their files are on no
  disc); every `AT` view entry and the quit turn the view to 90° minus
  the yaw it had and level it (the reset's `AngleWarpXNow` given the
  read-back yaw); the crystal's bag entry is put in world 123 at every
  tick in Atlantis (gone from the bar); the countdowns, the blinks and
  the shake count warp frames, which the original does not pace (the
  port: 60 a second). The port's only difference: a tentacle's file
  missing from every disc gets no slot (the original writes its frame and
  slot pointer one slot before the table; the game's data have every
  file). `tests/octopus.rs` checks the original's golden row by row
  (`tests/golden/octopus.txt`: the module's strings, floats, doubles,
  roll table and entities against the port's constants, `random`, the
  sectors, the entry per view, the shake, the tick on 76 states, the
  cursor, the dispatcher run on the golden's view names, the quit and the
  port's puzzle reset with the functions they enter, four fights pass by
  pass, the files and the crosshair drawn). Not compared: view 19's entry
  (no panorama on any disc), the puzzle tick with the pause byte (not in
  the port), and in the reset's rows the other modules' functions, which
  the golden's harness stubs (the test checks that the port's reset
  enters them in the original's order, the grids' leaves and the turtle
  ring's, the canoe's, the web's and the souls' quits, and that the
  web's, the ring's and the souls' clear their modes 1, 2 and 3; what
  the load's reset ports of the canoe's quit is told in the Saves item
  below).
  `tests/flow.rs` plays the fight with the mouse, lost then
  won.
  `tests/endgame.rs` runs every chapter's `/INIT` (and the trap), enters
  every view of the five places with their hooks, plays a firefly's
  move and its end, the fireflies won and the automatic way on, the
  vortex both ways (the second after a win on view 1's firefly), Rhea's subjects and the refused and opened link, the ring's
  rolling move (the direction kept, the roll undone, 76° after), a
  character's dialog, the star taken and laid (refused without it), the
  octopus fight's two ends, the hub from each world twice (the first trip
  counted once) and back, the hub's moves with their sounds and the
  crystals, the end (films, credits, film 99, the quit; a click in the
  credits), every dialog the chapters start (391-407, and Tibet's 372),
  the subjects, objects, musics and films on their discs, and saves in
  the four places and the hub; `tests/script.rs` compares every `/set`
  line of chapters 78-201 with the original's
  (`tests/golden/scripts_worlds_endgame.txt`, 209 rows, the trap's key
  written `{trap}`, compared up to its fatal error: the harness goes on
  where the game quits); `tests/flow.rs` `the_end_of_the_game_with_the_mouse`
  plays it with the mouse from Tibet (the three worlds' ends written as
  their scripts leave them; the fireflies lit in the mandalas' order),
  and `the_whole_game_with_the_mouse` plays **the whole game** with the
  mouse only, from the start-up intro and a new game to the end credits
  and the quit (Tibet, Ireland with its ball on the poet's island, Tibet's
  ball, China with its ball on the way back, Yucatán with its ball, the
  fourth first trip making the crystals, Xibalba, the six mandalas laid,
  Shamballa, Rhea, the ring, Atlantis, the hub's last trip; about 4
  minutes in release, 160 027 passes of 16.68 ms): every chapter the game
  goes through is left by one of its own `chapter=` lines (Atlantis's 82
  by the octopus fight's two ends), every puzzle function a player
  reaches runs, no hook is noted as not ported and no world refused, and
  every `/set` line reported is one the original runs; `tests/hd.rs` checks the hub, the fireflies'
  view, Rhea, the ring and Atlantis with the HD mode as the other places,
  and the HD view following the ring's roll. Not checked against the
  original running (Wine / Win98): the pictures, the roll on screen.
- **The canoe** (`canoe.rs`, `atl3d/ortho.rs`, `engine/canoe.rs`; the files
  in `atlantis2-data`'s `canoe.rs`; `bat.wam` view 402, chapter 35):
  loop type 9, the only puzzle with a loop of its own. The click branch
  of view 402 (`enable_pz_pirog` = 1) starts it (FUN_0049c010(1) →
  `pz_pirogue_init` FUN_00496a60): `(flag103=1)`, then the loading (the
  six hero databases `C1`, `g1`, `h1`, `a1`, `b1`, `e1`, the camera
  made with the first, the 33 depth tiles, the squares, the waypoints of
  `traj_pirog.txt`, the orthographic camera placed and turned, the depth
  factors, the seven stones, the river, `fdpuzzle.tga`, the shuffle, the
  board's depth), the pointer at the 640 x 480 surface's centre and the
  cursor pair `interfac.spr` frame 0x28; the loop type left is kept. Each
  pass is one frame of FUN_00498ca0 with the pointer, the left and right
  click flags (cleared by their handlers) and Escape (the key code 1):
  the square under the pointer, the clicks (take, lay back, swap, turn),
  the picture (the background, the board's depth into the 3D Z buffer,
  the tiles with the pointed one at 50 %, the stone counter, the stones
  and the hero in 3D, the held tile at the pointer with its stones, the
  pointer), Escape, the canoe's step (1.5 units a frame along the
  river; at each waypoint the hero's animation by its letter, a stone
  taken with `(NewSound=…)`, a break or the end without the seven stones
  in order stopping it), and the win (`finpirogue` = 1, and the first
  time `Pirogue_JustFinished` = 1 with the scan: chapter 35 sends the
  game to `xibalba.wam` view 124, chapter 39, a later win to view 404);
  then the quit (the cursor pair cleared) and the loop type kept. The
  river (`recalc_trajet` FUN_004988a0) chains the tiles' segments from
  `X9E1` by the nearest free end, a join of 20 units or more breaking
  it. Its errors (a segment starting on neither end, no direction, no
  free end left, the first waypoint moved) and a stone's waypoint not
  found are the original's fatal error (FUN_00480cd0: an emergency save,
  then the game quits): here the rebuild stops, the puzzle quits and the
  scripts stop with the original's message, which runs the same
  reporter (Scripts, below); the game's data never reach them. Two deviations there, on
  data the game never has: the original's copy of a segment has no bound
  (a segment without its end goes on past the table), the port stops
  with a fatal message of its own; the table the original logs twice
  before the "no free end" error (FUN_00498b40) is not logged. The loop
  has no clock: one step a frame (the original's frames are
  unpaced; here one a pass of the 60 Hz loop). The 3D is the original's
  Atl3D path for these databases (`atl3d/ortho.rs`): the node tree with its
  matrix round trips, the database slots and their track keys (the
  heads' `eval_track`), the **library of textures, materials and meshes
  by name** that every load adds to and that the canoe empties at its
  start (so every hero animation draws `C1.db`'s meshes, as the
  original), the orthographic camera of mode 2, the bounding sphere and
  clip codes, the back faces against the computed planes, the
  projection, the generic face drawer (which writes only x, y and w of
  the three vertex records: the texture coordinates are what the last
  polygon left) and the rasteriser of the CPU type (the heads'), the x87
  control word as the frame leaves it. `tests/canoe.rs` replays the
  original's emulated frames (`tests/golden/canoe_0e7f_p6.txt`, the
  Pentium II's routines under 0x0e7f with `spr_p6.dll`, `canoe_0e7f.txt`
  the same with `spr_p5.dll`, and `canoe_027f.txt`, the C ones under
  0x027f with `spr_p5.dll`): the loading's values (the init's command, cursor and control
  word, the camera's fields the port keeps; the waypoints by the MD5 of
  their table, the stones' and the slots' nodes by an MD5 each, so that
  the files hold no game data), then for each of 1797 frames the state,
  the script events, the picture's, the Z buffer's and the held tile's Z
  buffer's MD5 (and whole rows with pixel samples for chosen frames), a
  run quit by Escape, the win's frame count and variables and the cursor
  after the quit; all bit for bit; and the fatal errors on changed
  waypoints. At 800 x 600 the canoe draws on the
  640 x 480 surface, enlarged; with the HD mode on its frames are the
  original's and no HD layer is made (the front end enlarges the frame).
  The pointed tile at 50 % is drawn as `spr_p6.dll` draws it, the
  library a Pentium II loads (the reference run), or as `spr_p5.dll`
  does (its own run, both bit for bit). The texture coordinates the
  generic face drawer never writes (the rasteriser's vertex records
  @ 0x006e1520: the first polygon reads what the last one drawn before
  left there, a dialog's head in the game, and each set-up scales them
  again, to the float's largest value or infinity within a polygon or
  two): the port starts from zeros; the original run with four other
  sets there draws the same first frames, under both routine sets, and
  so does the port (`tests/canoe.rs`, golden `canoe_records.txt`; review
  L38). Not drawn by the port, and reached by no shipped file or frame
  (`tests/canoe.rs` checks both: every material opaque and with its map,
  no face left out in any frame): a transparent material's faces, a
  face across the near (1.5) or far (20000) plane, a face without a map;
  each is logged. Not reproduced: the held tile's depth where it falls
  outside the 640 x 480 buffer, which the original writes past its own
  allocation (the pointer @ 0x00659b58, no clipping, FUN_004990f0): with
  a tile held and the pointer above about y = 57 to 93 or below y = 421
  to 423 (by tile: its depth's offset and height), what that overwrites
  (or whether it faults) is the system heap's; the port drops those
  writes (review L40).
- **Two Atl3D paths.** The canoe's and the web's 3D were read and ported
  each for its own puzzle and checked on its own frames: `atl3d/ortho.rs`
  (databases, the orthographic camera, the generic face drawer) and
  `atl3d/warp.rs` (models over the panorama with the warp camera, the
  Pentium II routines, the Atl3D Z buffer), side by side under `atl3d`,
  both on the heads' helpers (`head.rs`: quaternions, tracks, node
  updates). What both go through in the original (the `.db` loader's
  face planes and bounding values, the node updates) is written twice;
  joining the two is a clean-up not done yet. Each has only what its own
  puzzle's files and frames reach (review L39): `ortho.rs` the
  orthographic camera (mode 2) and the C transform (@ 0x004d00a0)
  whatever the CPU, the generic face drawer (@ 0x0042d020: the texture
  coordinates its records keep, above), no light; `warp.rs` the warp
  camera (mode 1), the Pentium II routines and their `Opacity` twin, the
  face drawer @ 0x004380b0 / @ 0x00432150 with the first texture
  coordinate set; neither has the deferred transparent faces
  (FUN_00429700's 2, drawn by EndScene @ 0x0042bda0), the near and far
  clipping (@ 0x004380b0's Sutherland-Hodgman, which interpolates both
  texture sets), a second or third texture-coordinate set, or the
  lights. No file of `pz_pirog` or `pz_araig` has a transparent or
  unmapped material or a second set, and no frame a face across a plane
  (`tests/canoe.rs`, `tests/web.rs`): a file that had one would be drawn
  without those faces, logged.
- **The spider's web** (`engine/web.rs`, `toile.wam` views 198-265,
  chapters 35 and 38; the module `pz_araig`): 65 nodes, views 201-265,
  four rings of sixteen and the centre, their positions read from
  `toile.vue` and their graph the views' destinations. The entry of view
  198 (@ 0x0048f530) loads the stage's 3D models (`atl3d/warp.rs`) and sets
  the puzzle mode 1; in it every entry runs the web's (@ 0x0048f9a0): a
  node loads the round (the creatures placed), the prey's node takes it
  (into the bag, into the hand the frame after), 199 or 200 leave it
  (the stage's `finaraignN` with the prey). At each arrival the spiders
  take a step (@ 0x004905c0, the chase @ 0x004908d0: the nearest node to
  the player or to the centre, or the next node of their ring towards
  the player's sector, by rings and sectors) and walk it frame by frame
  (@ 0x00491670, the puzzle tick: 0.02 of the edge and 0.07 rad of turn
  a warp frame); a spider ending on the player's node, or walked into,
  attacks, and at its attack's end the round is lost (the warp's draw,
  @ 0x00491b30: film 46, the prey taken back, the player put on 199 or
  200). A move click is taken while a spider walks or turns
  (@ 0x0048fdd0); with the feather in hand it lays it (the big spider
  turned back once), from 247 to 248 with the sword in hand it is the
  blow (film 48, four steps held); a click on a spider (its quads around
  it, @ 0x00491e40, picked at the screen's centre @ 0x00458fe0, before
  the zone's own click @ 0x0049caf2) asks about it (dialogs 187-189) or,
  with the sword, strikes it; with the centre on those quads the cursor
  is the character cursor, frames 25..39, instead of the zone's (the
  warp draw's FUN_00491450 @ 0x0045aa65). No randomness. The creatures are drawn over
  the cube, under the cursor and the marker, by `atl3d/warp.rs`: the scene's
  objects posed by their tracks at the model's frame, the pipeline with
  the warp camera (76°, near 1.5) and the Pentium II's rasteriser, the
  prey and objects through its `Opacity` twin (black texels not drawn).
  The face planes come from the scenes' per-face normals (version 5),
  32-bit maps are read as 24-bit ones. A save made in the web loads in
  view 198 with the stage's variables from the prey in the bag
  (@ 0x0048f450); the reset quits the web. The caught words (the
  caterpillar, the grasshopper, the skull, the sword, the lure, the
  feather) are in no save and the quit leaves them, as the original's
  does: the round's loading sets the stage's own again (FUN_00490260),
  but the exit's chain of stage tests reads the later stages' too, so a
  save of an earlier stage loaded after a later stage's round in the
  same run wins those stages with it (stage 1 won and left: `finaraign1`,
  `finaraign2`, `finaraign3`, the stage 4), in both (golden C, `reload`
  and `reload-win` rows: a load in each stage, the way back in, the
  prey, the way out; review L42). A `vue=` line lends the
  interpreter to the view's entry, so that the web's commands run inside
  it as the original's re-entrant `RunOneCommand` runs them (the exit by
  chapter 38's `vue=199`). With the HD mode on, the creatures are drawn
  again over the HD view by the same pipeline with the camera scaled,
  and the HD picture stands for the 640x480 frame with them (its base),
  so that the front end shows them at the HD size (`tests/hd.rs` checks
  what it composes).
  **Checked** against the original's code run under emulation
  (`tests/golden/web.txt`, `tests/web.rs`): the data and models as
  loaded, the step for every node pair, the entries, exits and load,
  the clicks, 2677 frames of passes, four rounds won from view 198 and
  20 frames drawn, bit for bit, and in them every object drawn (its clip
  codes, eye, vertex codes, face bytes and the used vertices'
  projections). The objects' second texture-coordinate channel (bit 1
  of the flags, from @ 0x004d6210: unset for the first object drawn in
  14 of the 20 frames, set for every other one; what sets its source
  between objects is not read) changes nothing: the face drawer's
  unclipped path, the only one the web's faces take, writes the first
  set alone into the rasteriser's records (`DAT_006e152c` /
  `DAT_006e1530`); the second is read only for deferred transparent
  faces and by the near and far clipping (review L41). Neither is
  reached: every material of the web's models is opaque, and no face
  crosses the near (1.5) or far (100000) plane in any pass of the
  golden's rounds, attacks, strikes and wins, the creatures looked at in
  every direction of the game's field of view (`tests/web.rs`
  `no_face_crosses_the_near_or_far_plane`: in about 450 passes a creature
  comes nearer than 1.5 to the eye, beside or behind it, never in view;
  review L40); such a face would be skipped and logged. **Not ported**:
  the C variant's own rasteriser (the C variant draws the creatures with
  the Pentium II's routines). Not checked against the
  original running the web (Wine / Win98): the pictures on screen, the
  pace (the original's frames are not paced).
- **Maya counting grids** (`engine/grids.rs`, `pyratez.wam` views 55, 64
  and 75; chapters 31, 32, 34): each grid is 16 cells in four groups of
  four (cells 4k..4k + 3: the tests read only i mod 4; where a group lies
  on the screen is not read), a 16-digit string (cell i is digit 15 − i;
  save entries 21, 23, 25, `0000000000000000` at start-up, kept in the
  save's bytes the engine reads in place, as the module's states of
  entries 20, 22, 24), each digit the marbles in the cell. In a group the
  first cell takes 1..5 marbles, each next cell only when the one before
  holds five, the last at most four (@ 0x004935c0, @ 0x00493590) [inferred
  from that rule: a group is a Maya digit, bars and dots]. The grid is the
  frame list of `SPW_BASE5A` / `B` / `C`'s slot (80 frames, 5 i + n − 1
  for n marbles in cell i); the marbles in hand (0..5, not saved) are the
  hand pair's frame n − 1 of `spr\sprboul.spr`, a third bank of the hand
  pair (`HandBank::Puzzle`) drawn at the centre like an object. The entry
  (@ 0x00492f60, 0x00493070, 0x00493100) keeps the slot's id, resets the
  digits when `resetmayaN` is 1 (and sets it back to 0; `resetmaya3`
  resets grid 2's, a slip no chapter reaches), draws the grid (@
  0x00492ff0: the bank loaded, frames 0..79 out of the list, one frame per
  non-empty cell in, the puzzle mode 7) and sets the module's state 1
  unless 2. A click on a zone of type 50 (@ 0x004931a0 / 0x00493490 /
  0x00493510 through the step @ 0x00493220, nothing with an object in
  hand): 0x11 one more marble (four wrap to none) and 0x12 five or none,
  both with `sound100.apc`; 0x13 and 0x14 one less (none from five); a
  cell with marbles in hand lays them when allowed and takes back what the
  cell held (a swap, `sound100.apc` replayed by its handle, which is −1,
  with a warning and no sound, before any 0x11 / 0x12 of the visit), else
  `sound102.apc`; a cell with an empty hand gives its marbles to the hand
  (no sound) when allowed. When the click changed the grid and the digits
  equal the solution (`0000000000000045`, `0000000000040001`,
  `0000155500350001`: 9; 4·20 + 1; 16·400 + 8·20 + 1): the state 2,
  `finmayaN` = 1 and `sound101.apc` on voice 2; the click scan of the same
  frame follows (chapter 34's crocodile opens there, its sound 112
  replacing 101). The mode 7's tick (@ 0x00493660, every warp frame) sets
  the hand pair from the marbles while `OBJETENMAIN` is 0. A move zone of
  the grid's view runs its leave (@ 0x00492d60..): the state 0 unless 2,
  `finmayaN` = 0 when the digits are not the solution, and in that view
  the hand pair emptied, the bank freed, no marble, the three sounds freed
  on voice 2, the mode 0; a load runs the three leaves first (the reset @
  0x0049bf70), so a load made in another view keeps the marbles in hand
  (not saved; only the drop and the step write them, @ 0x00492e0a,
  0x00493249..0x0049345c). Kept from the original: the mode 7 outlives a
  view left by a script's `vue=` (the marbles stay in hand), a leave with
  an object in hand empties its picture, the solved grid stays solved
  whatever is laid after. Against the original's emulated run
  (`tests/grids.rs`, `tests/golden/grids.txt`): the data; the entries per
  view, state and reset (twice: the bank already loaded); the step on
  every cell for each hand 0..5 and each digit of the cell, the one before
  and the one after (18576 clicks: the digits, the hand, the changed byte,
  the sounds, the slot's list); the other zones for each hand −1..6 and
  object, a sequence with the sound table kept, the two tests on six
  strings; the shortest wins of the three grids and a played way to the
  first (a refusal, swaps, a take back, the hand put back), clicks after
  the win, the leave, the entry again; the leaves in and out of their
  views; the cursor for each count, object and bank; the dispatchers and
  the reset; the clicks through the engine's pass with chapters 31, 32 and
  34 (the hooks, `CLICZONE`, the lines of the scan, the sounds, the state:
  the crocodile's section in the win's frame); the hand of marbles at the
  centre and its five sprites drawn; the three grids' slots drawn for
  seven digit strings and all 80 frames alone (md5 of each face, pixels).
  `the_grids_played_with_the_mouse` plays the three with the mouse (the
  centre steered onto each zone, a click), the first with a refusal, a
  swap and a take back, to their wins, the crocodile opening in the third
  win's frame (chapter 34's lines 25-33); a save keeps the digits, loaded
  in the grid's view (the hand dropped) or in another (the hand kept).
- **The figurines on the floor** (`engine/figurines.rs`, China's
  `miniature.wam`, `SS` views 1-7; chapters 55, 47 and 48): six
  figurines lie in the grass of view 13 (the objects `OB_FIG1HERBE` ..
  `OB_FIG6HERBE`, taken by a click as any object) and are laid on the six
  places of view 6's floor (the zones `SOL_FIGUR1..6`). On the floor,
  figurines 1-5 are the characters `FIGURINE1..5` and the sixth is the
  object `OB_FIG6HERBE`, each a slot with one frame per place. The state
  is the scripts' (`pos_statue1..6`, the place of each, 0 = not laid;
  `etat5statues`); the slot indexes the entry keeps (@ 0x006d18b8) are
  never saved. The entry FUN_0048d680 (every `SS` view 1-7, after the
  slots are loaded) shows each laid figurine at frame place − 1, its
  animation stopped (the slot's playing byte +0xbc cleared), and hides
  the others; in view 7 a figurine on its own place (targets
  @ 0x005e1084: 4, 3, 5, 1, 2, 6) takes the slot of its animation 2
  instead (FUN_0047dea0) and plays it from frame 0: the figurines come
  alive there, and chapter 48 makes them talk and trade the coins for
  the wheels' discs. The click FUN_0048da20 (view 6, any zone, never
  taking the click; nothing once `etat5statues` is 1 or on a zone whose
  name does not start with `SOL_FIGUR`, the place digit its tenth byte):
  a figurine on that place is taken (in hand and in the bag, the hand
  and cursor on its sprite, `(pos_statue<k>=0)`) unless it is on its own
  place, which ends the click; then a figurine held before the click is
  laid there (out of the bag, `(NewSound=202)`, `(pos_statue<k>=<d>)`),
  the hand emptied unless a figurine was taken with something held (a
  swap keeps the taken one in hand). All six on their places:
  `(etat5statues=1)` (which no chapter reads) and `AtlHnm_start("???")`,
  which opens nothing (the port's video start: no such file, the music
  back to 100 %). The slots gained the original's +0x34 (`Slot::single`,
  from the state's +0x2c at load) and playing byte (`Slot::playing`, set
  at load; a slot without it keeps its frame at the tick, @ 0x0047d82c).
  A `vue=` line runs the view entry while the interpreter is out of the
  engine: `Host::enter_view_with_vars` lends it the script variables for
  the entry's puzzle set-up. Checked against the original
  (`tests/figurines.rs`, `tests/golden/figurines.txt`: the slots and
  zones of views 1-7 and 13, the entry per view and state, the click
  along a played sequence with its swaps and refusals, the check, the
  dispatcher, the warp frame with chapter 47, the step in view 7 and the
  draws of the figurines' frames, the frame equal to the file's count
  included) and played with the mouse (the six taken in view 13, the
  walk to view 6, laid with a swap and the refusals, the walk to view 7
  with film 23, the figurines alive, the sixth's coin and the first
  figurine's dialogs 281 and 282 for its disc). Quirks kept: in view 7
  the sixth figurine's slot is always its animation 2 (a one-frame file
  loaded first), so off its place it shows frame place − 1 of a
  one-frame file, which draws nothing; the bag's byte of a taken
  figurine is its sprite; two figurines on one place (a crafted state)
  are both taken by one click.
- **Chinese chest** (`engine/chest.rs`, `miniature.wam` views 1-7,
  chapter 47): the chest `COFFRE_CHINE` has one slot in each view, one
  animated state of five frames (4 shut, 0 open), which the puzzle holds
  on frame 4 − `frame_coffre_chine`. The view entry (@ 0x004938f0, from
  the entry dispatcher for `SS` 1-7) finds the chest's slot (the first of
  its id, any kind, @ 0x00493aa0; none is the original's fatal
  `pz_coffre vue %d ! find_idx_pzcoffre(%d) introuvable`), sets the
  puzzle mode to 5 and holds the slot: its playing byte cleared, its
  frame set. The click (@ 0x00493960, from the click dispatcher on every
  zone click of `SS` 1-7, before the zone's type is read, never taking
  the click): in view 5 the chopstick's slot is found too, and on the
  zone `PRENDRE_BAGUETTE` (by its value) the counter goes up by one with
  `RunOneCommand("(NewSound=%d)", 210 + counter)` while below 4, the
  chopstick `BAGUETTE` shown at 4 (FUN_0048c610: its slot and the show /
  hide table); from 4, while `BAGUETTE_PRISE` is 0, the chopstick goes in
  the bag and in hand (`OBJETENMAIN` and the hand pair; the cursor pair
  untouched), its table row hidden (the table only), its slot made
  inactive, `BAGUETTE_PRISE` = 1; then in every view the chest held
  again. The slots now have the original's playing byte (+0xbc, 1 at
  load): the 15 Hz step moves only the active slots that play. **The
  puzzle mode** (@ 0x006d84d0, save entry 26) is engine state: 5 has no
  tick, and the click dispatcher, on the first zone click in an `SS` view
  outside 1-7 with the mode 5, clears it and runs no hook on that click
  (the wheels' first click in view 13 is lost, as in the original);
  a new game finds the start-up's 0 (the original runs no puzzle reset
  at a new game, but starts one only from the start-up's player menu).
  Three other entries overwrite the mode, as in the original:
  the turtle ring's for views 40-64 (2), the clouds' in `SS` 31 (4,
  unless `FINPERLE` is 1) and the souls' in `LA` (3); so a save made in
  the turtle room after the chest writes entry 26 = 2, and the first
  click in `SS` 31 is eaten only once the pearl is won (the clouds'
  entry then leaves a 5 in place). Against the original's emulated run
  (`tests/chest.rs`, `tests/golden/chest.txt`): the entry by view,
  counter and mode, with no slot; the click alone along the five clicks
  and their variants (types, views, the chopstick already in the bag,
  another object in hand, counters 3, 5, 7, −1, −3, `MONDE` 5, no
  chopstick slot, views entered after the show and the take); both
  dispatchers with the mode; the click handler and chapter 47's click
  scan in view 5 and then with the chopstick on the four incense sticks
  to film 23 and chapter 48; the save entry; the chest's seven files and
  the chopstick's drawn (faces' md5s and pixels); the step on the held
  chest. A game is played with the mouse from chapter 48's view 7 into
  chapter 47, the chest opened and the chopstick taken in view 5, the
  sticks lit with it back in view 6 (chapter 47's lines 44-47, 56-59,
  68-71, 80-89) to chapter 48.
- **Pearl and dragon** (`engine/dragon.rs`, `miniature.wam` view 31,
  chapter 58): a dragon (`DRAGON_NUAGE`, one animated state of 80
  frames, held on frame 50), two clouds with a pearl behind each, five
  low clouds (frame 1 raised, 0 down) and the pearl with a hole
  (`PERLE_TROU`, an object to take). The view entry (@ 0x004944a0)
  keeps the slots of the low clouds and of the dragon (the first slot of
  each id; none is the original's fatal `pz_dragon find_idx(%d)
  introuvable`), hides both pearls, holds the dragon (frame 50, its
  playing byte cleared); with `FINPERLE` = 1 it raises the five low
  clouds and stops there; otherwise it sets the puzzle mode 4, restores
  a transparency in progress (`Time_nuage_transparent`,
  `NuageTransparent`), places the low clouds from `State_nuages_bas` and
  hides `PERLE_TROU` (its slot and the show / hide table). The click
  (@ 0x00494600, zone types 3, 4, 0x32, never taking the click) needs
  the mode 4, no transparency, the dragon still and `FINPERLE` = 0; the
  zone is told by its name, byte for byte: before the first round
  `CLIC_DRAGON` starts it; then `CLIC_NUAGE_GAUCHE` / `_DROITE` set
  `Action_nuage_bas` (1 when the pearl hides on that side, `Perle_cachee`
  'A' left, 'B' right, else 2) and make that cloud transparent for 30
  frames (+0xc0 = 0x32: the slot is drawn only while the 15 Hz counter
  is odd, @ 0x0047d181..0x0047d1aa), its pearl shown when it is there. A round
  (@ 0x00494a40(1)) plays the dragon once round and hides the pearl
  after the fixed sequence `ABBAB` (`Num_sequence_dragon` 0..4, wrapping).
  Not ported: a `Num_sequence_dragon` below 0 or above 7 (only a save
  written by hand has one) gives `Perle_cachee` 0 with a warning, where
  the original reads the byte that far from its table with no bound
  (@ 0x00494a73: the module's next strings above, whatever precedes the
  table below; 5..7 read the string's zero bytes in both).
  **The puzzle mode and its step**: the mode (@ 0x006d84d0, save entry
  26) is engine state; the clouds' move zones set it to 0
  (@ 0x004945f0), and the click dispatcher clears a 5 (the chest's
  mode, from a save here) on a zone click in an `SS` view outside 1-7,
  running no hook on that click (@ 0x0049b96d..0x0049b984); a load
  runs the puzzle reset's quits (the grids' leaves, the web's and the
  octopus fight's); a new game finds the start-up's 0 (the original
  starts one only from the start-up's player menu). Every mode with a
  step runs it (`PUZZLE_TICKS`, in the original's order: the web 1, the
  turtle ring 2, the souls 3, the octopus fight 6, the dragon 4, the
  marbles' cursor 7; 5 and any other value have none); while it is not 0,
  every warp frame runs its step after the move's completion, turning or
  not (`Engine::puzzle_tick`, FUN_0049bfb0 @ 0x0045a5e8; the original
  skips it while paused, which the port has not). Mode 4's step
  (@ 0x004947b0) moves the dragon's state 1 → 2 → 3 one frame each and
  3 → 0 at a frame that finds it on frame 50, then counts the
  transparency down; at its end the pearls are hidden, the cloud drawn
  again, the low clouds raised for a right answer or lowered for a wrong
  one (above 0) with `(NewSound=%03d)` of 205 + the new count, and at
  five `FINPERLE` = 1 and `PERLE_TROU` shown; while fewer than five are
  raised the next round starts. **Timing**: the step and the 30-frame
  transparency count warp frames, which only the screen's refresh paces
  in the original (one a refresh in full screen; the port: 59.94 a
  second, half a second of transparency); the dragon's frames move with
  the 15 Hz step of the place animations. So a dragon woken by a click
  whose next two warp frames see no 15 Hz step is stopped on frame 50 at
  once, without its flight (at the port's rate, a tick every 4th pass,
  one click in two; the rounds that start by themselves have three
  frames), as the original at any frame rate above 30
  [CONFIRMED-EMULATED]; the flight gives no hint of the side anyway (one
  animation for both). Unknown: whether the machines of its time drew
  view 31 within a refresh, so how often its players saw the flight
  skipped (to settle: time `AtlWarp_continue` in the Win98 VM). The slots
  now have the original's playing byte (+0xbc, 1 at load: the 15 Hz step
  moves only the active slots that play) and the blink word (+0xc0, 0 at
  load). Not ported: an index kept from view 31 that names no slot of
  the current view (the mode 4 outliving the view: a new game from the
  menu during a flight) reads and writes nothing, where the original
  uses the record left in its table. Against the original's emulated run
  (`tests/dragon.rs`, `tests/golden/dragon.txt`): the entry by
  variables and mode, without each kind of slot; the click alone along
  its sequence and variants (names, types, values, modes, the sequence's
  wrap); the step alone through rounds, wins, wrong answers, the edges
  of the counts and the step in view 32; frames run at five rates of the
  15 Hz tick (1, 2, 3, 4 and 8 frames a tick) with a player answering,
  row by row; both dispatchers and the per-frame one; the clicks with
  chapter 58's scan to the pearl laid in the mechanism (film 26, chapter
  59); view 31's twelve files drawn with the blink; the dragon's flight
  step by step. A game is played with the mouse from chapter 56's view
  18 to view 30 (chapter 58) and 31, the dragon woken, seven rounds (one
  wrong answer), the pearl taken, then laid in view 32's mechanism from
  the bag (chapter 58's lines 19-27, film 26) to view 19 and chapter 59;
  a save keeps the transparency, the counts and the mode.
- **Turtle ring** (`engine/turtle.rs`, China's turtle room,
  `salletortue.wam` views 40-63, chapter 46): an engraved ring of 39
  frames (`ANNEAU_GRAVE`, a place animation of every view of the room)
  that the zones `TORTUE_GAUCHE` and `TORTUE_DROITE` of views 56-63 turn
  a quarter, one frame per 15 Hz tick, with sound 218. The state is the
  puzzle mode (2, @ 0x006d84d0, save entry 26), the pending turn count
  (@ 0x006d84e0, entry 28) and the ring's frame (@ 0x006d84e4, entry 29),
  kept in the save's bytes. The view entry of `CH` views 40-64
  (@ 0x0049c340) sets the mode 2 (and, when it was not 2, the frame 0),
  then holds the last slot of the ring's id (its playing byte cleared, so
  the 15 Hz SPW step skips it: `anim.rs` `Slot::playing`, +0xbc) at the
  kept frame when below its end; outside 40-64 it gives the mode 2 back.
  A click on a zone of type 3, 4 or 50 (@ 0x0049c290, from the click
  dispatcher, which never takes it) does nothing while a turn is pending;
  else `TORTUE_GAUCHE` sets the count 9 (10 when the frame is not 0) and
  `TORTUE_DROITE` −10 (−9 from frame 9), each with `(NewSound=218)`; the
  mode is not read. The warp frame runs the puzzle tick (@ 0x0049bfb0,
  `Engine::puzzle_tick`) after its moves and scans whenever the mode is
  not 0; the ring's (@ 0x0049c400) takes the frame dispatcher's 15 Hz flag
  (@ 0x00656a50, `Engine::frame_flag`: set by each tick, cleared after
  every pass) and moves the ring one frame towards a count of 0 (0 after
  38, 38 before 0), the frame kept; outside 40-64 it gives the mode back,
  and with no ring in the view it is the original's fatal error. So the
  left zone rests the ring at 0, 9, 19, 29 in turn and the right one back,
  and the ring keeps its frame from view to view and in a save. No script
  reads the ring: it is the player's aid for the turtle master's
  indications, and the room's win is chapter 46's count of arrivals (six
  indications, one an arrival in the room, the seventh arrival silent,
  the eighth in view 47: the film and `miniature.wam`). Three quirks
  stay: a click during a turn is lost; the mode, count and frame survive a
  new game (the original's puzzle reset runs at start-up and at a load
  only); view 58's water zone is of type 10, which the WAM load does not
  name, so its value stays 1 and the turtle cannot be laid from there.
  `tests/turtle.rs` checks the entry, the click, the tick, the
  dispatchers' choice, the clicks with chapter 46's scans, the arrivals of
  the indications to the win and the ring's 25 files drawn (every frame
  of views 56-63, five of the others) against the original
  (`tests/golden/turtle.txt`), plays the room with the mouse from
  `chine.wam` view 32 in chapter 43 (the meeting, the ring turned both
  ways, the turtle laid, the master asked about the tiger's home, his
  indications walked to view 47, chapter 47; the room's moves make a
  two-coloured graph, so the master is asked from view 57, an even walk
  from 47), and loads the ring from a save.
- **The labyrinth's souls** (`engine/labyrinth.rs`, `labysol.wam` views
  1-30 and `labyplaf.wam` 31-60, chapter 60): four wandering souls
  (`AME1..4`, one per corridor direction, their entity's SPW prefix
  `1a`..`1d`) whose states sit in two template views (509, 510) at a
  distance (animations 1-3). The view entry's hook (@ 0x0048df10, after
  the view's own slots) sets the puzzle mode 3, finds the view's cell in
  one of two 13 x 11 maps (@ 0x005e1184, 0x005e1214; the port keeps
  which bytes are spaces), tests every state of the place with the
  original's 20 corridor tests (open and walled cells around the cell, a
  direction, an animation, a template view; in views 1-30 the
  directions a ↔ c and b ↔ d, the floor's map turned round), drops one
  candidate at random for 3-4, two for 5-7, three from 8 (`random(n)` =
  `rand() · n / 32767`, a budget of 100 misses), loads the others after
  the view's slots, held and hidden, each with a delay (`random(max(0,
  (150 − end) · 5) + 45) + 10`, drawn again from `… + 105` while within
  44 of another soul's, ten tries). The puzzle tick (@ 0x0048eb30, every
  warp frame while the mode is 3; outside views 1-60 the mode back to 0)
  counts each soul's delay down **per frame**, then plays its passage
  once with `(NewSound=220)` and hides it at its last frame with a new
  delay and `(NewSound=221)`, a sound on no disc. A passage of
  animation 3 has its click kind cleared in the frame after it appears,
  when its frame (0 or 1) is still empty: `labyplaf.wam`'s souls, a
  character in the data, are never clickable, and chapter 60's talks
  with them never run, as in the original. The delay is kept in the
  slot's start frame, as the original does; slots now carry the playing
  byte (+0xbc) and the WAM record they were loaded from (FUN_0048eae0's
  look-up). The draws are the engine's `rand`, the one the dialogs and
  the music use (seeded by each music start). With it the puzzle mode
  (save entry 26, read in place) and the puzzle tick dispatcher
  FUN_0049bfb0. Checked against the original (`tests/labyrinth.rs`,
  `tests/golden/labyrinth.txt`): every view's cell and neighbourhood,
  every view's candidates in both places, the tests on 403 synthetic
  neighbourhoods, `random(n)` at its edges, the entry in all 60 views
  for three seeds (slots, delays, the generator's state after), its edge
  cases, the delay alone (the ten tries), the tick alone, the warp frame
  pass by pass, a click on a soul, the dispatchers, and the souls' 20
  files drawn; then chapter 60 played with the mouse (the door from
  `miniature.wam`, a soul's passage, the buffalo's empty form, the fox
  woman's fan read, the three demons' stamps in the fan's order across
  both places, the buffalo's answer: dialog 322, the mushroom,
  `flag173`). The place animations' hand-over (the fox woman's weighted
  states in views 20, 21 and 30) draws from the souls' generator, the
  game's one `rand`, as in the original. Known difference: a
  drop draw of `rand()` = 32767 (one draw in 32768; a view entry with
  three candidates or more drops one to three of them, drawing until
  they are dropped or 100 draws have missed: a draw on a candidate
  already dropped, or this one, is a miss and draws again) reads, in the
  original,
  the candidates' flags past their count: a word of the entry's own
  stack frame (@ 0x0048dff2, [ESP + 4 · n + 0x2c]) that neither the
  entry nor the view entry around it writes (an emulated write watch,
  2026-10-23), so it holds what deeper calls earlier in the same pass
  left there (the game's own code or the system's: DirectDraw, the file
  reads), not known for the running game; a 1 there drops nothing more.
  The port takes it as a miss (review L35: documented; settling it needs
  a debugger's breakpoint on the running game, which Atlantis II does
  not have yet). The original's fatal errors, which the data never
  reach (34 candidates, `AtlSpw_load`'s full slot table), run the
  reporter here too (Scripts, below).
- **Ogham stones** (`engine/ogham.rs`, Ireland's view 6 of
  `bigile1.wam`): fifteen places in three rows of five on a standing
  stone, the frame list of `OGHAM_SPRITE`'s slot (frame 4 k + e: place k,
  engraving e; 0xff no stone). The state is 15 bytes (@ 0x005e20dc, save
  entry 31), every place with engraving 2 at start; nothing resets them
  but a load (a new game, which the original starts only from the
  start-up's player menu, finds them at their start-up values; as the
  original's does). The view entry (@ 0x00496020) keeps the sprite's
  object index, takes frames 0..14 out of its list where there, and adds
  the 15 bytes in order, so that list byte k is place k. A click on a
  zone of type 3, 4 or 50 with `COUTEAU_AILILL` in hand (@ 0x004960a0,
  from the click dispatcher, which never takes an Irish click) acts by
  the zone's value: 99 compares the bytes with the target (@ 0x005e20ec:
  two stones with engraving 0 in row 0, five with engraving 3 in row 1,
  none in row 2) and, when equal and `FINOGHAM` is 0, sets `FINOGHAM` = 1
  with no scan (chapter 15's click scan of the same frame then plays film
  3, shows the ogham stick and goes to view 106); 16, 17, 18 turn a row's
  engraving (the first place's frame + 1, through @ 0x0047ca50, wrapping
  within the four; the row's stones take it, + 4 a place); 1, 6, 11 bring
  back a row's first stone with engraving 2 when it and the next are
  gone, or take it when the next is gone; 5, 10, 15 take a row's last
  stone or bring it back as the previous place's frame + 4, whatever that
  is; the others (2-4, 7-9, 12-14) bring a stone back next to a stone on
  its left or take it when the place on its right is empty. Every value
  from 1 runs `RunOneCommand("(newsound=4)")`; the list and the bytes
  change together. Its move-zone hook (@ 0x00496080) clears the cursor
  pair. Against the original's emulated run (`tests/ogham.rs`,
  `tests/golden/ogham.txt`): the entry on fresh, stale, two and no slots;
  each zone value from the start and with no slot; every reachable row
  state with its six moves (66, 71 and 71 states, 332706 in all), found
  again by the port's own breadth-first search with the golden's checks
  and independence sample, and the shortest solution (11 clicks, the
  same path); the win and the checks after it; the dispatcher's choice
  by zone type, hand and view name; the drawing of nine lists into six
  faces (md5 of each face, pixels). `the_ogham_stones_played_with_the_mouse`
  plays it from chapter 3's view 7 with the knife in the bag: the walk to
  view 6 (chapter 15), the knife picked from the bag bar, zones 99 and 17
  on the start's bytes (golden G: no win, nothing run), each of the 11
  clicks checked against the original's move, a save and a load, zone 99
  with the stick already in the bag (golden G: `FINOGHAM` = 1, nothing
  run), the save loaded again, zone 99: `FINOGHAM` = 1, chapter 15's lines 16-19 (the original's, golden
  section G), film 3, view 106 with the stick shown. Kept from the
  original: the last place brought back from an empty previous one gets
  frame 3 (row 0's first place), a row turned while its first place is
  empty takes row 0's frames, sound 4 on every click, the clicks use the
  index the last entry kept. Not ported, as no data reaches them (view
  6's zones have the values 1-18 and 99): the generic branch on a value
  of 19 or more other than 99 (the original writes byte 0x005e20db +
  value with no bound, into the target @ 0x005e20ec and what follows,
  and from value 128 reads list bytes past the list's 128, the slot's
  next fields and the next slot's record: the port only logs the write
  and reads 0 past the list), and a click with no `OGHAM_SPRITE` slot
  (the original edits the record past the last slot, and the edit stays
  for the next click: the port edits a zeroed list it then drops).
- **Blackbird songs** (`blackbird.rs`, `engine/blackbird.rs`): the poet
  `POETE_ASSIS` of `ilepoete.wam` view 73 (chapter 20) asks which of five
  blackbirds sings the song he names. The view's entry (@ 0x004958f0)
  loads the two answer sounds `merlem.apc` (wrong) and `merleb.apc`
  (right) into the sound table the place sounds use (50 entries, a
  handle being an entry's index), resets the counter and the five song
  handles, draws the five songs (1 + `random(10)` each, drawn again while
  equal to an earlier one, @ 0x004959a0; `random(n)` = `rand()` · n /
  32767, so n itself when `rand()` = 32767, @ 0x004958c0), sets the
  cursor pair `interfac.spr` frame 40 and the pointer at the centre. The
  game's click (@ 0x00495ae0) is the first thing of every click in that
  view, whatever is open (@ 0x0049ca8e). A click on the poet opens his
  subject menu (three subjects) and, as he is `CLICPERSO` with
  `FINMERLE` = 0, sets mode 1; a subject clicked with the pointer on the
  game's own three-row grid (one column of 62-pixel cells from (419,
  149): 15 pixels off the menu's cells, both far edges included) starts
  a round: the right bird drawn (`random(5)`), the five songs
  `merle<n>.apc` loaded (each old handle freed first, which stops voice
  2), the poet's question `(dial=89 + song)`, mode 2, the pointer at the
  centre. In mode 2 the warp draw shows the five birds (frames 26..30 of
  `sujeire.spr` centred on (475, 205 + 62 k), their rings) instead of the
  subjects, and the bird under the pointer sings on voice 2 whenever
  voice 2 is free (@ 0x00495a70). Any click then answers (the subject
  menu's answer turns mode 2 into 3 and leaves the click to the game,
  @ 0x0045ab69..0x0045ac72): the bird under the pointer against the
  right one, `merleb.apc` and the counter + 1, or `merlem.apc` and the
  counter back to 0 (a click outside the birds is wrong too); three right
  answers in a row set `FINMERLE` = 1, which chapter 20's click scan of
  the same frame turns into film 14, the standing poet and dialog 73.
  Leaving by a move zone (@ 0x004959f0) frees the sounds (stopping voice
  2), sets the music to 100 % and clears the flag (@ 0x006d2751) that
  keeps the cursor choice off during a round. The mode is neither saved
  nor reset by a new game or a load. The quirks are kept: the subject
  menu's edge column chooses a subject without starting a round, and the
  mode stays 1 with the menu closed, so the next click with the pointer
  on the grid starts a round; `random(5)` = 5 makes the question read
  the right sound's handle as a song (dialog 89 + handle, or a fatal
  error past 10); a song 11 has no file (a fatal error). At these fatal
  errors the original makes its emergency save and quits (FUN_00480cd0);
  the port does not: it logs the error and stops the scripts, and the
  round goes on with the other songs. The draws share the engine's `rand` (seeded by the music's start and
  the dialogs, as in the original; the original's place animations draw
  from it too, here they have their own). Against the original's
  emulated run (`tests/blackbird.rs`, `tests/golden/blackbird.txt`):
  `random` for every `rand()` output, the songs from 22 seeds, the entry
  on five sound-table states, the click in every mode (the poet test,
  the round's grid and right bird for each `rand()` boundary, every song
  value, the answers for each right bird, pointer and count, the
  `random(5)` = 5 case on three table states), the song under the
  pointer, the bird menu's draws, the leave, and 58 warp frames of a
  game with chapter 20 (the menus, the songs, the answers, a wrong one,
  the edge column, the win with its film and dialog) pass by pass, with
  their sprite draws, scans, sounds, the click flag and the cursor; and
  a game played with the mouse by ear from chapter 20's arrival on the
  island to the standing poet's first subject (dialog 64). The handles
  are those of the one sound table the place sounds, `NEWSOUND`, the
  films' and moves' tracks and the puzzles share (Sound, below), so a
  `NEWSOUND` entry the original leaves loaded shifts them as it does.
- **Worlds:** Tibet (`tibet.wam`, world 5), Ireland, China, Yucatán,
  Xibalba, the space-travel hub, Shamballa and Atlantis (above) are
  ported. A `changewam` of the scripts to any other place (Ireland's
  `demo.wam`, chapter 1's, whose panoramas are on no disc and which no
  chapter reaches, or `sans_nom.wam`, the one place file no script and
  no link names) is
  refused: where the original loads it (a place it cannot load is fatal
  there), the port notes it (`Event::WorldNotPorted`), ends the section
  at that line, sets the world back to the current place's (`Interp_SetMonde`: the
  cursor, the objects bank, the texts) and runs the per-view reset of the
  view the game is still in (the hand emptied, as the section's `vue=`
  would), without entering it again. What the section did before stays:
  the flags, the bag, the film played, and the music its `stopmusik`
  stopped (no music until the scripts start one: the original's
  `startmusik` of the same track does nothing either). Clicking the laid
  boat again asks for the trip again (chapter 75's second-trip sections).
  A save whose place is not ported is refused before anything changes.
- **Bag** (`bag.rs`, `engine/ui.rs`): the bag is the scripts' table (90
  entries of sprite, object, world; `sacados`, the take of an object
  sprite, `ChangeObjectWorld`), the object in hand a (bank, frame) pair
  beside the cursor's, `OBJETENMAIN` the object's id. An object's sprite
  is its first `defnames.con` parameter, a frame of the current world's
  objects bank (`objeire`, `objyuc`, `objchine`, `objshamb`, `objtibet`;
  `objyuc` for world 6; `objeire` from start-up until the first
  `monde`). The right button in the panorama opens the bar (`interfac.spr`
  frame 0 at the bottom, the pointer frame 40 at the screen centre; the
  mouse then moves the pointer, one pixel per count, and no longer turns
  the view) and closes it (the hand emptied, the cursor pair kept). The
  bar shows the entries of the current world only (6 counted as 2), eight
  cells of 80 pixels at 640 wide (ten wider), from the first shown entry,
  which a take moves to the end; the pointer within 10 pixels of the
  right edge (5 of the left) and in the bottom 80 rows scrolls one entry
  per 0.1 s; over a cell the object's name of `Messages.txt`
  (`[ObjectNameList]`, the keys upper-cased, a repeated key keeping its
  last name, a missing one an empty text; the original's tokenizer: every
  line of the block is an entry, the name the rest of the line after the
  blanks, its trailing blanks kept; `atlantis2_data::messages`, against
  the original's loader run on the installed file and on a synthetic one,
  `tests/input_ui.rs`) is drawn in
  `AtlFT_POPUP` (10 points) centred on the cell, kept on the screen, its
  top at H − 70, black one pixel down and right then white; a click in
  the bottom 80 rows on cell x / 80 puts its object in the hand and the
  cursor, sets `OBJETENMAIN`, stops the turn, uses the click and closes
  the bar. While the bar is open the centre draws nothing, the cursor is
  not chosen, no sprite under the centre is recorded (FUN_0045b040 @
  0x0045b0cd), so a click takes no object, sets neither `CLICOBJET` nor
  `CLICPERSO`, moves nowhere and runs no click scan; and the warp frame
  runs neither the mouse look nor a move's turn step nor the zone pick
  under the centre (`AtlWarp_continue` @ 0x0045a3b0..0x0045a3ea, also
  while the subject menu, a dialog or a full-screen overlay is open): a
  move's turn waits under the open bar and goes on when it closes
  (`tests/ui_fixes.rs`, against the original run under emulation). The
  zone under the centre is still picked on every mouse move: the motion
  callback (@ 0x0040c420, its end @ 0x0040c4df) picks it in every loop
  type whatever is open, so after a view entry under the bar it follows
  the camera at the next move.
  `cinema=` closes the bar (its flag only, @ 0x00481d4e). The object in hand is drawn at the screen centre under the
  cursor (hand bank set and frame ≥ 0, frame 0 included), and right after
  a take or a pick the cursor shows the object too until the next cursor
  choice. The world change empties the hand pair but keeps `OBJETENMAIN`;
  the per-view reset empties both but keeps the cursor pair; removing an
  object from the bag keeps it in the hand. Special objects: the dowsing
  rod (`BATON_SOURCE`: `baton.spr` at (W / 2, H − 240) swinging between
  frame 0 and `NEARW77` − 1, one frame per panorama frame, `SOURCIER` = 1,
  the hand empty; put away when the bar opens or `NEARW77` = 0); the
  forms, the fan, the ring and the space-travel balls (`BOULE_SHAMAN*`)
  open an overlay at the screen centre (`form.spr` with the stamps of
  `essai_laby1..3` or the symbols of solution row `soluce_laby` through
  the executable's frame table, `anneau.spr`, the ball's own bank centred
  by its size) that puts the object, the hand and the cursor aside; the
  forms, fan and ring stop the mouse look, the ball does not: it
  animates while the zone under the centre is the one its third
  parameter names (one frame per panorama frame), and a click there sets
  `SpaceTravel` = 0 then 1 and runs a scan (chapter 75 then plays film
  200 and goes to chapter 83 for Tibet's ball); any other click gives
  the object back and closes the overlay. The parchment (`PARCHEMIN` in
  view 10 of an Irish place) needs a byte (@ 0x006d05f0) that no code of
  the original writes: it never opens, here neither. The bag's model,
  the takes of Tibet's boats, the bag and hand keys, the visible counts,
  the scroll to the end and the centre draw of hand and cursor are the
  original's (`tests/objects.rs` against its emulated run); the bar's
  frame, scroll, names, pick, the overlays and the dowsing rod follow its
  code as read (no emulated golden of them yet) and are run with the
  game's files in the same test file. Not known: the text's two
  colours (the calls pass 0 and −1, taken as black and white as for the
  subtitles); the frame of a stamp or symbol whose value is outside the
  executable's table (the original reads past it; the port draws
  nothing). The bar scrolls one entry when more than the float 0.1
  (0.10000000149 s) has passed since its last scroll.
  The first frame after the bar closes shows its pointer frame at the
  screen centre, as the original's cursor pair still holds it until the
  next cursor choice. The main, CD and player menus set the cursor pair
  to their own pointer (`curseur.spr`, frame 0) and leave it so when they
  close: with the bar open across a menu, the bar's pointer is the menus'
  until the bar closes, and a save made from the menus records the cursor
  frame 0 (`tests/input_ui.rs`).
- **Subject menu** (`subjects.rs`, `engine/subjects.rs`,
  `script/subjects.rs`): the subjects of each character are the scripts'
  table kept as the original's memory (256 records of a count and 16
  entries {value, index, flag}; `enablesuj` appends after the count or
  re-enables, `disablesuj` clears a flag, `killsuj` moves the entries
  after it down, the one past the end included, `clearsuj` zeroes the
  count only), saved as it is. A click on a character's sprite (click
  kind 2) whose count is above 0, with an empty hand, no full-screen
  overlay and the bar closed, sets `CLICPERSO` and opens the menu: the
  cursor becomes the pointer frame 40, the mouse moves it and no longer
  turns the view, the centre shows only its marker, the cursor is not
  chosen and that frame runs no zone click and no click scan. Each frame
  draws the subjects in 62-pixel cells, columns of 4 from x = 450 (the
  first row at 366 − 62 × count below 5 subjects, else at 180; the next
  column only at entries 4, 8 and 12): the subject's frame of the world's
  `suj*.spr` (loaded by `monde`) centred on the cell's (25, 25), at 50 %
  (`AFF_SPRTRS50`, in `atlantis2-data`'s `spr.rs`) when its flag is not 1
  (the scripts disable a subject once asked), then the ring (frame 0)
  centred on (31, 31); then the pointer. A click after the draw answers:
  in the grid of `count / 5 + 1` columns of `min(count, 4)` rows from
  (434, first row − 16), edges included, numbered column by column, the
  entry there sets `SUJET` to its value and the subject scan runs (as
  `CtrlScenarIN`, going on to the next true entry while a body ends at a
  section header: the shaman's sections start a dialog); elsewhere the
  menu closes (`CLICPERSO` = 0, `SUJET` = −2, the hand emptied and the
  cursor hidden). Either way the turn stops and the click is used; after
  a choice the cursor pair still shows the pointer frame at the centre
  in the next warp frame, and `CLICPERSO` / `SUJET` keep their values
  until the dialog's end. A right click with the menu open only stops the
  turn (the original also moves the system's cursor to the window's
  centre, which is not the game's pointer). The original's quirks are
  kept: with 9, 13 or 14 subjects the last column drawn cannot be
  clicked; a click on an empty cell of the last column, or on the
  one-pixel edge after the last row or column, answers the entry the
  memory holds there (past the list, or the next character's record);
  a menu open on a character with no subject (its flag can be set with
  a count of 0: the Yucatán statue's hook does not test the count, a load
  keeps the flag) has a grid of no row, whose top line (y = 350, x
  434..496) answers entry 0, any other click closing it; asked subjects
  stay offered. The cells and the grid for every count,
  the shaman's lists along chapter 75 and the menu in the warp frame
  (opening, drawing, a right click, closing, choices that start dialogs
  and what the scripts see after them) are the original's
  (`tests/subjects.rs` against its emulated run); the same test file
  plays a game that asks both shamans by turning the view, clicking and
  moving the pointer, every question that can be asked before a boat is
  placed, then the astral journey that the scripts' key offers (placing
  a boat leaves for an unported world). Not here: the blackbird game's fixed
  menu of songs (Ireland's puzzle, the mode @ 0x006d2754 = 2), the
  Yucatán statue's hook that opens a menu (`YU` view 122). The menu's
  coordinates are constants of the code, so the original's 800 x 600 mode
  keeps them.
- **Sound:** the voices of the original (0 the music, 1 the dialog
  voice, 2 the films' tracks and the effects) mixed as DirectSound does
  (`sound.rs`): each voice converted to the primary buffer's format,
  22050 Hz stereo (FUN_0040f480), and summed there; that mix is then
  converted to the device's rate. Both conversions interpolate linearly,
  so the four 44100 Hz files keep one sample in two, unfiltered (what
  they hold above 11025 Hz folds back below it). How the players'
  DirectSound converts (a Windows 9x software mixer, a card's mixer, a
  later Windows' mixer) is not known, so this part is the port's choice.
  Without a sound device the window still plays the mix, into nothing,
  at the game's pace, so every voice ends at its length as DirectSound's
  buffers do (a `NEWSOUND`'s entry is then freed as with a device; the
  original without a sound card plays nothing at all). Every sound but the music and the
  dialog voices goes through one table of 50 entries (FUN_0047a530: a
  name already loaded is reused, else the first free entry; a full table
  is the original's fatal error) shared by the place sounds, the puzzles,
  `NEWSOUND` and the tracks, with one handle (@ 0x00673f34) for the
  last `NEWSOUND`, film's or move's track: a `NEWSOUND` while voice 2
  plays frees the handle's entry first, a track loaded over a
  `NEWSOUND` that still plays leaves the `NEWSOUND`'s entry loaded for
  good, and each pass frees the handle's entry once a `NEWSOUND` has
  been played out (FUN_0047a2f0), as `tests/sound_glue.rs` checks against
  the table of the original's runs. The place sounds (`place_sound.rs`, `engine/places.rs`)
  are the original's: the sources of the place file (a position, a
  level, four files with a probability each) heard on voices 3 to 10
  from the listener position that a table in the executable gives each
  view of ten places (read from `atlantis2.exe`; a place not in it, as
  Tibet, has none). At each view entry the sources the view hears take
  one of 8 slots unless one holds them already (a slot keeps the view's
  q it was taken with), their files loaded once by name; each panorama
  frame that is not turning sets each playing slot's volume and pan from
  the two ears' gains (the float arithmetic transcribed under the x87
  control word) and lets each silent slot draw a file (`rand()`, the
  probabilities) or wait a random number of 15 Hz ticks; a sound starts
  silent and gets its level the next frame, and a source whose first
  probability is 100 loops. Along a video the listener moves from the old
  view's position to the new one's, one step per frame, and the sources
  the new view does not hear fade over the last two thirds; its end frees
  their slots, while a move without a video keeps every slot (heard from
  the new listener). A place file loaded frees them all. The gains, the
  levels and pans under the three control words, the video's steps and
  fade, a sound's start and the scheduler are the original's
  (`tests/place_sounds.rs`, its emulated runs), and so is every bruitage
  of the shipped places at eight yaws. Ireland's `bigile1.wam` is the
  only Irish place with sources (8 sources, 33 views); Tibet's two
  transition videos have no sound track. A film's track (`cineNNN.apc`) plays on voice 2 at the
  effects volume from the film's first frame and stops with it; after a
  film the next panorama frame asks for the music at 100 %, unless a new
  music starts first (a `startmusik` right after the film: the old music
  fades out without swelling back first). Voice 2 is the video's only
  when its track loaded, or for a move's `TrajSound` (even one that does
  not load): only then does the video's end stop voice 2, so a
  `NEWSOUND` still playing goes on through a film without a track (18,
  33, 60, 67) or a move without a `TrajSound`. A video that does not
  open keeps the loaded track for the next one (film 4: its track is on
  disc 1, its video on no disc). Compared with the
  original's own functions under emulation
  (`tests/golden/sound_glue.txt`, `tests/sound_glue.rs`). The music state
  machine also runs inside the original's long loads (FUN_00476e10, again
  while it writes the ring): twice in a video's start, at a video's end,
  before each transition sprite bank, eight times in a panorama's load
  and before each place animation of a view; so a music asked for before
  a view's entry or a video opens there, in that pass. The fades' float
  arithmetic runs under the process's x87 control word of the moment
  (0x0e7f once the Pentium II warp has drawn), not the start-up one.
- **Music** (`music.rs`, the player's states in `engine/host.rs`):
  `startmusik` draws a track from its list as the original does (one
  entry; two, the other one in 85 % of the draws when the current music
  is among them; more, a random index). The player is the original's
  streamer: voice 0 loops over a ring of 0x80000 bytes (5.94 s of 22050
  Hz stereo), created from the music buffer; a start from the beginning
  decodes the track's first 0x80000 bytes there (and seeds `rand` with
  the 15 Hz count), a start at a mark (a given one or one drawn at
  random) restores the `.spp` record's decoder state, moves the write
  offset back 0x14000 bytes, decodes four 0x4000-byte chunks there and
  puts the play cursor where they start. On each pass (`check_buffer_music`
  @ 0x00477590, in the playing and fading states) a chunk of 0x4000 bytes
  (0x1000 file bytes) is decoded at the write offset once the play cursor
  has left it, so the ring stays about 5.8 s ahead of what is heard. At
  the end of the data the end-of-track callback draws the next track from
  the list (its start when the list has one entry), which opens and goes
  to its mark behind the cursor: what the ring still held of the old
  track is never heard, the decoded bytes ahead of the cursor (the ring
  less the chunk the cursor has just left and what it has played of the
  next, a little under 0x7c000 bytes) and the track's last partial chunk
  (up to 0x4000 bytes): 511740 to 521212 bytes, 5.80 to 5.91 s, in the
  runs of the original under emulation. With an empty
  list, or with loops left (`*n`), the original rewinds the file, but the
  rewind's check compares the PCM size with the file's, fails, closes
  the file (and copies it again): the ring loops on, the track's last
  0x7c000 bytes or so with a fragment of what the ring held one turn
  before, until another music command. Native does both as the original
  (`tests/music_player.rs` replays the original's runs under emulation,
  with a play cursor moving 0x1000 or 1468 bytes per pass: every event,
  position and md5 of what is heard), unless the music's bug fixes are
  on (the default, see [Enhancements](#enhancements)): with
  `fix_music_end` the next track, and with `fix_music_restart` the
  rewound one, is decoded right after the old one's last sample in the
  same chunk, and every track is heard to its end. Each alone leaves the
  other case as the original (the golden's runs replayed with one fix
  on: the scenarios it does not fix match row for row). A music playing
  first fades out, and the fade's end stops it and closes its file
  before anything else (`FUN_004778f0` from the fade step, @ 0x00476f52),
  the new one opening at the next pass; a new one starts at the music
  volume (14 in a dialog);
  `stopmusik` fades out and stops; the films (20 %) and the dialogs
  (16 %) duck it with the fade machine of the dialogs (127 units a
  second). The files are read from the discs: the original plays
  hard-disk copies (the install's `music\` files are empty) that
  `LOADMUSIK`, or a music started whose copy is empty, makes from the
  disc in the drive under the "please wait" page; the port copies
  nothing but keeps which copies the original would hold and shows the
  page where it copies (Menus, below). Every track decoded from its start and from each of the
  83 marks, the random marks and the list choices are the original's
  (tests/music.rs), and so is each start's voice: created from the music
  buffer, looping, its cursor and volume (`tests/music_player.rs` against
  the runs' `init` rows). A random mark is drawn as `rand() · (marks + 1)
  / 0x7fff`, so `rand()` = 0x7fff gives one past the marks, which
  `AtlMuzik_GotoMark` reports as a fatal error (the original saves and
  quits; Native stops the music and the scripts); with `fix_music_mark`
  the track plays from its last mark instead. A load puts the
  save's `startmusik` list back (it is the player's own list) even when
  the save's music is 0 and the music playing goes on. The music player
  draws from the game's one `rand` (Place animations, above).
- **Alpha masks:** the dialog videos carry an `AL` chunk per frame (runs of
  (n, a) pairs, a = 0..31), which the decoder keeps for the caller
  (`HnmVideo::alpha`) and `AlphaTables::blend` draws as the original's
  dialog video stream does: the frames are premultiplied, a = 31 copies
  the video, a = 0 keeps the background, and in between the background is
  scaled by (31 − a) / 32 with the original's tables.
- **Dialog heads** (`head.rs`, `raster3d.rs`, `raster3d/ii.rs`, `lipsync.rs`): a speaker's head is a `.db` scene written by Cryo's 3ds Max
  exporter (`crates/atlantis2-data/src/db.rs`: meshes, a node hierarchy
  with key-frame tracks, materials, the mouth shapes as morph targets,
  cameras) with a 512x512 16-bit RLE TGA texture and two eye-blink maps
  (`tga.rs`). The scene is posed at the body video's frame number, its
  mouth mixed from the mood's 7 visemes, and the head drawn by a
  transcription of the original's pipeline for the panorama's CPU (the
  same `Variant` as the warp, one reference machine). With `warpPII`, the
  default, it is the Pentium II's (the original's CPU type 8): the x87
  assembly world update, object → camera matrix, transform with its clip
  codes, back-face test (a face is drawn when N · c0 ≤ 0) and projection,
  and the rasteriser `Zi32Texture16FastPerspective1516II` (a triangle
  set-up chosen from the vertices' integer rows, the scan, and the MMX
  span: the texel coordinates every 32 pixels by a division, stepped in
  fixed point in between from their shifted ends, the last block's step
  from a float difference), its set-up loading 0x0e7f at each polygon.
  With `warpC` it is the C pipeline (`Zi32Texture1516FastPerspective1516C`:
  perspective every 32 pixels from truncated ends) under the process's
  word, which AMD CPUs drew. A fan of triangles, nearest texel, a 32-bit
  Z buffer, every float store and x87 rounding as the original's. A
  material group of the head mesh whose texture is not loaded is drawn
  flat black, with no Z test or write, by the routine `FlatC` (the C
  set-up and scan, a filling span; FUN_00429700 gives a material without
  texture black): only `Als1.db` (Ailill) has one, its `moustache` group
  naming `sonoir.tga`, which no disc has. The eyes
  blink at random (2 % a frame, then three frames closed, half closed,
  open), with the C runtime's own `rand`. The lip-sync analyses the voice
  by blocks of 256 samples (energy and a histogram of zero-crossing
  intervals) and turns it every frame into the 7 weights through the
  speaker's 10x7 `[Matrice]` of `scenar\info<world>.txt`, smoothed by
  `[Smooth]`, `[Offset]` seconds ahead of the voice (`dialog.rs` reads
  the scripts). Frames, Z buffers, intermediate buffers and the weights
  of every Tibet line are the original's, bit for bit: the heads with
  both variants (the Pentium II's under 0x0e7f, the C one under 0x027f;
  all 28 heads of the discs with the Pentium II's, `heads_pii_more.txt`;
  for each, three frames also step by step: the head's world pose, the
  camera, the camera-space and projected vertices, the clip codes and the
  face bytes), the lip-sync under 0x027f, 0x007f and 0x0e7f; and the
  lip-sync weights of every line of the five worlds under 0x027f (1214
  lines, 82807 frames every 1/15 s, the 996 NaN frames included,
  `lipsync_survey.txt`, `tests/dialogs.rs`). One
  departure, on purpose: when a row's left edge is a NaN or beyond the
  32-bit range and its right edge is not, the original's II scan calls
  its span from x = −2³¹ (`fistp` gives the integer indefinite, and the
  test is only `xl < xe`), a write outside the picture; the port draws
  nothing on that row. No frame checked has such a row;
  `cargo run --release --example head_png` draws a head to a PNG (`c` as
  a sixth argument for the C routines).
- **The dialogs' control word:** the dialog's float code (the heads'
  load, pose, mouth and transform, the lip-sync) runs
  under the word the game's code has: after a `warpPII` frame 0x0e7f, as
  no code of the executable loads another between the panorama's frames
  and a dialog's (its only control-word loads are the assembly
  rasterisers' 0x0e7f and the C runtime's save-and-restore pairs; its
  math functions round to nearest inside, `Fpu::nearest`), and the II
  rasteriser loads it again at each polygon. The dialog takes the
  engine's word and hands back the one its heads leave. The numbers of a
  world's dialog scripts (`[Matrice]`, `[Smooth]`, `[Offset]`,
  `[Focale]`) are stored as floats under the word in force when the world
  is loaded (`monde`): toward zero under 0x0e7f, to nearest for a new
  game's Tibet, read before its first panorama frame. Not known: whether
  the original draws a panorama frame before a new game's first `monde`
  (the port does not), and what Direct3D, which the original calls only
  at start-up and when the display is set up, does to the word.
- **Dialogs** (`dialog.rs`, `hnm_stream.rs`, `subtitle.rs`, `sound.rs`):
  a world's `loc\Dial<XX>.txt` (the texts, Windows-1252; Windows-1250 for
  the Polish and Czech CDs, Big5 for the Traditional Chinese CD),
  `scenar\com<XX>.txt` (speaker, mood, stand, camera, kind of each line)
  and `scenar\info<XX>.txt` (the speakers) are read with the world; a
  dialog collects its lines, loads each speaker's head per stand, and
  picks each line's camera as the original does (given, kept from the same
  speaker's previous line, else drawn with `rand`). On the 15 Hz tick a
  line plays until its voice (`apc\dial\NNN_MM.apc`, decoded whole) has
  played, or a click; its body video (`hnm\dial\<mesh>s<stand>c<camera>.hnm`)
  shows frames 1 to its last in a loop (the original's player decodes two
  frames when it opens one) and the head is posed at the same frame number;
  the panorama takes the speaker's field of view for the line's camera,
  levels its pitch at the first line, and turns by π whenever the hero
  takes over or leaves the word (reverse shots); a playing music fades to
  16 % at 127 volume units a second and back to 100 % at the end (with no
  music playing the original refuses the fade, and so does this). A left
  click goes to the next line. Each frame
  draws the panorama, the body video through its mask, the head with the
  lip-sync of the voice's current time, and the subtitle. The subtitles
  break and place their lines as the original's code does (with 1.00, a
  byte with the high bit set is taken with the next one, so an accented
  letter before a space is no break; lines 12 pixels apart, in white over
  a black copy shifted by one pixel; 1.01 differs, see **Builds** above),
  with the widths of the game's own font,
  `loc\Atl_Font.ttf`, from its `hdmx` table at 16 pixels per em and its
  ascent from its `VDMX` table, as GDI uses them. The glyphs are drawn as
  GDI draws them in monochrome: the font's hinting program run at the
  size (the TrueType interpreter of the `skrifa` crate, for a monochrome
  target), the pixels whose centre is inside the hinted outline, and a
  pixel for each dropout (a row's or a column's run between two
  crossings that holds no pixel centre: the pixel nearest its middle).
  Against GDI's own pixels (`tests/gdi_glyphs.rs`; every byte at every
  size the game asks, measured on Windows 98 SE for 1.00's sizes and on
  Windows 11 for 1.01's) 70 to 80 % of the glyphs are the same pixel for
  pixel, the others a pixel or two off at a diagonal's step (GDI's
  dropout and stub rules are not all known; Windows 98 and 11 themselves
  differ on about one glyph in twenty); unhinted outlines filled where
  half covered, as before, gave 6 to 15 %. With font smoothing on (the
  default of today's Windows) 1.00 and 1.01 (`DEFAULT_QUALITY`) draw
  smoothed glyphs; GOG's `Game.exe` and the port do not. The voices are mixed as
  DirectSound mixes its buffers (gain 10^(attenuation / 2000)). A voiced
  line ends once its voice has been played out, DirectSound's status
  (FUN_0047a9c0(1) @ 0x0046101b): with a sound output, the mixer's (a
  voice the output has not played out a second after its length, a
  stalled device, ends by the clock; a window without a sound device
  plays the mix into nothing at the game's pace); without one (the
  tests), the voice's length on the clock. With
  `cinema=N,M` dialog M plays over film N: it is set up whatever the
  film's start answered (FUN_0040c030: a film that does not start leaves
  it to the next video), then at each video tick its line sequencer alone
  (no click, no camera change; its end is ignored) and FUN_00480840 over
  the film's frame: a `voixoff` line turns first, head and `voixoff`
  lines draw the panorama with its place animations' step over the film,
  every kind its dialog frame (no panorama for a `voixoff0` line there);
  the dialog removed when the film ends. The shipped film dialogs (71,
  168) have `cinema` lines only (`dialog_loop.txt`'s `film` rows, run by
  the original under emulation). Each frame of the dialog loop (the
  dispatcher's loop type 2 and FUN_00480840) does what the current line's
  kind asks: a head line and a `voixoff` line (which first runs the
  warp's FUN_0040c6a0: a move's pending turn steps on, its end left to
  the warp, else the mouse inertia within the view's limits; then the
  zone under the centre is picked again) draw the panorama as the warp does (FUN_0045a930: the
  place animations drawn and stepped on the 15 Hz ticks, so the place's
  characters, water and fire go on moving, and the web in its mode), then
  the dialog frame; a `voixoff0` line (Liam's off-screen lines in Ireland,
  the spider's and Tezcat's in Yucatán and Xibalba) draws the same
  panorama, then the dowsing rod and the overlays (FUN_00475320), then its
  subtitle, so the hero's head of a previous line does not stay on screen;
  a `cinema` line (only in the dialogs over films) draws its subtitle
  alone; no line, nothing. Checked against the dispatcher run under
  emulation with the line kind given (`golden/dialog_loop.txt`,
  `tests/common/dialog_loop.rs`, on lines of the four kinds: Tibet's
  dialog 360, Ireland's 1, 56, 44 and 71, Xibalba's 190): the panorama,
  its step and the turn, and the dowsing rod and the ring drawn (the rod
  stepped) under the dialog frame for a `voixoff0` line only. The
  dialog's end sets the previous loop type back, and that resets the warp
  camera (FUN_00402960: the screen's centre and 76°), whatever field of
  view the last line had: the panorama is not left zoomed in after a
  dialog (asserted after every dialog of the Tibet, Irish, Chinese,
  Yucatán, Xibalba and endgame tests, against the camera the original's
  code leaves under emulation). The lines, the
  video frames and their numbers, the composed frames, every subtitle's
  layout and the fades are the original's (tests/dialogs.rs); so is every
  dialog of the five worlds as `Initialise` sets it up from one
  `srand(0)` a world (358 dialogs, 1214 lines: speaker, stand, camera,
  mood, kind, video and voice files, text, and the heads loaded;
  `dialog_script_*.txt`).
- **Scripts:** the chapter scripts `scenar\chapiNNN.con` keep the first
  game's text language but not its interpreter: names come from
  `scenar\defnames.con` (five sections, looked up per key:
  `crates/atlantis2-data/src/defnames.rs`), compares are signed, a section
  has a head condition and sub-conditions, and the text is walked byte by
  byte with the original's quirks (a `#/set` line runs when the line
  after it holds no `/set`: an empty line, a `/con` or a section header,
  as chapter 19's line 74, which gives Liam's tree subject; it is skipped
  before a `/set` line or at the start of a section, checked against the
  original's scan in `tests/script.rs`; `KEY=++` stores 0, two kinds of
  line run twice in `/INIT`). The
  interpreter (`crates/atlantis2-engine/src/script/`) is transcribed walk
  by walk: conditions, the `/set` handler with the subjects, the bag, the
  show/hide table and the hand, the scans, `/INIT`, the timers, the 15 Hz
  clocks (`TIME1` and `TIME2` count seconds of real time; at each second
  `RANDOM` takes the 15 Hz tick count & 0xff) and when
  each scan runs in the panorama frame. What a command does outside those
  tables (a place, a view, a film, a dialog, music, a disc, a menu) goes
  through its `Host` trait, one method per function of the original. The
  engine is that host (`engine/host.rs`) and runs the interpreter where
  the original does: start-up and the menu's new game
  (`Engine::boot`, `Engine::start_new_game`), the 15 Hz clocks, the warp
  frame's sprite click (`CLICOBJET`, `CLICPERSO`, the take), departure
  scan, `Interp_GereFrame` (the arrival scan after the per-view reset,
  `ABORTDEPART`, the angles, the timers) and click scan, the arrival of a
  move (`LASTVUE`, `VUE`, `ARRIVEEVUE`), and the ends of the video and
  dialog loops, which let an interrupted section go on. The script's
  limits are read by the mouse look every frame; the start angles of the
  next view entry and the click flags are one state shared with the
  navigation; the object in hand is the script's. The hooks wired:
  `changewam` (any place file), `vue`, `nextvue`, `anglewarpx/y`,
  `anglewarpxnow/ynow` (the camera's rotation set about the vertical
  axis, the pitch dropped / a pitch from the current orientation, as
  emulated: Yucatán, below), the four zone keys (the type
  of the zones of that value in the first such view of the current place
  ± 88888), `ABORTDEPART`, the show / hide table and the animation keys on
  the view's slots (`hideperso`, `showperso`, `hideobjet`, `showobjet`,
  each on the first matching slot only,
  `PLAYANIMP` / `O`, `CONTINUEANIM`, `STOPANIM`, `GOTOFRAME*`,
  `ADDFRAME*`, `ChangeAnimGotoPerso`, and the `NUMFRAME*` conditions;
  only the first four occur in Tibet; Ireland adds `PLAYANIMP` / `O`,
  `CONTINUEANIM`, `ADDFRAMEOBJET` and `NUMFRAMEOBJET`; their effect on the
  slots, the id clash where the kind is not checked and the `NUMFRAME*`
  conditions are compared with the original's handler on synthetic slots,
  `scripts_worlds_anim.txt`, `tests/scripts_worlds.rs`; `GOTOFRAMEOBJET`
  past the file's count is fatal by its key), `cinema` (the film at 15
  frames a second with its sound track, the music at 20 %, dialog `M` over
  it), `dial` (the dialog loop; a failed start leaves the section waiting,
  as in the original; a `dial` while a dialog runs ends that one in full
  first, FUN_004808a0: `CLICPERSO` = 0, `SUJET` = −2 and the section that
  waited for it runs on from its wait before the new one starts), `startmusik`, `stopmusik`, `NEWSOUND`, `TrajSound`,
  `monde` (the disc rule, the objects bank, the dialog texts), the bag and
  the hand (`sacados` scrolls the bar to its end, `objetenmain=0` also
  hides the cursor), `ZoomStart` (the zoom of a move), `ViewBigSpr` (the
  picture viewer), `NextWarpInvalide` (the view entry skipped) and the
  special events (`TestSpecialEvent`; China above), `CREDITS` (the
  credits), `ZoomPsychoStart` (the zoom with its roll). `LOADMUSIK` and `delmusik` keep which music copies the original would
  hold and show the "please wait" page for a copy, the section waiting
  for its end (Menus, below); `monde` asks for the world's disc (the CD
  page when it was not found); `CHANGECD=n` asks for disc n − 1 as `monde`
  does (FUN_0040dff0(n − 1, 1)); `MESSAGE_CLIC=<id>` shows `loc\Messages.txt`'s
  line for the id over the panorama, which stops turning (loop type 10,
  `message.rs`: in `AtlFT_Big_Default` at the centre, a text wider than
  640 pixels cut at half its bytes and only its second half shown, an
  unknown id as `Unknown message ID :` and the id; a click or two seconds
  end it; the text's colour is 0x0fffffff, as the warp's `PAUSED`
  overlay's, which Windows 98 SE's GDI draws white and Windows 11's black
  (measured on 16-bit DIB and DirectDraw surface DCs): the port draws it
  white, as on the Windows 9x of the game's release); no shipped script
  uses either.
  `SHOWGUEST`, `INCPERSO`, `ADDGUEST`, `SUBGUEST` and the plain
  variables are script state only, as in the original. `ANIM_THE_FRAME`
  sets the playing byte of the first record of its id, of any kind
  (@ 0x00483371..0x0048339e; `tests/anim_the_frame.rs`). A fatal error of
  the scripts or of a puzzle (an unknown name, a missing chapter, a slot
  or an animation the data lack, the view a deferred place change names
  missing in the new file, a view's 35th place animation: `AtlSpw_load`'s
  full table of 0x22 slots, @ 0x0047c575, no slot loaded) runs the original's reporter (FUN_00480cd0): with a view
  entered, the emergency save of player 9, slot 8 (`save\ATL09_08.SAV`,
  which the menu never lists), then the game quits; the shipped data
  never reach one. A dialog number with no line plays, in the original,
  one `voixoff` line of a speaker `Dummy` whose id is the error message
  (@ 0x0045ebc0, FUN_00460830 with stand and camera −1, mood 1, kind 1
  [the arguments' roles inferred from the line parser's own call]);
  here the dialog is refused (no voice, head or text could be found for
  it, and every number the shipped scripts and films start has lines,
  `tests/*` "every dialog plays"). The original's own unknowns stay open:
  how the menu resets the variables of a new game (the
  port starts from the start-up's tables), and whether its first scan is
  a click (the port follows the code: `vue=2` sets `ARRIVEEVUE` to 0, so
  no arrival scan, and the first click runs chapter 0's first section,
  which loads chapter 75).
  `tests/play.rs` runs a new game headless from the start-up through the
  film, the music, the first click, the walk to view 7 and its dialog to
  view 10, and compares the lines the scans run with the original's
  (`scripts_con_tibet_scan.txt`: lines 14 and 15 around dialog 360, line
  294 in view 10) and the dialog's lines with `dialog_script_ti.txt`.

- **Menus** (`crates/atlantis2-engine/src/menu.rs`, the engine's side in
  `engine/menus.rs`): the original's pages are built in code (loop type
  5): a 640x480 background (`spr\menu\f_*.tga`, RLE or not, 16 or 24 bits:
  each channel keeps its top bits, as the heads' maps) or the game screen
  at half brightness, and widgets of `spr\menu\*.spr` at fixed positions
  with the tooltips of `loc\Menu.txt` (sections padded with their last
  line when short; a missing file is fatal in the original's
  `AtlMenu_MainInit`, @ 0x00486298, while the port logs a warning and
  shows the menus without texts: no shipped release lacks it). The widget classes are the original's: sprites,
  buttons (the box frame 0's size centred on the position, strict
  inequalities), hover buttons (frame 1 under the mouse), animated
  buttons (20 frames, one per 15 Hz tick while the mouse is in the box
  with the button up, while pressed by a click in the box until the
  button is released, or always), two-state and blinking toggles, the volume sliders (gauge and
  knob, x0 = x − 65, 115 pixels, the action every frame while held) and
  the load page's list (60-pixel rows, the thumbnail of `save.spr` and the
  date and time in `AtlFT_POPUP`, newest first) with its scroll bar (at
  the list's right edge, a 200-pixel track); the date and time are the
  front end's (`Engine::date_text`): on Windows the user's locale's short
  date and time, as the original's `GetDateFormatA` / `GetTimeFormatA`,
  elsewhere a French system's dd/mm/yyyy hh:mm:ss. A tooltip shows after
  10 ticks in a box, centred on it in white over black; its count restarts
  when the mouse enters the box of an enabled widget, and a disabled
  widget still notes whether the mouse is in its box, so once enabled it
  keeps its count (FUN_0046d750, against the original run under
  emulation, `tests/input_ui.rs`). Each frame of the states that read
  the input (the pages, the questions, the load / save choice, the
  credits; not the slides, the CD wait or the player's start, FUN_00486eb0
  @ 0x00488fac) the widgets are asked in order and the first action wins.
  The click is the game's one click flag (@ 0x006569c9): a click made
  during a slide stays set until the first frame that reads it, which
  gives it to the widget under the pointer (a double click on the disc
  opens the load page); Escape during a slide closes the menu with it
  still set, and the next panorama frame takes it as a click on the world.
  The state machine
  then slides the main page's panels (1 + 2 + ... pixels a frame: 30
  moves for the options and the disc, 40 for the sound, the state
  changing at the frame after the last move, as the original's; the disc
  panel's load and save icons are shown, disabled, from the slide's first
  frame and enabled then; NO to the save question enables every widget
  again before the slide back), asks its
  questions in the yes / no box (save, erase, quit; the box and its two
  buttons enabled), opens the pages, and
  sets the options (subtitles, centre marker, inverted mouse, the screen
  size: 640 x 480 or 800 x 600, kept in `atlant2.cfg`, below) and the volumes (general = slider × 256, music = music slider
  × general slider × 127 + 0.5, effects and dialogs × 127, truncated);
  at each opening the sliders start at general × 1/256, music ×
  0.007874016 / general (0 when general is 0), effects and dialogs ×
  0.007874016 (floats, under the control word; the whole table checked
  against the original's, `tests/ui_fixes.rs`).
  Escape closes the main menu opened from the game (not the player menu).
  A menu keeps the panorama's turn speeds: only the panorama frame
  decays them, and the original's motion callback adds every mouse move
  to them in every loop type, so a move of the pointer in the menu
  swings the view when it closes (the port adds the system pointer's
  moves in screen pixels, the original the mouse's counts). The
  button-held flag that keeps the animated buttons still is set by every
  press and cleared by every release, in every loop type.
  The cursor is `curseur.spr` at the mouse; the window then lets the
  pointer go and draws the game's own. Quitting shows the credits, as
  does the scripts' `CREDITS` (`crates/atlantis2-engine/src/credits.rs`,
  checked frame by frame against the original under emulation,
  `tests/credits.rs`): the pages of `loc\Credits.txt` (21 in the French
  release; a missing file is fatal in the original, @ 0x00470c63, while
  the port logs a warning and the credits end at once) over the 16 pictures `f_cred01.tga` .. `f_cred16.tga` in turn,
  each line one step (the popup font's height in points) below the last,
  a `#` line centred on x = 522 (at 640 wide) and any other at x = 405,
  white over a black copy one pixel down-right, written on the picture so
  they fade with it. Each page shows 5 s, then fades into the next over
  2 s (weight ftol((t − 5) × 127.5) of the time since the page started,
  under the x87 control word), the change coming at the frame after the
  fade ends. The time is the original's counter quotient (the high dword
  times 4294967295.0 plus the low one, over the frequency, rounded as the
  control word says) on the port's own counter: the host clock in whole
  milliseconds at the frequency 1000, the harness's clock (the original's
  counter is the machine's: the time-stamp counter at the processor's
  frequency when it has one, else the performance counter; under the
  24-bit control word its bits, and so a weight or a page change a frame
  apart, depend on that machine); the last page fades to black and the credits end one frame
  after that (21 cycles of 7 s and a frame: 147.35 s at 60 frames a
  second), or at a click or while Escape is held (a key state, not a key
  press). The fade is the original's table blend: every channel of a
  picture shows one step darker than in its file, green keeps five bits,
  and a strong blue takes one from green (the signed shift of the
  original). A 24-bit picture would be copied unchanged (checked on
  synthetic files; the shipped ones are 16-bit). Their texts are drawn
  with the game's TrueType font as the subtitles are (the original's are GDI's: a few pixels of each glyph
  differ). The media pages (`engine/media.rs`): "please wait" is the
  original's music copy (`CopyMusikToDrive` @ 0x00479480: each music of
  the list whose hard-disk copy is empty is copied from the current disc,
  0x40000 bytes at a time with a frame of the page after each read and
  each write; one not on the disc is not copied). The port copies
  nothing; it keeps which copies the original would hold
  (`music_copies.txt` beside the saves, from session to session, as the
  original's files, the first session starting from the install's empty
  ones; `delmusik` deletes them; without a data folder, in the tests and
  tools, every copy is taken as made until a `delmusik`) and shows the page for the
  frames the original draws, two per block of the `.apc` (46 for
  `muzik30` at a new game): the time a real drive takes over each block
  is not modelled. The game is held meanwhile, as the original's copy
  loop runs nothing else: the section that ran `LOADMUSIK` or the
  `startmusik` (or the load) waits for the page's end, no 15 Hz tick
  runs (the copy loop calls no scheduler: the scheduler's pass that
  started it goes on after its last frame, a tick due in that pass runs
  then and the next one is counted from that pass's time, so it is due
  in the first pass after the page), the music machine runs once a frame (the menu frame's call), and
  the input waits until the end as the original's first poll after the
  copy sees it: Escape's events each (DirectInput's buffer), the
  mouse by its state (`GetDeviceState`), so its whole motion once and a
  button's press or release only when its state changed since before
  the copy (a click made and released meanwhile is never seen). Checked against the original's copy under emulation
  (`tests/ui_fixes.rs`). The CD page (FUN_0040dff0) asks for a world's
  disc no drive holds; the port reads every disc it found as if each
  were in a drive of its own, so it asks only for a disc that was not
  found, polls the folders the discs were looked for in every 101 ticks
  (state 9: `100 < ticks − start`) and goes on when the disc is there;
  while it waits, a music track's end replays the current music from
  its start (`FUN_00486ad0` in the end-of-track callback, checked
  against the original's player under emulation,
  `golden/music_player.txt`).
  "Disk full" and "write error" (FUN_00486c60, FUN_00486d10) are opened
  only by the copy, when the free space is short or a block's read or
  write is short; the port writes no copy, so they never open. Not known, and
  chosen here: whether the page title (line 0 of each section) is drawn
  (it is not). At 800 x 600 the pages are drawn at 640 x 480 and
  enlarged, as in the original (below). The list's date and
  time are written in the French system's formats (`22/10/2026
  14:12:00`); the original asks Windows for the user's.
- **Screen sizes** (`crates/atlantis2-engine/src/display.rs`,
  `engine/display.rs`): the original's options page offers 640 x 480 and
  800 x 600 (its button, action 14, `FUN_00402de0`
  `AtlDisplay_SetNewScreenSize`; kept in `atlant2.cfg`), and the port has
  both, as the original's own mode (not an enhancement). At 800 x 600 the
  original keeps two surfaces, the screen and a 640 x 480 one
  (`FUN_00402720`), and each loop type change (`FUN_0049da90` →
  `FUN_00402960`) chooses where the frame is drawn and the size the code
  lays things out for (@ 0x005d9b9c, 0x005d9ba0). The panorama (and the
  `MESSAGE_CLIC` text) is drawn on the screen itself: the cube
  at 800 x 600 with the same 76° across (fx = 800 / (2 tan 38°) = 511.98,
  centre (400, 300); 60.7° high, as at 640 x 480), the cursor and the
  object in hand at its centre, the bag bar with 10 cells and its art
  twice (`FUN_00475740`, `FUN_00474c30`), the overlays and the dowsing
  rod placed by the screen's size, the subject menu at its fixed
  positions. Every other loop type (the films and transition videos, the
  dialogs, the menu pages, the credits, `ViewBigSpr`'s pictures) is drawn
  on the 640 x 480 surface exactly as at 640 x 480, then enlarged onto the
  screen by the original's MMX routine (`FUN_00401202` for RGB565, called
  by `AtlDisplay_AutoBlit` `FUN_00402c30`): 4 pixels to 5 across and 4
  rows to 5 down, each channel mixed 1:3, 2:2 and 3:1 with truncating
  shifts, the first and last copied (`blit_640_to_800`, checked against
  the routine run under emulation on four synthetic pictures:
  `tests/display.rs`, `golden/blit800.txt`). A dialog is drawn on the
  screen itself only when it is one of eleven (`FUN_00480110`: 44, 82..88,
  187..189, single off-screen voice lines over the panorama in Ireland and
  Yucatán). The dialogs' field of view takes the screen's width
  (`FUN_004801d0`, `FUN_004808a0`), not the surface's, so behind a head at
  800 x 600 the panorama, drawn on the 640 x 480 surface, is 1.25 times
  narrower than at 640 x 480: the original's way (the head, in its own
  640 x 480 viewport, is the same). A dialog's passes before its first
  line draw nothing and leave the screen as it was (the dispatcher skips
  the enlargement and the flip while the line's kind is −1,
  @ 0x0049cea6). At 800 wide the menus' dimmed backdrop
  is black (`FUN_00470430`). Each loop type change sets the camera again
  (centre, 76° for the size drawn, under the x87 control word of the
  moment), at 640 x 480 too, as the original does on every path of
  `FUN_00402960`: after a dialog that ends on a line with a `[Focale]`
  field of view, the panorama is back at 76° (checked against the
  camera the original leaves under emulation, `golden/dialog_loop.txt`).
  The surface changes between passes (a change in the
  middle of a pass takes effect at the next one; a film started by a
  panorama frame has its first frame enlarged at once). The window
  scales the 800 x 600 picture as it scales the 640 x 480 one, and a
  window pixel maps to the pixel of the size the frame is laid out for.
  The HD mode keeps 640 x 480 (its picture is drawn from the 640 x 480
  screen); the choice is kept for when it is off. `--resolution
  800x600` chooses it from the command line (as the button, so it is
  written to `atlant2.cfg`). Timings at 1920x1080 (release, i7-9700K;
  `--size 1920x1080 --headless`): a panorama frame's pass 1.6 ms (1.1 ms at
  640 x 480), a dialog's 4.4 ms (4.1 ms), a menu's 0.9 ms (0.6 ms), plus
  1.2 to 1.4 ms to scale the picture to the window.
- **Options menu and settings** (`crates/atlantis2-engine/src/options_menu.rs`,
  `settings.rs`; the window's side in `crates/atlantis-app/src/a2.rs`):
  F10 (or O) opens the first game's options menu: its box, font,
  colours, keys and mouse are the same code
  (`atlantis_engine::options_menu::MenuBox`, which the first game's menu
  is drawn with too), Atlantis II giving its own rows: Graphics (Original or HD), the HD options
  (panorama filter, sharpening, interface, sharp subtitles, widescreen, the bars beside the
  videos: black or blurred; greyed in the original graphics), Screen (640
  x 480 or 800 x 600, the original's option above; greyed in HD), Fix
  original bugs (On, Off, or Custom (n/4) when mixed; Enter turns them
  all on, then all off), Choose the bug fixes... (a second box drawn by
  the same `MenuBox` with its own `BoxLayout`: wider, a gap above the
  fixes and above Back, and a foot of four lines: All on, All off (as
  the original), one On/Off row per fix, Back, and below them what the
  original does without the selected fix; Escape or a click outside goes
  back to the options, F10 or O closes the menu), Arrow keys turn
  (`ui_ux`), Close. The game is paused while it is open (its clock
  and its sound); its text is drawn sharp in the HD mode, as the first
  game's. The choices are written at once to Atlantis II's own
  `settings.ini`, beside its saves and `atlant2.cfg`, with the first
  game's keys and one per bug fix (`fix_music_end`, `fix_music_restart`,
  `fix_music_mark`, `fix_ireland_clicks`, `fix_film_subtitles`, `fix_film_language`, `fix_wooden_girl`, `ui_ux`, `graphics = original|hd`,
  `hd_panorama`, `hd_sharpen`, `hd_interface`, `hd_sharp_subtitles`,
  `hd_widescreen`, `hd_video_sides = black|blur`); the screen size goes to `atlant2.cfg`,
  written then too (the original writes it at exit). A window reads
  `settings.ini` at start (written with the defaults when there is none);
  an earlier version's `minor_bug_fixes` sets every fix without its own
  key; `--hd`, `--widescreen` and `--original` (which turns every bug fix and
  `ui_ux` off)
  hold for the run without changing it (a change in the menu writes
  only the switches it changed, `Enhancements::with_changes`, the
  others kept as stored); a headless run starts from the
  defaults. `--options-menu` draws the menu over a headless run's last
  frame, and `--options-keys down,enter,...` presses keys in it first
  (its changes hold for that run only). The web build has the same menu
  (F10 or O), its choices in the browser's `settings.ini`.
- **Saves** (`crates/atlantis2-data/src/save.rs`, the engine's side in
  `engine/saves.rs`): the original's format, so its saves and the port's
  are the same files: `save\ATL<player>_<slot>.SAV`, 99 slots per player,
  in the `atlantis2` folder of the port's data folder (the engine's store,
  `store.rs`; in the browser, `localStorage`). A save is the 35
  globals of the original's table back to back (69288 bytes: the place,
  chapter, view, time and thumbnail of the header, the 300 variables, the
  1024 flags, the bag with its unused entries in their initial pattern,
  the camera's angles, the music and its list, the show / hide table, the
  cursor frame, the puzzles' states, the subjects) in a `ZapFile` (its
  run-length encoding transcribed: a literal of 10 bytes at least, a fill
  run after each, even empty; the bytes the original leaves to chance
  written as 0). A raw file of 69288 bytes loads too and is saved again
  compressed. Saving writes the player's first free slot; the load page
  lists the valid ones newest first and can erase one: its blinking erase
  button exists only when the list holds a save (`FUN_0048abf0`
  @ 0x0048add6), restarts its blink when clicked, and while erase mode is
  on keeps its label drawn, wherever the pointer is and during the
  question too (the blink's own tooltip, @ 0x0046dea0; checked against
  the original's draw, tooltip and input under emulation,
  `golden/input_ui.txt`). A load does what
  the original's does: the 35 globals back, the chapter's script loaded,
  the world set (the hand emptied), the place loaded and the saved view
  entered at the saved angles with no arrival scan and no per-view reset,
  the saved music (the music ring restarted at a drawn mark, after a fade
  when another track plays), the dowsing rod (shown, frame, step;
  `baton.spr` loaded again when shown), chapters 39, 46 and 83 run their
  `/INIT` again. The skull's state (entry 30), the ogham stones' bytes
  (entry 31) and Brigid's cross (entry 32, which the engine reads and
  writes in place) are the engine's, and so is the spider web's stage
  (entry 27, @ 0x005e1340, initial 3: saved from the web's state and set
  back before the web's load hook tests it); the other worlds' puzzles
  (entries 20..26, 28, 29) are kept
  as the bytes of the last load until their studies are ported; the rod's
  entry 15 (@ 0x006d84f4) is its anchor's y, the logical height, which
  the rod's draw writes at every panorama frame and reads right after (480
  from the start-up, 600 in the panorama at 800 x 600) (the
  blackbird songs have no entry: their mode is not saved); the dialog flag is written from the
  running dialog and not read back (a save made from the menus has no
  dialog running: Escape ends it before the main menu opens). A load's
  puzzle reset runs the original's eight quits (the turtle ring's and the
  souls' modes back to 0; the canoe's, which has no test of its own,
  empties the cursor pair, so the saved cursor frame is not restored;
  its change of the display mode is not ported: at 800 x 600, after a
  menu opened over a picture and a load, the original draws the picture
  at the top left of the screen until the next loop type change; the
  rest of it changes nothing at a load, which never happens during the
  canoe (Escape does nothing in its loop type, so no menu opens) and the
  canoe always ends through that quit: its banks, 3D slots and depth
  tiles are already freed, its board flag @ 0x006d8278 already 0, the
  3D library already emptied (by the canoe's last quit or the web's free
  @ 0x00491241, which the web's quit in the same reset runs), the
  secondary data folder already none (set and reset within the web's and
  the canoe's loads), the 3D draw's Z surface pointer @ 0x00659bd8 is set
  by each drawing caller before it draws (@ 0x00491b60, 0x004978dc,
  0x00499a40, 0x00499a69), and FUN_0042a720(800, 600) makes the 3D Z
  surfaces again at the size they have outside the canoe, the configured
  one (made so by the start-up's FUN_0042a6e0 @ 0x0049d71e, the flag
  @ 0x005d9ba4 still its initial 1, by the screen size option, and by
  every canoe quit); the 1.01 executable's quit is the same,
  @ 0x0049a5d0). Chosen here: a section
  waiting to go on and a queued command are dropped at a load (the
  original's flags are not saved: what it does with them is not known);
  a save is stamped with the local time, as the original's; the subject
  table is saved as the memory holds it, the entries past a count
  included. `atlant2.cfg` (11 options, 35 bytes) is
  read at start and written at exit. The encoder, the decoder, a slot's
  file byte for byte and the options file are the original's
  (`crates/atlantis2-data/tests/zapfile.rs`); the menus, a save and a load
  through them, the newest save chosen by the player menu and the credits
  are run with the game's files (`crates/atlantis2-engine/tests/menus.rs`).

## Atlantis III

Atlantis III (Cryo, 2001) plays from the intro to the credits since
0.6.0, on the desktop (`crates/atlantis-app/src/a3.rs`) and in the
browser (`a3_web.rs`). The reference is the GOG.com release's
`Game.exe` (the same in its four languages), whose addresses the code
cites; it is the only build known
(`atlantis3_data::exe::KNOWN_BUILDS`: 3,473,408 bytes, PE timestamp
0x3ea7b362, MD5 `eb06eaa718877dfcabee6e8f89d85b31`; its sprite
libraries `spr_p5.dll` and `spr_p6.dll`, `SPR_DLLS`; GOG's launcher
`Atlantis3.exe`, 19,968 bytes, is passed over). Another `Game.exe` is
refused with its size, timestamp and MD5. `atlantis3-engine` reuses
Atlantis II's code where Atlantis III runs the same: the camera, the
`warpPII` rasteriser (`Renderer::a3`: the texture coordinates scaled by
2^30, the flat-top triangles' left edge chosen after both edges are set
up, the bilinear span `warpBFPII` that the default `Smooth` option
selects), the turn of a move (`Turn::new_a3`: π/90 with a double), the
CON interpreter (`script::Dialect::Atlantis3`, `script/a3.rs`: keys looked
up by name, the new `/set` keys, the per-world memory in the flags 1000+,
the waits resumed by the warp loop) and the zone picks. The HNM codec
plays the cinematics' sound with `SoundRule::ApcHeader` (CryoMovie's
rules: sound when header byte +6 is not 0, the first `AA` chunk's APC
header, a fixed number of samples per frame).

What runs: the settings (`Atlantis3.cfg` and the install's registry
values from GOG.com's `goggame-*.script`), the intro, the start page and
its players, the new game (`(chapter=600)`: the Hoggar, then chapter 1's
cinematics 93, 1 and 2), every place of the five worlds with its
animations, place sprites, sounds and music, the mouse look on a 25 Hz
tick, the cursor (zones and place sprites, the options' crosshair), the
moves with their travel videos and transition sprites, the dialogs
(voices, body videos, 3D heads and lip-sync, subtitles, the subject
menu), the captions, the inventory, every puzzle and map screen, the
in-game menu's pages (save with the original's thumbnails, load,
volumes, options with the size and depth switch, languages), the
ending and the credits page. Every screen is drawn in the display's
format, RGB565 or x8r8g8b8, as the original draws it on a 16- or 32-bit
display. Texts are drawn from the game's font at the widths GDI gives
it (a measured table), with the port's own antialiasing.

**Languages.** GOG.com sells the game in English, French, German and
Spanish, one `Game.exe` for the four (the same file in the build's
language-independent depot): the languages differ only in their data.
`atlantis3_data::install` reads the installer's registry values
(`goggame-1207658958.script`: `Language` = `gbr`, `fra`, `ger` or `esp`,
`Install` = `CD`), which the start-up makes `Langue`, `SousTitre` and
`Version` as the original does with its registry key; the edition's
label adds the language (`edition_label`: *Atlantis III, GOG.com,
German*). The language-dependent rules, from the original's code:

- the intro (`game::intro_videos`, @ 0x00459360): `intro.hnm`, then for
  `ger` `intro_ger.hnm`, which no GOG.com depot ships: the original's
  `AtlHnm_start` fails on it and the intro ends as for the other
  languages; the port skips a missing film the same way;
- the fonts' charset (`font.txt`): `EASTEUROPE_CHARSET` (German) gives
  GDI Arial's Central European set, so `text::GdiFont::arial_charset`
  takes a second measured table (`data/arial_gdi_ee.txt`) and the glyphs
  are Windows-1250's; `SHIFTJIS_CHARSET` (English) gets a Japanese face
  from a Windows that has one (MS PGothic on Windows 11) and the text
  library's double-byte renderer: the port keeps Arial and Windows-1252,
  as a Windows without a Japanese font (a port decision; the English
  texts are ASCII but one `’`). The English `AtlFont_Credit` asks for
  height 20, so the tables hold 22 (20 × 1.1 at 1024 pixels);
  `CHINESEBIG5_CHARSET` (the Taiwanese CD, all five fonts) takes the
  double-byte renderer and the Big5 line break, below; the Chinese CD
  keeps the English `font.txt` and draws its Chinese through a text hook,
  below;
- the scarab case's bank (`AtlScarabee_MainInit` @ 0x00432200) is
  `Scarabee.spr` and nothing else: the English and German installations
  have it, the French and Spanish ones name it `Scarabée.SPR`, which the
  original does not open, so its case draws only the panorama and the
  pointer there (`game::hooks::screens::scarabee`, `scarab_draw`);
- a voice file that is missing (two French-only lines) keeps the line
  until a click, the dialogs' rule.

The tests replay the story chain on each language
(`story.rs::whole_story_other_languages`, and the one script line the
English and German `chapi054.con` change,
`rhea_old_man_at_875_8_by_language`) and check the labels, the intro, the
charsets and the scarab case per language (`tests/languages.rs`), from
`ATLANTIS3_GOG_EN`, `ATLANTIS3_GOG_DE` and `ATLANTIS3_GOG_ES`.

**The French CD (2001).** `exe::KNOWN_BUILDS` holds a second build,
atlantis3-cd-fr-3379200 (`Atlantis3.exe`, 3,379,200 bytes, PE timestamp
2001-09-11, MD5 `f81dd8d2...`), with `Release::Cd2001` (GOG.com's is
`Release::Gog2003`); `A3Files::build` looks for `Game.exe`, then
`Atlantis3.exe` (not GOG.com's 19,968-byte launcher of that name). The
comparison of the two programs (atlantis3-re
`binaries/atlantis3-cd-fr-3379200.md`: 9241 of the CD's 9709 functions
the same with branch targets and addresses masked, the rest the 2003
compiler's other code, GOG.com's JPEG library, registry log lines and
DirectDraw retries) leaves these differences the player sees, each
behind the release:

- `CHANGECD=mask` runs `Menu_TestChangeCD(mask)`
  (atlantis3-cd-fr-3379200 @ 0x004497c9; GOG.com's program has the
  compare `nop`ped out and stores the variable): `Script::a3_disc_test`,
  `Host::change_cd_a3`, `Game::change_cd_a3` (`CurrentCD` := the mask
  when not 0, as @ 0x00457903). The disc's files:
  `atlantis3_data::discs::CdSource` reads `Datas\` from the install
  first, then the current disc (as `AtlFile_Open` @ 0x00418370 does with
  the disc root the test chose), then another disc that has the file (a
  port rule: the Palaeolithic is entered without a disc test). The test
  plays one drive with the disc asked for inserted: a mask holding the
  current disc keeps it, another takes its lowest disc (bit 0 = disc 1);
  0 keeps the disc. Discs are folders holding `Atlantis3.cd<n>` and
  `Datas`, or CD images, in the install, the folders inside it and
  `--discs` folders (`discs::disc_candidates`, `A3Files::with_discs`);
- `Release::scarab_bank`: `Scarabée.spr` (@ 0x00431c22) for the CD,
  `Scarabee.spr` for GOG.com's;
- `subjects::Layout::cd_columns` (`Release::cd_subject_columns`): the hit
  test's columns are `count / 5 + 1` (@ 0x0043b3c0);
- `Game::flip_suppressed` (`Release::flips_after_video`): only a dialog
  stops the warp frame's flip (@ 0x0043f840);
- `hooks::ldmorts::view_isis` (`Release::isis_cursor_reset`): no warp
  cursor reset (@ 0x004c7210);
- `game::intro_videos_cd` (`Release::cd_intro_table`): the CD's intro
  table (@ 0x00458c40), which plays `intro.hnm` in French as GOG.com's
  does.

Tests: `crates/atlantis3-data/tests/cd_fr.rs` (the build, the edition
*Atlantis III, CD, French*, the discs from the images and from copies,
GOG.com's 3317 files of `Datas\` read from the install and the discs
with their sizes, the copy each disc test chooses) and
`crates/atlantis3-engine/tests/cd_fr.rs` (the intro, a new game on disc
2 with the Hoggar's panorama from the disc, `CurrentCD = 2` in the save
and its load, the scarab case drawn), with `ATLANTIS3_CD_FR` = the CD's
installed folder and `ATLANTIS3_DISCS_FR` = the folder of its disc
images or copies. The web page reads copies of the CDs:
`web_layout::a3_install` takes the CD's `Atlantis3.exe` as GOG.com's
`Game.exe`, `web_layout::a3_discs` lists the picked folders that hold
one disc marker beside `datas` (inside the installed folder and the
folders inside those, as `discs::disc_candidates`; then the picked
folder above it and the folders directly inside that), and
`A3Files::with_disc_sources` builds the same `CdSource` from them (the
first copy of a disc kept); none found is refused with the page's
`A3_NO_DISC`, fewer than three shown as a notice. The page's
`PickedDir::list` gives a folder's subfolders as well as its files, as
`StdDir` does (`web_layout::entries`): the CD's language is the one
folder of `Datas\loc\text\`. Tests: `web_layout`'s
`atlantis3s_cd_with_its_discs` (the paths alone) and
`atlantis3s_cd_on_disk` (the real copies, `ATLANTIS3_CD_FR` with `cd1`
to `cd3` beside it: the edition, the three discs, disc 2 chosen); in
headless Edge the CD reaches its start page and a new game asks for disc
2 and shows the Hoggar's first view from it.

**The North American CD (2001).** atlantis3-cd-us-3366912 (`Beyond
Atlantis 2.exe`, 3,366,912 bytes, PE timestamp 2001-10-17, MD5
`df6faa0c...`), `Release::CdUs2001`, the fourth `KNOWN_BUILDS` row and the
third name of `exe::EXE_NAMES`. atlantis3-re
`binaries/atlantis3-cd-us-3366912.md`: 9648 of its 9709 functions are
the French CD's (masked); the changed ones carry the 2003 program's scarab
bank, subject columns, flip test, Isis cursor reset and intro table, its
flip argument and cfg defaults, and the start-up reads
`HKLM\Software\DreamCatcher\BEYOND ATLANTIS 2`. So `disc_test()` is true
(`CHANGECD` @ 0x00449942 calls the disc test) and the other `Release`
methods give GOG.com's behaviour; `thumb_rows` is `RowScan::Original`
(the CD's encoder). The discs are the French CD's layout (the five
disc-2 Hoggar animations included), read by the same `CdSource`; the
install's language folder is `usa`, which `install::Language` names
English (`edition_label`, the language before the publisher as Atlantis
II's labels: *Atlantis III, CD, English (DreamCatcher, 2001)*), the engine using `usa` as the program does (the texts, voices
and films by name, `intro_videos`' `intro_usa.hnm`). Its `font.txt` asks
for `EASTEUROPE_CHARSET`, which `text::GdiFont::arial_charset` measures
with the Central European table. Tests (`ATLANTIS3_CD_US` = a folder
with the three `.bin` / `.cue` images and `installed\`, disc 1's
`data1.cab` extracted; optional, `testing::optional_dir` writes
`SKIPPED` without it): `crates/atlantis3-data/tests/cd_us.rs` (the build,
edition, registry values, the discs from Mode 1 and Mode 2 images, every
file of the install and the discs read with its size against atlantis3-re's
inventory, the disc test's copies), `crates/atlantis3-engine/tests/cd_us.rs`
(the intro `intro_usa.hnm` to its last frame, a new game on disc 2 and
its save, the scarab case drawn from `Scarabee.spr`, the Central European
fonts) and `atlantis-app`'s `the_north_american_cd_with_its_discs`. The
web page finds the program by `EXE_NAMES` as the desktop does; it has not
been tried in a browser with this edition.

**The Portuguese CD (2001).** atlantis3-cd-pt-3424256 (`Atlantis3.exe`,
3,424,256 bytes, PE timestamp 2001-10-31, MD5 `e5e89f92...`),
`Release::CdPt2001`. atlantis3-re `binaries/atlantis3-cd-pt-3424256.md`:
the North American program rebuilt (about a thousand functions compiled
otherwise: frames, temporaries, link order), with that program's code at
every place `Release` distinguishes (the disc test, `Scarabee.spr`, the
subject columns, the flip test, the Isis cursor reset, the CD's row
scan), so its methods answer as for `CdUs2001`; its start-up reads
`CRYO\ATLANTIS 3`, and its intro has a `bra` branch (`intro_bra.hnm`)
that no data reaches and the port does not model. The data's language is
`por` (`install::Language::Portuguese`), its `font.txt` the ANSI one.
Its name, *Atlantis III, Portuguese CD, Portuguese (Playgames, 2002)*,
comes from `install::LANGUAGE_EDITIONS`: the same `Atlantis3.exe` is
also the Swedish and the Traditional Chinese CDs', so the install's
language (the one folder of `Datas\loc\text\`, `por` on this CD alone)
names the edition, as `atlantis2_data::edition` does for Atlantis II's
shared builds.
Tests (`ATLANTIS3_CD_PT` = a folder with `Atlantis III - O Novo
Mundo\CD1..CD3\` holding the CloneCD images, and `installed\`;
optional): `crates/atlantis3-data/tests/cd_pt.rs` (the build, edition,
registry values, the discs, every file against atlantis3-re's inventory,
the disc test's copies), `crates/atlantis3-engine/tests/cd_pt.rs` (the
intro `intro.hnm`, a new game on disc 2 and its save, the scarab case,
the ANSI fonts) and `atlantis-app`'s `the_portuguese_cd_with_its_discs`.
The Swedish CD (2002) has the same `Atlantis3.exe` and the same data but
`loc\…\swe\` (`install::Language::Swedish`), named *Atlantis III, Swedish
CD, Swedish (Toptronics, 2002)* by `install::LANGUAGE_EDITIONS`; its tests are the same on
`ATLANTIS3_CD_SV` (its three ISO images and `installed\`): `cd_sv.rs` in
both crates, `the_swedish_cd_with_its_discs`.

The Taiwanese CD (亞特蘭提斯Ⅲ 失落的帝國, Interwise, 2002) has the same
`Atlantis3.exe` and the same installer; its texts are `loc\…\gbr\` in
Big5 (code page 950) and its voices English, and its `font.txt` asks for
`Arial` in `CHINESEBIG5_CHARSET` for all five fonts. The registry value
stays `gbr`: `install::data_language` names the language
`TraditionalChinese` when an English code comes with a Big5 `font.txt`,
and `install::LANGUAGE_EDITIONS` names the edition *Atlantis III,
Taiwanese CD, Traditional Chinese (Interwise, 2002)*.

Its texts. GDI answers that request on a Traditional Chinese Windows with
the system's Big5 face (PMingLiU, inferred), whose `tmCharSet` 0x88 makes
the text library (atlantis3-cd-pt-3424256 @ 0x006bf430: script index 3)
take its double-byte renderer (@ 0x006bfb30: `GetCharacterPlacementA`
advances, `ExtTextOutA(ETO_GLYPH_INDEX)`) and its Big5 break finder
(@ 0x006c0dc0). The layout loop (@ 0x006bd930, the French program's
0x006b4a20 instruction for instruction) walks the text with the C
runtime's `_mbsinc` / `_mbsdec` in the system code page, so its estimate,
shrink, extend and skip count characters. The finder is a kinsoku rule
over three lists of strings: after the first character that does not fit
when it begins with one of `! ) , . : ; ? ] }` (it hangs past the zone);
else back over the opening marks before it (they may not end a line),
then back over the closing marks and the punctuation (they may not start
one); the next line starts there, past the bytes equal to `tmBreakChar`.
Spaces are ordinary characters in this mode. The port (`text::GdiFont`'s
`dbcs` part, `text::Dbcs`, `text::big5_lines`, `text::big5_break`)
follows it; a font is measured per character in the face it draws: the
player's `mingliu.ttc` (face PMingLiU) in the installed folder, else the
bundled Noto Serif TC, at the cell height in pixels per em (the player's
face sized from its Windows metrics as GDI sizes a positive height). The
advances are derived from the face's `hmtx` (rounded), not measured with
GDI, so ASCII widths and the ascent may differ from the original's by a
pixel; the ideographs are one em wide in both faces. A break the original
could not make (an overflow on a paragraph's first character, a line of
closing marks) is cut before the character that overflows; no shipped
text gets there. Justification (alignment 3) is not reached by the game
and not ported. The web build fetches `fonts/NotoSerifTC-Subset.otf` for
this edition unless the folder holds `mingliu.ttc`.
Tests (`ATLANTIS3_CD_ZH_TW`: its three ISO images and `installed\`;
optional): `cd_zh_tw.rs` in both crates (the build, edition, registry,
discs, every file against atlantis3-re's inventory, `font.txt` and the
Big5 texts; the intro, a new game on disc 2, the five fonts at three
widths, every `Dial.txt` line against `golden/a3_big5_dial_lines.txt` —
atlantis3-re's model of the layout, byte ranges and hashes only — every
character a glyph, a drawn line), `the_traditional_chinese_cd_with_its_discs`,
and `text.rs`'s unit tests against the model's synthetic cases.

**The Chinese CD (亚特兰蒂斯3 新世界, 2002).** atlantis3-cd-zh-cn-3682370
(`Atlantis3.exe`, 3,682,370 bytes, PE timestamp 2002-02-25, MD5
`854f9bc6...`), a build of its own between the 2001 CD programs and
GOG.com's; its functions for every behaviour a `Release` method answers
for are the Portuguese CD's, byte for byte with the addresses masked (the
`/set` interpreter's disc test, the intro table with `bra`, the subject
columns, the warp flip test, the Isis cursor reset, the thumbnail row
scan; `Scarabee.spr`), so it is `Release::CdPt2001`. The disc has no
Cryo installer: its first disc's `GAMEDATA\` is the installed game
(GOG.com English's data, `loc\…\gbr\` alone), which the port opens with
the three `.bin` / `.cue` images. The edition is told by the text hook's
table beside the program (`install::has_gsoo_texts`,
`Language::SimplifiedChinese`): *Atlantis III, Chinese CD, Simplified
Chinese (2002)* (no publisher is on the discs).

Its Chinese is a third-party text hook ("GSoo", 2002; atlantis3-re
`binaries/atlantis3-cd-zh-cn-gsoo_dll.md`, read statically) that runs the
English game and writes two detours into it; `atlantis3_data::gsoo` keeps
its table `GSooAPI.res` (GBK, CR LF: `No.NNNNNNNN` headers, `GSoo_Eng:`
and `GSoo_Chi:` lines) as bytes and makes its lookups the way its DLLs do
(`strstr` over the whole file; a hit counts only as a whole English
line; the first entry wins):

- the copy-out @ 0x00447b20, which `AtlFont_Print` and its two variants
  use for their text: a string of 16 bytes or more, not beginning with
  `GSoo_No.` and found in the table, is overwritten with the 16-byte tag
  `GSoo_No.NNNNNNNN` of its entry, so the text library lays out the tag
  in Arial (`text::Texts::library_text`; the tooltip box and the
  inventory label measure through the same prints, so they measure the
  tag too). The other callers copy log lines, file and script names,
  which equal no English text of the table;
- the ANSI renderer's `ExtTextOutA` @ 0x006f179a (`text::gsoo_draw`):
  for a tag, its entry's Chinese, at (x + 3, y + 3) in "宋体" (`lfHeight`
  14) when its extent `cx` ≤ HORZRES − x − 32, else cut into `k + 1`
  pieces, `k = cx / (HORZRES − x − 32)`, each taking characters while
  their count times the cell height stays within that width, plus the
  one that passes it, piece `j` at (x, y − 3 − 14·j): the text climbs up
  from the line's place; for any other line, the Chinese of the entry
  whose whole English equals it (so the 88 `Dial.txt` lines under 16
  bytes, never tagged), at (x + 3, y + 3) on one line. The hook's font stays selected
  for the print's later lines, which are then drawn in it at the
  library's advances. HORZRES is taken as the screen's width (a
  full-screen mode, inferred).

The face is the player's `simsun.ttc` (face SimSun) in the installed
folder, else the bundled Noto Serif SC, regenerated for this edition
(`make_cjk_subset.py --keep-sc ... --cn3 GSooAPI.res`: 222 characters of
the table's Chinese added, every earlier glyph unchanged), at 14 pixels per em, its
advances derived from the face's `hmtx` as the Big5 fonts' are (GDI's
answer to "宋体" in charset 0x5C was not measured); the web build fetches
`fonts/NotoSerifSC-Subset.otf` for an install with `GSooAPI.res` unless
it holds `simsun.ttc`. The table covers 617 of the 618 `Dial.txt` lines
(one stage direction stays English), `Objects.txt`, `Errors.txt`, the two
captions and every menu but the credits.
Tests (`ATLANTIS3_CD_ZH_CN`: its three `.bin` / `.cue` images and
`installed\`, the first disc's `GAMEDATA\`; optional): `cd_zh_cn.rs` in
both crates (the build, edition, registry, discs, every file against
atlantis3-re's inventory, the hook's files; the table's entries and
lookups on every `Dial.txt` line, the object names and the credits; the
intro, a new game on disc 2, every dialog line drawn through the hook at
three widths, every Chinese character a glyph, a drawn line),
`the_simplified_chinese_cd_with_its_discs`, and the unit tests of
`gsoo.rs` and `text.rs`.

**The Czech CD (GAME4U Speciál 10, 2003).** atlantis3-cd-cs-3379200
(`Atlantis3.exe`, 3,379,200 bytes as the French CD's but another file,
PE timestamp 2001-10-10, MD5 `344f2149...`), `Release::CdCs2001`.
atlantis3-re `binaries/atlantis3-cd-cs-3379200.md`: the North American
program's game code (9687 of its 9709 functions the same, masked) with
the French CD's C runtime and a start-up reading `CRYO\ATLANTIS 3` or
`DreamCatcher\BEYOND ATLANTIS 2`; its `Release` methods answer as for
`CdUs2001`. Its data are the North American CD's with `loc\…\cze\`
(`install::Language::Czech`, Windows-1250 texts under the
`EASTEUROPE_CHARSET` fonts) and `intro_cze.hnm`, which `intro_videos`
plays after `intro.hnm` for `cze`. Tests on `ATLANTIS3_CD_CS` (its three
`.bin` / `.cue` images and `installed\`; optional): `cd_cs.rs` in both
crates (the build, edition, discs, every file against atlantis3-re's
inventory, the disc test's copies; the intro to `intro_cze.hnm`'s last
frame, a new game on disc 2, the scarab case, the Central European
fonts), `the_czech_cd_with_its_discs`.

The desktop's `a3::A3App` is its own `ApplicationHandler`, as Atlantis
II's is: `setup::kind_of` tells Atlantis III by `Game.exe` (or the CD's
`Atlantis3.exe`) beside
`Datas\scenar\defnames.con` (`atlantis3_data::files::holds_atlantis3`,
looked at before the other games), `setup::candidate_folders` reads its
GOG.com id 1207658958 from the registry, `desktop::open_any` gives
`Opened::Atlantis3` with the edition's label (`A3Files::edition_label`), and the session keeps the
chosen folder (`Session::take_atlantis3`) for `main.rs` to run
`a3::run_window_on` on the same event loop, back to the library with
`a2::Ended::Library` (Shift in its first two seconds). The install is read
through a `FileSource` that answers `Datas\Atlantis3.cfg` from the
player's `atlantis3` folder once the menus wrote it there; the saves go
to `atlantis3/save/`. The web build picks it among the picked files
(`web_layout::a3_install`: the shallowest `game.exe` beside
`datas/scenar/defnames.con`; with another game in the same folder the
page asks which), keeps the saves and `Atlantis3.cfg` in `localStorage`
under `atlantis-native/atlantis3/`, and presents the 16- or 32-bit screen
through WebGL 2. The SDL2 front end plays the first game only.

The developers' examples of `atlantis3-engine` (`a3_shots`,
`a3_world_shots`, `a3_m4_shots`...) play scripted runs headless and write
screenshots; `atlantis-native --headless <game folder> [frames]
[--screenshot <file>]` checks that the game starts.

Tests (`crates/atlantis3-data/tests/`, `crates/atlantis3-engine/tests/`,
with `ATLANTIS3_DATA` = the installed game, French, and for the other
languages' tests `ATLANTIS3_GOG_EN`, `ATLANTIS3_GOG_DE`,
`ATLANTIS3_GOG_ES` = GOG.com's English, German and Spanish installations,
and for the French CD's `ATLANTIS3_CD_FR` and `ATLANTIS3_DISCS_FR`;
without them they fail, unless
`ATLANTIS3_SKIP_DATA_TESTS=1` or Atlantis II's `ATLANTIS2_SKIP_DATA_TESTS=1`,
which the CI sets, skips them): every file of `Datas\` parsed and every
sprite drawn against the original's blitters; the HNM frames and the
cinematics' sound against the original's decoders (16 and 32 bits); the
panorama and the place sprites; every zone pick and move of the Hoggar
and of the funeral chamber; the text layout of every dialog line at
640, 800 and 1024 pixels; the dialogs' plan, ticks, camera, speakers,
heads and lip-sync; the inventory, the subject menu, the menu pages and
tooltips, the save thumbnails; every puzzle's board (`board_*.rs`); the
maps, the ending and the credits; Escape in each mode, the display
switch, the menu's re-entry of the view and the click on its Back button
(one click byte for the menus and the panorama: the click that closes
the menu does not act in the view, `back_click.rs`); and the whole story
(`story.rs`): the eight walk segments and the chain from a new game to
the credits, played from the player's input, every `SetVariables`
line, the `rand()` state, the variables, flags and checkpoint saves
equal after every step. Each golden was computed by the original's own
code under emulation. Not compared: the original's GDI glyph pixels,
its DirectDraw display, and the heads' and unicorn's 32-bit spans (read
statically).

Fixed after 0.6.0, from a review of the port against the original's code:

- The remote control of the late Hoggar (loop mode 18, @ 0x004d0550)
  is drawn and answers the mouse: `Telecommande.spr`, opened again by
  every WAM load (@ 0x004d0c30), the remote and its four buttons drawn
  from the screen's centre, the hovered button's 1/15 s animation
  (@ 0x004d0040) and each button's hit test at the pointer
  (`SPR_COLLISION` @ 0x00437080, sprites 0, 0x0e, 0x1d and 0x2c in that
  order), which sets flags 400..404 (`tests/board_remote.rs`,
  `tests/golden/puzzle_telecommande.txt`). In 0.6.0 a real click found
  no button, so flags 400 and 402 were never set and chapter 5 could not
  leave the Hoggar for Bagdad or Paleo; the story tests had given the
  hit test's answer instead of clicking. They now place the pointer on
  the original's hit points and click, for the remote, the jewel case
  and the Land of the Dead's map alike.
- The skull screen (loop mode 15, @ 0x00409b40) draws the skull:
  `GrandCrane.spr` #0 at the screen's centre over the panorama, opened
  again by every WAM load (@ 0x00409d80), and no pointer (its start
  resets the cursor); 0.6.0 showed the panorama with a pointer
  (`tests/board_remote.rs`).
- No key works while a puzzle freezes the input: the keyboard callback
  (@ 0x0042ab20) returns at once while the byte 0x00789d56 is set
  (`Game::keys_frozen`), so Escape and Alt+Enter do nothing during the
  spinning top's throw, a corridor door, the merchant's stone and
  captures, the tiger's stone, the fisherman's scale and the tower's
  demon turn (the unicorn's start sets and clears it within the start).
  In 0.6.0 Escape opened the menu there, and a load or a new game from
  it left the freeze set, every click ignored. The original's load
  (@ 0x00459e70) and new game do not clear the byte or the camera lock
  (0x0077b8ac), and the port does not either: with the menu closed to a
  frozen game, neither is reached (`tests/escape_freeze.rs`).
- Rhea's old couple (`dame`, `mons`) take their own dialog camera, as
  `GereOrientation` (@ 0x0040b7c2..0x0040b80a, 0x0040b8e3..0x0040b907)
  gives it: `SetFov` and the yaw Rhea's entry (@ 0x004cd300) stored for
  the view (view 10: 50° / 485° and 50° / 100°, 11: 60 / 165 and 80 / 100,
  12: 80 / 115 and 60 / 15, 13: 40 / 90 and 40 / 20), `Horizontalize`,
  then `RunOneCommand("(AngleWarpXNow=%d)", now = 1)`, run at once even
  while the section waits (`Script::run_command_now`;
  `tests/dialog_rhea.rs`). 0.6.0 used the speakers' `Focale` and head
  camera and left the yaw.
- A cinematic stops the music when it starts, as `AtlHnm_start` does
  once the film opened (@ 0x0042121b: both music slots stopped); its end
  starts the track again from its beginning, as before. 0.6.0 played the
  music under the films. The travel videos leave the music alone
  (`tests/cinema_music.rs`).
- The right button clears its byte (0x007592b9) again once it opened or
  closed the inventory or closed the subject menu (@ 0x00431676; the
  inventory's close clears it too, @ 0x00427b5d). In 0.6.0 closing the
  bag with the right button left it set, and in the Paleolithic's view 4
  the next frame ended the hunt and took the spear out of the bag
  (`tests/right_button.rs`).
- The right button opens the bag during a move's turn too: the callback
  tests no turn or pending move (@ 0x00431648..0x00431671); the turn
  waits while the bag is open and goes on after. 0.6.0 ignored the button
  then.
- WarpRes (`Atlantis3.cfg`, the options' texture size) chooses every
  folder the original's path builders choose by it, testing 1024 exactly:
  the cube `warp\Warp1024\` (@ 0x00415a30), the place animations
  `spw\SPW1024\` (@ 0x004164c0), and `HNM800\` for the cinematics
  (`hnm\` @ 0x00416880, `loc\hnm\` @ 0x00416c60), the dialogs' body
  videos (`hnmdial\` @ 0x00417280) and the travel videos (`hnmtraj\`
  @ 0x00417670), else `Warp512`, `SPW512`, `HNM640`
  (`travel::warp_folder`, `spw_folder`, `hnm_folder`), and the
  transition banks `spf\SPF800\` / `SPF640\` (@ 0x00417ac0,
  `travel::spf_folder`): seven builders, none with an exists test or a
  fallback. GOG.com ships only the latter, so with 1024 the port, like
  the original, shows the cube's debug colours and finds no place
  animation, film or travel video; 0.6.0 switched only the transition
  sprites (`tests/warp_res.rs`). The reader also sets the warp view
  (0x00714f1c / 0x00714f20: 800 x 600 for 1024, else 640 x 480, right
  after the defaults @ 0x00406f4c and after the file @ 0x00407c9f),
  which is the 3D dialogs' stretch surface (@ 0x0040cfe0): `Config::view`,
  `Startup::warp_view`, taken at each dialog's open (0.6.0: always 640 x
  480). The options' texture button sets both; the options page's
  `Version = CD` branch (@ 0x00455f25..0x004560bf: `LED_text` and
  `BT_TEXTURE` not clickable, WarpRes := 512 @ 0x00456041) sets WarpRes
  alone, with no new cube and the view kept.

### Atlantis III's bug fixes

`atlantis3_engine::Fixes` (`crates/atlantis3-engine/src/fixes.rs`), each
fix its own switch, all on by default and off with `--original`; kept in
`settings.ini` in the `atlantis3` folder of the per-user data folder
(the web build: the browser's storage), written with the defaults when
there is none. Atlantis III has no F10 options menu: the file is the way
to change them.

| Fix (`settings.ini` key) | Where in the code | What it changes |
|---|---|---|
| `fix_warpres_cd` | `Fixes::apply` (`Startup::read_with`, `Game::with_fixes`) | GOG.com's Spanish `Datas\Atlantis3.cfg` says `WarpRes = 1024` (37 bytes, not the writer's format), and no GOG.com install ships the 1024 / 800 folders. The original reads the file once at start-up (@ 0x004d5e9c → 0x00406ea0), so for the whole first session a Spanish player gets the cube's debug colours, no place animation and no film but the intro, until the options page's `Version = CD` branch sets WarpRes to 512 (its menus then write `WarpRes = 512`). With the fix, the start-up applies that same rule after the registry values and before any cube or path: `Version = CD` (every GOG.com install), or no `Datas\warp\Warp1024\` folder (any case), gives WarpRes 512 and the 640 x 480 view; `Atlantis3.cfg` is left as it is until the menus write it. Off, the original's behaviour, the options page's mid-session reset included: the 512 faces are then read at the next view entry with the 800 x 600 view kept; how the original draws them into the 1024 x 1024 face surfaces its start-up made is not known (not emulated), the port's faces take the file's size (`tests/warp_res.rs`: the Spanish install with the fix on and off) |
| `fix_32bits` | `Fixes::apply` (`Startup::read_with`), `Config::write` (`write_16bits`) | The original's defaults set the pixel format to r5g6b5 (`push 0x8a` → 0x004e7c80, GOG.com @ 0x004095bb, 2001 CD @ 0x004095cb), and its writer (@ 0x00408f80) writes `PixelFormat = 32bits` only for more than 16 bits; no shipped `Atlantis3.cfg` names a format, so every first start is 16-bit until the options page's `BT_32BITS`. With the fix, a file without `PixelFormat` (`Config::pixel_format_set` false) starts in x8r8g8b8, and the writer also writes `PixelFormat = 16bits` for a 16-bit choice (a name the reader @ 0x00407260 takes), so the choice survives the next start. Off: 16 bits, the original's file |
- A save's `DateAndTime` is the local time, as `_strdate` / `_strtime`
  give it (@ 0x00459ee0): `Game::utc_offset`, the system's time zone on
  the desktop (`a2::utc_offset_now`), the browser's on the web, for the
  menu's saves and the scripts' quick saves (`SAVE=n`) alike, one writer
  for both. 0.6.0 wrote UTC, and `01/01/01 00:00:00` in a quick save.
- `Atlantis3.cfg`'s `Time` counters grow as the original's writer
  (@ 0x00408f80) makes them: the start page's player chooses the counter
  (@ 0x00452000, counting the time so far to the previous one), and each
  write adds the whole seconds played since the last. 0.6.0 wrote them
  back unchanged.

## Atlantis Evolution

*Atlantis Evolution* (2004) has two programs. This section is about
GOG.com's (the 2004 CD's original program, played by the *Atlantis III*
engine, is in [The 2004 CD program](#the-2004-cd-program) below), whose
`Atlantis Evolution.exe` (2,363,910 bytes, MD5
`f2de382af52f1d89e32ed7c286be8b4f`, a 2012 Tetraedge Engine program) is
the reference of every address quoted in its crates. Nothing of Cryo's
engine is in it, so it has an engine of its own, in four crates:
`atlantis4-data` (the files: the executable's identification, the warp
packages, scenes, pictures with an exact JPEG decoder, fonts, texts, the
Vorbis sounds and Theora videos decoded to the original's samples and
pixels), `atlantis4-script` (the game's Lua 5.1 scripts on a vendored
Lua and the engine's bindings), `atlantis4-engine` (the warp view, the
GUI layouts, dialogs, inventory, documents, menus, saves, the OpenAL
mix, drawn by a processor renderer that is the reference) and
`atlantis4-gl` (the same frames drawn by the graphics card, OpenGL 3.3,
ES 3.0 or WebGL 2, checked against the processor's within a few levels).
`atlantis-app/src/a4.rs` is its window, on the desktop and (with
`a4_web.rs`) in the browser. It is part of every build; the cargo
feature `atlantis4` that once enabled it is kept, empty. Its web build
links with an 8 MiB WebAssembly stack (`atlantis-app/build.rs`): the
scripts call the movie and sound decoders deep in their stack, whose
frames are large, and the default 1 MiB overflows.

**Detection and the library.** `setup::kind_of` takes a folder as
Atlantis Evolution's when it holds `Atlantis Evolution.exe` beside
`3D/OnGameEnter.lua` (`atlantis4_data::files::holds_atlantis4`), or that
script and `Texts/` without the program (then refused, saying what is
missing). `A4Files::build` identifies the program by size, PE timestamp
and MD5; another program is refused with its size, timestamp and MD5
(`setup::explain_atlantis4`). The library's label is the build's name
and the language `lang.ini` gives (*Atlantis Evolution, GOG.com,
French*, `a4::label`). Chosen in the library, the session keeps the
folder (`Session::take_atlantis4`) and `main.rs` runs
`a4::run_window_on` on the same event loop, as for Atlantis II and III,
with Shift in the first two seconds going back to the library. A folder
on the command line opens it directly; `--atlantis4-view` is the
development viewer (the menus skipped with `--node` or `--save`).

**The window.** The original lays its interface out on the window's
client area, whatever its size: on a resize `TeMainWindow`
(0x004ff990) sets the root layout's size to the client size in pixels
and the 2D camera to an orthographic projection of that size, centred,
y down (0x00510760); every `Percent` size is a fraction of the window,
and the layouts that must keep a picture's proportions do it themselves
(`LetterBox`, `PanScan`), while the warp's perspective takes the
window's aspect. Without `DebugResolution` in its `options.xml` it runs
full screen at the desktop's size. Native does the same rather than
drawing 1365 x 768 and scaling it: the canvas, the GUI and the hit tests
take the window's size in physical pixels, the pointer's position is in
the same pixels, so the mouse maps one to one in a window of any size and
in full screen; no bars are added. The window opens at 1365 x 768 (at
most 90 % of the screen, at the same proportions), resizable, or full
screen (borderless, the screen's size); F11 and Alt+Enter switch it (the
port's keys). A test lays the main menu out at five window sizes and
presses its buttons there (`atlantis4-engine/tests/menus.rs`).

**Settings.** `atlantis4/settings.ini` in the per-user data folder
(`a4::A4Settings`): `language` (`auto`: `lang.ini`'s), `renderer`
(`gpu` or `cpu`; the processor's renderer is also the fallback when no
context can be made) and `fullscreen` (`on` by default, as the
original), and the bug fixes' keys below. The original's own options (volumes, inverse look, compass,
permanent help) stay in its `options.xml`, beside the saves in
`atlantis4/Documents/Atlantis Evolution/`. A file of an earlier version
without the fixes' keys is written again with them, its values kept.

### Atlantis Evolution's bug fixes

`atlantis4_engine::Fixes` (`crates/atlantis4-engine/src/fixes.rs`), each
fix its own switch, all on by default and off with `--original` (for
the run; the file is not written); kept in `atlantis4/settings.ini`
beside the port's other settings (`a4::A4Settings` parses them through
`Fixes::set`), written with the defaults when there is none; the web
build keeps a `settings.ini` of the fixes alone in the browser's
storage, as Atlantis III's page. The 2004 CD program, played by
Atlantis III's engine, has its own (`fix_smooth_turn`, above), kept in
the `settings.ini` of its `atlantis-evolution-2004` folder (or of its
page's storage), written with it on when there is none, and off with
`--original` (`--evolution2004 <folder> --original`, or `--original` with
its folder or from the library) for the run (`a3::fixes_2004_in`).

| Fix (`settings.ini` key) | Where in the code | What it changes |
|---|---|---|
| `fix_skip_films` | `Game::skip_movie`, `Movie::skip`; the viewer's `skip_film` (`a4.rs`, Escape and Space on the desktop and in `a4_web.rs`) | The original has no key to skip a `PlayMovie` film: a click on the black `videoBackgroundButton` toggles `skipVideoButton` (@ 0x00522180), a click on that button stops the video sprite (@ 0x005220b0 → `TeFrameAnim` stop @ 0x004f5ab0), and no class instantiates the key callback (atlantis4-re, `functions/Game-playMovie-FUN_005232b0.md`; live: Esc does nothing). With the fix, Escape or Space does what that validated click does, when the game is shown (no menu or planks over it): the sprite's stop, whose "stopped" signal is the one end a film also reaches at its last frame (@ 0x00524740: the layouts hidden, the `video` channel stopped, the music from its start, then `OnMovieFinished(<path>)`), `Game::end_movie` in both cases. A video that is not playing (a file that could not be loaded) is not ended, as the button does not end it; a press held since the film is dropped. Off: the keys do nothing during a film (`atlantis4-engine/tests/flow.rs`: the intro and `generique.ogv` skipped and played through leave the same node, Lua globals, inventory, documents and sound channels; off, the key leaves the intro playing) |

**PortMaster.** The SDL2 front end plays the first game only: Atlantis
Evolution needs OpenGL 3.3 or ES 3.0 for its speed (the processor's
renderer and the Theora videos are too slow on the handhelds' ARM
cores), so a `gamedata` folder holding `Atlantis Evolution.exe` is
refused with a message (`atlantis_sdl::other_game`, and the launcher
script), as Atlantis II and III are not offered there.

**Licences.** The Theora decoder (`theora-rs`, MPL-2.0, a port of
libtheora's, BSD) and the Vorbis decoder (after libvorbis and libogg,
BSD) carry their notices in `assets/licenses/`, which every desktop and
web package holds.

### Languages

GOG.com sells *Atlantis Evolution* in five languages (German, English,
Spanish, French, Italian) and ships them as one build: one data depot
for all five, holding every language's texts, voices and pictures, and
one `Atlantis Evolution.exe` (the same file in every language, so
`atlantis4_data::exe` knows one build and the movie colour table is at
the same place for all). The languages differ only by `lang.ini`
(`[lang]` / `lang=en` as shipped), whose value GOG.com's installer sets
to the language chosen in its client. The executable reads its language
from that file alone: not from the registry, not from the system's
locale (both functions are imported but never called). It then checks
that `Texts/<language>.xml` exists and, if not, takes the first of `en
fr de es it ru` that has one, so a missing or unknown value gives
English. `options.xml`'s `DebugLanguage`, a development setting the
game never writes on its own, overrides `lang.ini` before that check.
The original has no language menu.

`A4Files::choose_language` applies that rule and keeps the result as the
language tag that every file lookup shares: the texts
(`Texts/<language>.xml`), the voices (`Sounds/Dialogs/<language>/`), the
movies' sound tracks (`Videos/<language>/`), the object and document
names, and the localised pictures (`HD/<language>/` folders of the menus,
the inventory menu, the objectives and the documents). A sound path that
is not found in the language's folder falls back to `en/`, as in the
original. Native adds its own choice over `lang.ini`: `--lang
<de|en|es|fr|it>` on the desktop (`--atlantis4-view <folder> --lang fr`)
and `?lang=fr` in the web page's address. `tests/languages.rs` boots
each language present: the first node, the intro's sound file, a
narration's text and voice, and the menu pictures.

### The 2004 CD program

The CD of The Adventure Company (English, four discs) holds the
original program, atlantis4-cd-en-3022848 (`Atlantis Evolution.exe` of
3,022,848 bytes, PE timestamp 0x415917e6, MD5
`2199bc93d2ac3f8b4279e0db898559e8`): *Atlantis III*'s engine grown, so
Native plays it as a variant of its *Atlantis III* engine
(atlantis4-re decisions 0007 and 0008), not with the `atlantis4-*`
crates. Its formats and subsystems are in `atlantis3-data`
(`evolution2004*.rs`, the Bink decoder) and `atlantis3-engine` (the
`*2004.rs` modules), switched on by `A3Files::evolution_2004`; it is in
progress (not yet played through from start to end).

**Files.** The discs hold only InstallShield cabinets (`Data1.cab` ..
`Data4.cab` and their `Data<N>1.cab` tails, disc 1 also `Atlantis
Evolution.msi`), which Native does not unpack. The installer copies
every disc to the hard disk, one folder each (`cd0` .. `cd4`, each with
its `datas\`), and writes the install type `FLA`; with it the program
builds each data path from the folder the file belongs to, the disc-0
folders under `cd0\`, the others under the current disc's `cd<N>\`,
which `CHANGECD` (`Menu_TestChangeCD`) sets without asking for a disc.
`Evolution2004Source` maps the engine's `Datas\` names that way and
`A3Files::set_disc` follows `CHANGECD`, so the installed folder alone is
the game: no CD or CD image is read.

**Detection and the library.** `holds_evolution_2004` (the program
beside `cd0/datas/scenar`) makes `setup::kind_of` take the folder as
Atlantis Evolution's (`GameKind::Atlantis4`): one game, two editions.
`evolution2004::identify` checks the program by size, PE timestamp and
MD5; `a4::label` gives the CD's install the label *Atlantis Evolution
(2004), CD, English* (`evolution2004::edition_label`, decision 0008: the
game, its program's year, then the edition), refuses an unknown program
as GOG.com's is (its size and MD5), and the CD's data without the
program with what is missing. Chosen in the library, the session keeps
the folder as Atlantis Evolution's (`Session::take_atlantis4`) and
`a4::run_window_on` hands the CD's install to
`a3::run_evolution_2004_on`: the *Atlantis III* window, its logos and
start page, every key to the program's handlers (`vk::virtual_key`),
Shift in the first two seconds back to the library. Its saves and
`Atlantis4.cfg` are in `atlantis-evolution-2004/` of the per-user data
folder. `setup::candidate_folders` looks in the installer's
`The Adventure Company` folder; `evolution2004::disc_number` recognises
the four discs (a drive, a copy or an image), so that a folder of their
images is not taken for the first game's CD images (the search goes on
below it) and the folder picker explains them
(`setup::explain_evolution_2004_discs`). The same folder on the command
line opens it; `--headless <folder>` runs its logos and start page
without a window; `--evolution2004 <folder>` is the development entry.

**The Italian *Atlantis Collection* (2014).** Its Inno Setup installer
(`Atlantis 4\setup.exe`, one language) installs the same layout and
registry values (`Install` = `FLA`, `Language` = `ita`) with the
2004 program rebuilt on 2004-10-07, atlantis4-collection-it-3022848
(3,022,848 bytes, PE timestamp 0x41654813, MD5
`13c57a6750a2e56ef187116a9c031ac5`), the second entry of
`evolution2004::KNOWN_BUILDS`: *Atlantis Evolution (2004), Atlantis
Collection, Italian* (the label of *Atlantis III*'s collection, the
build's name then its language). Function by function it is the CD's
program but for three changes (atlantis4-re `binaries/README.md`): its
version line, a key test in the logos (Escape or Space ends the logo
playing, as Native already does for the CD), and Czech (`tch`) among the
languages whose font character set follows the language. The language
comes from `loc\voix\ita\` and `loc\text\ita\` alone
(`evolution2004::install_languages`), as for the CD. Its installer leaves out disc 2's world data: `cd2\datas\`
holds only `loc\bink\ita\`, not the 1142 files of `spw`, `warp`,
`binkdial`, `bink`, `music`, `binktraj`, `spf` and `map`, which the
scripts need from chapter 10 (`changecd=2`).
`evolution2004::missing_disc2` names the missing folders and
`check_disc2` (`MissingDisc2`) explains them: `a3::open_evolution_2004`,
the folder picker and the browser's `start_evolution_2004` refuse the
install with that text. The English CD's installation holds those files
under the same names, none of them already in the collection's install,
and the two editions' other discs share every file outside `loc` but
seven (the language menu's pictures, one chapter script and one subtitle
timing file): the player copies its `cd2` folder into the collection's,
and the merged folder opens (`tests/evolution2004_it_collection.rs`, the
app's `the_italian_collection_of_evolution_2004`, with
`ATLANTIS4_IT_COLLECTION` and `ATLANTIS4_CD`).

**The Czech *Level* 153 DVD (CINEMAX, 2007).** *Atlantis Evolution CZ*,
a full game on the DVD of the Czech magazine *Level* 153, is an Inno
Setup installer of the same `FLA` layout (default folder `Atlantis4`)
whose `Atlantis Evolution.exe` is the Italian collection's file byte for
byte, with the CD's English voices and films, Czech texts
(`loc\text\tch\`, Windows-1250), disc 2 complete, no
`datas\Atlantis4.cfg`, and registry values `Language` = `gbr`,
`LanguageST` = `tch` (atlantis4-re `discs/dvd-cs-level153.md`). One
program standing for two editions, `evolution2004::identify` gives the
collection's row and `identify_install` / `edition_of` tell the edition
by the install: the collection's program with `cd0\datas\loc\text\tch\`
is atlantis4-dvd-cs-3022848, the third entry of `KNOWN_BUILDS`,
*Atlantis Evolution (2004), Level DVD (CINEMAX), Czech*. The start-up
reads both registry languages (FUN_004a1710): `install_languages` takes
`Language` from the folder of `loc\voix\` and `LanguageST` from that of
`loc\text\`, and `cfg::Config::apply_install_2004` gives them to an
empty `Langue` and `SousTitre` only (a language `Atlantis4.cfg` names is
kept, `SubTitleOn` stays the file's: no start-up code writes it), so
this install plays English voices and films with Czech texts; the
writer compares `SousTitre` with `LanguageST`
(`Startup::install_language_st`). Its fonts are all `ANSI_CHARSET`,
which the rebuilt program's chain (FUN_0041e500) turns into
`EASTEUROPE_CHARSET` for `tch`: `font_txt::FontDef::charset_in` has
that case when the build's `tch_east_europe` is set (the collection's
and this DVD's, not the CD's), and `Texts` then measures with the
Central European Arial table and reads the texts as Windows-1250. With
no `Atlantis4.cfg` the defaults apply; the rebuilt program's defaults
function (FUN_0040d020) is the CD's FUN_0040cfa0 instruction for
instruction, constants and strings included, so
`evolution2004_cfg::Config::default` serves both
(`tests/evolution2004_dvd_cs.rs` and the app's
`the_czech_level_dvd_of_evolution_2004`, with `ATLANTIS4_DVD_CS`).

**In the browser.** `web_layout::a4cd_install` finds the install among
the picked files (`atlantis evolution.exe` beside `cd0/datas/scenar/`),
and `a3_web::start_evolution_2004` runs it in *Atlantis III*'s page
window, its saves and `Atlantis4.cfg` in `localStorage` under
`atlantis-native/atlantis-evolution-2004/`; the files are read a part
at a time, as for the other games.

## The Secrets of Atlantis

*The Secrets of Atlantis: The Sacred Legacy* (Nobilis, 2006) is the third
program of *Atlantis III*'s engine. The French DVD's program is protected
(TAGES) and is not read: the code is read in the international DVD's
program, atlantis5-dvd-int-3891200 (`The secrets of Atlantis.exe` of
3,891,200 bytes, MD5 `3d0f55d33d271f6f5b12250d838a2b83`), and every
address in the code is that program's. The French DVD's scripts are
byte for byte what Lua 5.0.3's `luac` makes of the international
program's script sources, so both programs run the same story.

**Data.** `atlantis3-data::atlantis5::Atlantis5Source` reads the DVD's
Microsoft cabinets (`DATAS.cab`, `DATAS_<language>.cab`; MSZIP,
`atlantis-data::cab`) in place, from the drive, a copy, the image or a
folder holding it, or an unpacked tree. The formats shared with
*Atlantis III* and the 2004 program (WAM, JP6 panoramas, sprites, MLS
playlists, `font.txt`, Bink films) are read by the same code; the XML
texts (string resources, dialogs, film subtitles) by `atlantis5_texts`.

**Languages.** The program reads the registry's `Language` (written by
the installer: `ENGLISH`, `GERMAN`, `ITALIAN`, `SPANISH` on the
international DVD, `FRENCH` on the French one) and uses it as the folder
of its texts, voices, film voices and fonts; it has no language page.
The international DVD holds four languages. A disc of several languages
has a place per language, `atlantis5::language_place` (the cabinet's
path, `<root>/DATAS_<language>.cab`; on the disc it is the cabinet, for
an image or an install a name of that form), which
`Atlantis5Source::open` opens in that language (`chosen_language`).
The game library lists the places (`desktop::atlantis5_places`, also in
the search and the first start's offer); a copy to the computer moves
each of them to the copy (`a5_copy::move_entries_to_copy`). The root
alone plays `atlantis5::default_language`: the only language, else the
system's (`locale::system_language`: `GetUserDefaultUILanguage` on
Windows, `AppleLocale` on macOS, `LC_ALL`/`LC_MESSAGES`/`LANG`
elsewhere, `navigator.language` in the browser) when the disc has it,
else English. The web page asks (`A5LANGUAGES:` from `start`, as Cryo's
DVD's `LANGUAGES:`), or takes `?lang=`.

**The copy to the computer.** `atlantis-app::a5_copy` (desktop only)
copies the disc's files the game needs to `atlantis5/disc` in the
per-user data folder: `Atlantis5Source::disc_root` gives the disc's root
(a folder with `DATAS.cab`, the image, or a folder holding it; `None`
for an install or the extracted cabinets) and `atlantis5::disc_files`
its files (`DATAS.cab`, each `DATAS_<language>.cab`, and the program
when the disc has it, which `Atlantis5Source::build` identifies). The
copy reads them through `FileSource::read_at` in 8 MiB parts (so an
image is copied as a drive is), each into `<name>.part` renamed once
whole; another language's cabinet and leftover parts are removed first,
files already whole kept; the free room (`statvfs`,
`GetDiskFreeSpaceExW`) is checked before writing, with 256 MiB to
spare; the copy ends by opening the folder as the game. It opens as the
disc's files (`Form::DiscFolder`), and the cabinets' checkpoint indexes
are named by a hash of the cabinets' headers, so those made from the
disc serve the copy. In the game library (`launcher.rs`) an entry read
from the disc (`a5::edition`) shows a **Copy to this computer** link
(`LauncherAction::Copy`, key C); `session.rs` runs `a5_copy::Job` in
its own thread, shows its progress in the message line from
`App::about_to_wait` (four times a second), holds the screen
(`Launcher::set_busy`: Escape cancels, the rest waits), then moves the
entry to the copy (`Library::relocate`). `--atlantis5-install <disc>`
does the same from a terminal (`a5_copy::install_cli`).

**The web build.** `atlantis-app::a5_web` runs `Play` in the page as
`a5` does in a window; `web.rs` finds the game among the picked files
(`web_layout::a5_folder`: a copy of the disc, an install or `Datas`
itself, by the paths; the DVD's image by reading the picked images for
`DATAS.cab`). An MSZIP folder is one deflate stream, so the page,
which has no index folder, decodes the films' folder up to the logos
before the game starts, a step per frame (`CabFiles::warm_progress`,
about 450 MB, 18 s in headless Edge from an image on a WSL disk), then
every folder to its end, the smallest first, 3 ms per frame
(`CabFiles::warm_next`), the cabinet's next MiB asked ahead
(`FileSource::read_ahead`) and the step skipped while it is on its way
(`web::reads_pending`), so that no frame waits for the disc. The saves
go through `atlantis5_saves::SaveFiles` (the desktop's `DirSaves`, the
page's `localStorage` with a `<name>.time` key for the load page's
dates); the sound through `audio_out::web_out`, mixed ahead as Atlantis
Evolution's. `window.atlantis5.state()` / `.test("click <element>")`
are the end-to-end runs' aids.

**Scripts.** `atlantis5-script` runs the player's own scripts: the
vendored `rilua` (a Lua 5.1 VM) loads the French DVD's Lua 5.0 chunks
(`vendor/rilua/src/vm/undump50.rs`) and runs 5.0's operations that differ;
the international DVD's scripts are Lua 5.0 source, which a state with
`Gc::compile_lua50` compiles with Lua 5.0.3's loops (its numeric loop's
variable is the index; a generic loop over a table walks it with `next`)
(see `vendor/rilua/VENDORED.txt`, patches 4 and 11). Each script (a click, a view's
entry, a timer, the chapter's `InitChapter`) runs as a coroutine that
waits at the calls the original runs over frames (`Atl_Address_Go`,
`Atl_Video_Play`, `Atl_Dialog_Play`, an animated look). The game
manager (`Game`, `CGameManager::Process` @ 0x0042f000) keeps the
original's states and requests: 1 a chapter, 2 a load, 3 a menu, 4
play, 7 the end of the game (`Atl_TerminateGame`: the autosave deleted,
the game ended, the credits), 8 quit. Two faults of `rilua`'s
incremental collector were found by the walkthrough and fixed in the
vendored copy and in the bindings: a string found dead in the string
table is made alive again (PUC-Rio's `luaS_newlstr`), and the bindings'
raw table writes take the table's back barrier (`luaC_barriert`).

**Engine.** `atlantis3-engine`'s `atlantis5*.rs`: the view
(`atlantis5_play::Stage`: the panorama, sprites and their players, the
camera and `BoatFx`, films, music, sounds, dialogs and subtitles, the
subject menu, the inventory), the menus (`atlantis5_menu`), the poker
board (`atlantis5_poker`) and the dialogs' faces and fonts
(`atlantis5_dialog`). The start plays the program's two logos
(@ 0x0043d320) before the main menu; their sound is the Bink files'
own audio track, which Native's Bink decoder does not decode, so they
play silent.

**Tests.** With `ATLANTIS5_DVD_FR` set to the folder holding the DVD's
image, `files/` the DVD's files and `datas/` the extracted cabinets
(skipped without): `crates/atlantis5-script/tests/` (a chunk and the
French scripts against the traces of Lua 5.0.3's own interpreter, the
game manager without game data), `crates/atlantis3-engine/tests/atlantis5_*.rs`
(the first view, the menus, dialogs, poker and every puzzle, and `atlantis5_walkthrough.rs`,
which plays the whole game through the DVD's own scripts by clicks
(walks over the scenes' WAM move zones, items from the inventory's
cells, subjects from the subject menu) from a new game to the credits,
and a game over that loads the autosave; `A5_GC_STRESS` runs the Lua
collector all the time) and the game library's entry
(`atlantis-app`'s `the_library_plays_atlantis5`). The copy to the
computer is checked on a fake disc whose small stored cabinets open as
the game (`a5_copy`'s tests: the room, the cancel, a copy cut short;
`the_library_copies_atlantis5s_disc`: the screen held, then the entry
moved to the copy) and against the French DVD's plan
(`the_french_dvd_plan`). With `ATLANTIS5_DVD_INT` set to a copy of the
international DVD's files (skipped without):
`atlantis3-data/tests/atlantis5_dvd_int.rs` (its four languages, its
program, a place per language, each language's texts and fonts, every
character in Windows-1252), `atlantis5-script/tests/international_dvd.rs`
(the 66 sources compile with Lua 5.0's loops; with `ATLANTIS5_DVD_FR`
too, each function's loops are the French chunks'),
`whole_game_international_english` (the walkthrough in English, from the
cabinets) and `the_international_dvd_in_german` (the first view and a
dialog), the game library's entries (`the_library_lists_atlantis5s_languages`)
and the copy's plan (`the_international_dvd_plan`).

## Tests

Tests that need the game files read the game directory from the
`ATLANTIS_DATA` environment variable (the 2001 English CD) and are
skipped without it; `ATLANTIS_DATA_1997` names a folder of the May 1997
English retail CD, `ATLANTIS_DATA_FR1997` one of the August 1997 French
retail CD, `ATLANTIS_DATA_FR1997_MAY` one of the May 1997 French retail CD
(the first pressing), `ATLANTIS_DATA_DE1997` one of the German retail CD,
`ATLANTIS_DATA_DE_MAY97` a folder of the German retail CD's first
pressing's images (its `.iso` files: the May 1997 build; `tests/german_cd_may.rs`:
every dialog line's rows against the build's breaker under emulation,
its DOS code page letters, one subtitle's pixels, the LOAD list's `ß`,
the credits fonts of the disc in the drive, a new game to its first
dialog, a save and its load from the player screen and the LOAD list;
its tables, archives and edition in `atlantis-data`'s tests),
`ATLANTIS_DATA_EN_US97` a folder of the US retail CD's images (its
`.iso` files: Interplay's August 1997 build; `tests/us_cd.rs`: every
dialog line's rows against the build's breaker under emulation, its
menu font advances and fixes, a new game to its first dialog, a save and
its load; its tables, archives and edition in `atlantis-data`'s tests),
`ATLANTIS_DATA_CS` a folder of the Czech CD's images (its `.iso`
files: the 1.01 program over Bohemia Interactive's archives;
`tests/cs_cd.rs`: every dialog line's rows against the program's breaker
under emulation, the Windows-1250 letters and the subtitle font's glyphs
for them, the menu fonts' glyphs and widths, the edition and fixes, a new
game with a name typed in Czech letters to its first dialog, a save and
its load),
`ATLANTIS_DATA_PTBR` a folder of the Brazilian CD's images (its `.iso`
files) or of its `atlantis.exe` and archives (`tests/pt_cd.rs`: every dialog line's rows against the build's
breaker under emulation, the Windows-1252 letters and the subtitle font's
glyphs for them, the build's tables and menu fonts and widths, the
edition and fixes, a new game with a name typed in Portuguese letters to
its first dialog, a save and its load, every chapter the scripts reach
entered as the chapter changes enter it), `ATLANTIS_SAVES_PTBR` a folder
of checkpoints written by the original (`pa<N>.gam`; every chapter's
resumed on the Brazilian CD from the player screen to its place),
`ATLANTIS_DATA_PL` a folder of the Polish CD's images (its `.iso` files)
or of its `atlantis.exe` and archives (`tests/pl_cd.rs`: the Windows-1250
letters and the subtitle font's glyphs for them, the build's tables and
menu fonts and widths, the edition and fixes, a new game with a name typed
in Polish letters to its first dialog, a save and its load, every chapter
the scripts reach),
`ATLANTIS_DATA_NL1997` one of the Dutch retail CD,
`ATLANTIS_DATA_SV1997` one of the Swedish retail CD,
`ATLANTIS_DATA_ES1997` / `ATLANTIS_DATA_IT1997` ones of the Spanish /
Italian retail CD,
`ATLANTIS_DATA_PATCH101` a CD installation with the patch 1.01
executable, `ATLANTIS_DATA_PATCH101_DE` the patch's `atlantis.exe` beside
the German CD's archives, `ATLANTIS_DATA_PATCH101_NL` /
`ATLANTIS_DATA_PATCH101_SV` / `ATLANTIS_DATA_PATCH101_ES` /
`ATLANTIS_DATA_PATCH101_IT` the same beside the Dutch / Swedish / Spanish
/ Italian CD's,
`ATLANTIS_ISO_FR` / `ATLANTIS_ISO_DE` / `ATLANTIS_ISO_SV` /
`ATLANTIS_BIN_EN` / `ATLANTIS_BIN_NL` folders of the French, German and
Swedish CDs' ISO images and the English and Dutch CDs' raw .bin images,
`ATLANTIS_MDF_ES` / `ATLANTIS_NRG_IT` folders of the Spanish CD's .mdf and
the Italian CD's Nero .nrg images (for the disc-image reader),
`ATLANTIS_ISO_ZH_TW` / `ATLANTIS_BIN_ZH_CN` folders of the Traditional
Chinese CD's ISO images and the Simplified Chinese CD's raw .bin images,
`ATLANTIS_ISO_UNKNOWN` a folder of images of an edition not supported
(the report test, skipped when the edition opens), `ATLANTIS_GOG` a folder of the GOG.com languages'
trees (`en-US`, `fr-FR`, ...) and `ATLANTIS_GOG_FR` the French GOG.com
installation, for the tests of those builds. Cryo's DVD:
`ATLANTIS_DVD_A_FILES` / `ATLANTIS_DVD_B_FILES` copies of its sides (the
folders holding `FACE_A` / `FACE_B`), `ATLANTIS_DVD_A` / `ATLANTIS_DVD_B`
the images of the sides (`.iso` files), `ATLANTIS_PERFECT_EDITION` the
Perfect Edition's folder (`atlantis-data/tests/dvd.rs`: every language
from the copies and from the images, the tables, the Japanese folder's
files, the Perfect Edition; `atlantis-engine/tests/dvd.rs`: every dialog
line's rows against each build's breaker under emulation (the Japanese
build's on its Japanese and English lines), each language's new game to
its first dialog, a save and its load from the player screen and the LOAD
list, the bug fixes listed, the DOS letters, the Japanese logos' error
boxes with and without their fix, its SUBTITLES button and script reloads,
its sprite LOAD list; `atlantis-engine/tests/japanese_font.rs`: the
Japanese scripts in the bundled font, and MS PGothic from a
`msgothic.ttc` in `ATLANTIS_FONTS_DIR` or a Windows' font folder; the
library's DVD editions in `atlantis-app`); with `ATLANTIS_DVD_SHOTS` they
write their screens there (`dvd-<language folder>-first-dialog.png`,
`dvd-<language folder>-load-list.png`, `dvd-JAP-load-list-rows.png`,
`library-dvd.png`, `library-dvd-end.png`). For Atlantis II,
`ATLANTIS2_DATA` names the installed folder (`atlantis2.exe`, `wam\`,
`scenar\`...) and `ATLANTIS2_DISCS` a folder of its four CDs' images (or
copies), `ATLANTIS2_GOG` GOG.com's installation (only read; `tests/gog.rs`:
the folder, the web's and the canoe's textures, a new game to the shaman's
dialogs with 1.01's subtitles, a save and a load, dialog 398 over film 66;
the 1.01 subtitles in `tests/dialogs.rs`, the listener table in
`tests/place_sounds.rs`, and `tests/flow.rs`'s whole game with the mouse
played again on it, its pictures written as `gog-*.png` with
`ATLANTIS2_PNG_DIR`), `ATLANTIS2_PATCH101` the 1.01 patch's
`atlantis2.exe` (`tests/gog.rs` puts it beside links to
`ATLANTIS2_DATA`'s folders: a CD installation patched to 1.01),
`ATLANTIS2_DATA_US`, `ATLANTIS2_DISCS_US` the North American CD's installed
folder and its CDs (`tests/us_cd.rs`: the edition's name, its files, every
subtitle against the executable's layout, the three intro films, the spider's
textures, China without `ronfle`, the browser's way of opening it, a film's
subtitles at 800 x 600; `tests/flow.rs`'s whole game with the mouse played
again on it, `us-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_IT_COLLECTION` the Italian *Atlantis Collection*'s installed
folder (`tests/it_collection.rs`: the launcher passed over, the edition's name,
one byte against GOG's 2018 `Game.exe`, the `loc` files, every subtitle against
the executable's layout, every letter, the voices, the film tracks, the three
intro films, the music, a subtitle, the menu and a save; `tests/flow.rs`'s whole
game with the mouse played again on it, `it-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_PL`, `ATLANTIS2_DISCS_PL` the Polish CD's installed folder
(`data1.cab` of its first disc extracted) and its CDs (`tests/pl_cd.rs`: the
executable by its MD5, the edition's name and language, Windows-1250, the
`loc` files, every subtitle laid out, every letter a glyph unlike its base
letter and unlike its Windows-1252 reading, the Polish letters in every font,
the spider's renamed textures and its web drawn as on the French CD, a
subtitle, the main menu's tooltip and a save, the browser's way of opening
it; `tests/flow.rs`'s whole game with the mouse played again on it;
`pl-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_DE`, `ATLANTIS2_DISCS_DE` the German CD's installed folder
(`data1.cab` of its first disc extracted) and a folder holding its four CD
images, other images beside them passed over (`tests/de_cd.rs`: the
executable by its MD5, its `.rdata` and `.data` against the French CD's,
the edition's name and language, the `loc` files, every subtitle laid out,
every letter a glyph, the German film tracks against GOG's German, a
subtitle with its voices against GOG's German, the main menu's tooltip and a
save, the browser's way of opening it; `tests/flow.rs`'s whole game with the
mouse played again on it; `de-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_ES`, `ATLANTIS2_DISCS_ES` the Spanish CD's installed folder
(`data1.cab` of its first disc extracted) and a folder holding its four CD
images (`tests/es_cd.rs`: the executable by its MD5, its `.rdata` and
`.data` against the Polish CD's, the edition's name and language, the `loc`
files against GOG's Spanish, every subtitle laid out, every letter a glyph,
the Spanish film tracks against GOG's Spanish, the spider's renamed textures
and its web drawn as on the French CD, the intro with the distributor's
logo, a subtitle with its voices against GOG's Spanish, the main menu's
tooltip and a save, the browser's way of opening it; `tests/flow.rs`'s whole
game with the mouse played again on it; `es-*.png` with
`ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_SV`, `ATLANTIS2_DISCS_SV` the Swedish CD's installed folder
(`data1.cab` of its first disc extracted) and a folder holding its four CD
images (`tests/sv_cd.rs`: the executable by its MD5 and against the 1.01
patch's (`ATLANTIS2_PATCH101`), the edition's name and language, the `loc`
files against the Polish CD's lines and objects, every subtitle laid out,
every letter a glyph, the Swedish film tracks, the spider's renamed
textures and its web drawn as on the French CD, the intro with the
distributor's logo (against GOG's French `INTROSWE.HNM`), a subtitle with
its voices, none the Polish CD's, the main menu's tooltip and a save, the
browser's way of opening it; `tests/flow.rs`'s whole game with the mouse
played again on it; `sv-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_CS`, `ATLANTIS2_DISCS_CS` the Czech CD's installed folder
(`data1.hdr` and `data1.cab` of its first disc extracted) and a folder
holding its four CD images (`tests/cs_cd.rs`: the executable by its MD5
and against the North American CD's, every installed file but `loc`'s
against that CD's, the edition's name and language, the `loc` files
against its lines and objects, every subtitle laid out, every letter a
glyph in Windows-1250, the Czech film tracks, the spider and its web drawn
as on the North American CD, the intro with Bohemia Interactive's logo, a
subtitle with its voices, none the North American CD's, the main menu's
tooltip and a save, the browser's way of opening it through the `.bin`
images; `tests/flow.rs`'s whole game with the mouse played again on it;
`cs-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_DATA_ZH`, `ATLANTIS2_DATA_ZH_EN`, `ATLANTIS2_DISCS_ZH` the
Taiwanese release's installed folders (`data1.cab` of its Traditional
Chinese and of its English disc 1 extracted) and a folder holding its five
CD images (`tests/zh_cd.rs`: the executables by their MD5, the Chinese
one against the 1.01 patch's, every installed file against the Polish
CD's, the editions' names and languages, each half's own disc 1 taken,
the `loc` files against the North American CD's lines and objects, the
shipped font's code pages and missing ideographs, every subtitle against
the 1.01 executable's layout under emulation, every character a glyph of
the port's Noto Serif TC, the English voices and film tracks, both disc
1s' intros with Interwise's logo, a subtitle on four rows, the main menu's
tooltip and a save, the browser's way of opening both halves;
`tests/flow.rs`'s whole game with the mouse played again on each half;
`zh-*.png` with `ATLANTIS2_PNG_DIR`),
`ATLANTIS2_GOG_EN`, `ATLANTIS2_GOG_DE`, `ATLANTIS2_GOG_ES` GOG.com's English,
German and Spanish installations and `ATLANTIS2_GOG_OLD` a folder holding
`1.0/Atlantis 2/Game.exe` and `1.0-w10/Atlantis 2/Game.exe`, GOG's older
builds (`tests/gog_languages.rs`: per language the edition's name, the
`loc` files, every subtitle against the 1.01 executable's layout under
emulation, `tests/golden/subtitles_101_gog_*.txt`, every letter a glyph,
every voice decoded, the film tracks, a new game to the shaman's dialog
with a subtitle drawn, `gog-<language>-*.png` with `ATLANTIS2_PNG_DIR`;
the older `Game.exe` byte for byte against the current one, and booted).
An Atlantis II test whose data is missing fails, saying which variable it
needs, unless `ATLANTIS2_SKIP_DATA_TESTS=1` asks for the game-data tests
to be skipped (the CI's builds set it); a skipped test writes a
`SKIPPED <test>: <what is missing>` line that `cargo test` shows
(`atlantis2_data::testing`). With `ATLANTIS2_PNG_DIR` set, `tests/skull.rs`'s and
`tests/ogham.rs`'s played games write their screens there
(`pz-skull-*.png`, `pz-ogham-*.png`), and with `ATLANTIS2_SHOTS` set
`tests/cross.rs`'s and the Chinese puzzles' (`tests/figurines.rs`,
`chest.rs`, `wheels.rs`, `dragon.rs`, `turtle.rs`, `labyrinth.rs`:
`pz-cross-*.png`, `pz-figurines-*.png`, `pz-chest-*.png`,
`pz-wheels-*.png`, `pz-dragon-*.png`, `pz-turtle-*.png`,
`pz-labyrinth-*.png`) and `tests/xibalba.rs`'s canoe (`pz-canoe-*.png`); the expected frames, matrices, zone picks, heads, lip-sync
weights, dialog lines, dialog frames, subtitle layouts, music fades,
script results and save files come from the original `atlantis2.exe` run under emulation
(Tibet's moves pass by pass, the place animations tick by tick, the
screen centre and the clicks on sprites pass by pass with the texel under
the centre given, every SPW frame of Tibet and the first of every other
file, every `AFF_SPR` and `AFF_SPRTRS50` of the installed banks with
`spr_p5.dll` and `spr_p6.dll`, the
subject menu's cells and click grid, the shaman's subjects along chapter
75, every `/set` line of Ireland's, Yucatán's and China's chapters
through the handler, the special events, the zoom of a move,
Brigid's cross's hooks, frame tables and pictures, the skull puzzle's
hooks, frame lists, clicks with chapter 7 and drawing, the ogham stones'
moves and drawing, the blackbird songs' draws, clicks and warp frames,
the figurines' slots, hooks, check, dispatcher, warp frame with chapter
47, step and drawing, the Chinese chest's hooks, dispatchers, clicks with chapter 47 and
drawing, the five wheels' hooks, check, zone clicks with chapter 55 and
drawing, the pearl and dragon's hooks, steps, frames at five tick rates,
clicks with chapter 58 and drawing, the turtle ring's hooks, tick,
dispatchers, clicks and arrivals with chapter 46 and drawing, the
labyrinth souls' cells, visibility tests, random drops, entry, delay,
tick, warp frames with chapter 60, dispatchers and drawing, the canoe's
loading and every frame of a played canoe, under both CPU routines,
every frame of the 1086 `.hnm` files of the four discs (the videos
decoded over surfaces filled with 0xa5a5 rather than zeroed, as the
original never clears them, with the same frames; each video ends on
its frame count, a size-0 dword right after its last counted
superchunk), the dialog videos'
blend with the RGB565 and RGB555 tables at 640 and 800 pixels a row,
the 161 sound files decoded whole, each music's start;
the credits' text widths are checked against GDI's widths of the font
measured on Windows 98 SE and Windows 11;
names of `defnames.con`
entries are written by section and index in the script files and filled
in from the game's file by the tests):

```sh
ATLANTIS_DATA=/path/to/game ATLANTIS_DATA_1997=/path/to/1997 \
ATLANTIS_DATA_FR1997=/path/to/fr1997 ATLANTIS_DATA_FR1997_MAY=/path/to/fr1997may \
ATLANTIS_DATA_DE1997=/path/to/de1997 ATLANTIS_DATA_NL1997=/path/to/nl1997 \
ATLANTIS_DATA_DE_MAY97=/path/to/de-may-1997-images \
ATLANTIS_DATA_EN_US97=/path/to/us-1997-images ATLANTIS_DATA_CS=/path/to/czech-images \
ATLANTIS_DATA_SV1997=/path/to/sv1997 ATLANTIS_DATA_ES1997=/path/to/es1997 \
ATLANTIS_DATA_IT1997=/path/to/it1997 ATLANTIS_DATA_PATCH101=/path/to/patch101 \
cargo test --release
```

The expected values in the tests are digests and numbers computed by the
original game's own code; they contain no game data.

## Roadmap

| Phase | Content |
|---|---|
| 0 | archives, executable tables, detection; one panorama in a window and in the browser |
| 1 | navigation: places, zones, cursor, sprites, transition videos, ambient sounds |
| 2 | scripts, dialogs, subtitles, voices, music |
| 3 | inventory, menus, players and checkpoints |
| 4 | 3D talking heads |
| 5 | the 17 puzzles |
| 6 | packages for each platform, web build, folder picker, saves in the browser |

Atlantis II, on the `a2/m0` branch:

| Milestone | Content |
|---|---|
| M0 | detection, the file layer, the cube renderer: a new game shows the first Tibet panorama, checked against the original's frames (done) |
| M1 | Tibet playable: navigation, scripts, dialogs with the 3D talking heads, inventory, menus, saves |
| next | the other worlds: Ireland (its places, chapters, dialogs, place sounds, transition sprites, its four puzzles, the way back to Tibet; done), China without its puzzles (its places and links, chapters, dialogs, place sounds, the zoom of a move, the picture viewer, the special events, the way back; done), China's seven puzzles (done), Yucatán with its grids (done), Xibalba and its three puzzles (done), the space-travel hub, Shamballa and Atlantis without their two puzzles, the end of the game (done), the fireflies and the octopus fight (done): the whole game plays |

Atlantis III, merged for 0.6.0:

| Milestone | Content |
|---|---|
| M0 | detection, the file layer, every file of `Datas\` read, every sprite drawn (done) |
| M1 | the start-up, the intro, the new game, the first places and moves (done) |
| M2 | the Hoggar playable: dialogs, heads, subtitles, inventory, saves, menus (done) |
| M3 | every world and chapter, the whole story replayed against the original's interpreter (done) |
| M4 | every puzzle, the story played from the player's input, the 32-bit display, the desktop and web front ends (done) |
| next | other editions (none known yet), reports from players |

