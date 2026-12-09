//! A dialog line lasts until its voice has been played
//! (atlantis3-gog-fr-3473408, `CDialogue::Perform` @ 0x00467120: the line
//! ends when its voice is loaded and no longer playing, asked of the sound
//! library at each 15 Hz tick), not when the voice's length has passed on
//! the game's clock. Here the output starts the voice half a second late,
//! as a slow read or a large output buffer would: the line must not be
//! cut before its last sample, and must end once it has been played.
//!
//! Needs the game: `ATLANTIS3_DATA`.

use atlantis3_data::A3Files;
use atlantis3_engine::audio::CHANNEL_VOICE;
use atlantis3_engine::{Game, Mode};

const RATE: u32 = 22050;
const TICK: f64 = 1.0 / 15.0;

#[test]
fn a_line_ends_when_its_voice_has_played() {
    let Some(dir) = atlantis3_data::testing::install_dir() else {
        return;
    };
    let mut g = Game::new(A3Files::open_dir(&dir).unwrap().0).unwrap();
    assert!(g.new_game());
    let mut t = 0.0;
    while g.mode() != Mode::Warp || g.video().is_some() {
        t += 1.0 / 30.0;
        g.step(t);
        if g.video().is_some() {
            g.finish_video();
        }
    }
    g.dialog_heads = false;
    g.set_clock(t);
    g.start_dialog_now(10, false);
    assert_eq!(g.dialog_line(), Some((10, 1)));
    assert!(g.audio.is_playing(CHANNEL_VOICE), "line 1 has a voice");
    let mut late = 0.5;
    let mut ticks = 0;
    loop {
        t += TICK;
        g.set_clock(t);
        // The output: nothing for the first half second, then real time.
        if late > 0.0 {
            late -= TICK;
        } else {
            g.audio
                .play_silently((TICK * f64::from(RATE)) as usize, RATE);
        }
        let queued = g.audio.is_playing(CHANNEL_VOICE);
        assert!(g.dialog_pass(true));
        let line = g.dialog_line().unwrap().1;
        if line != 1 {
            assert!(
                !queued,
                "line 1 cut at {ticks} ticks before its voice was played"
            );
            break;
        }
        assert!(queued || ticks == 0, "line 1 still on after its voice");
        ticks += 1;
        assert!(ticks < 15 * 60, "line 1 never ended");
    }
}
