//! The dialog body video, `HnmStream` (@ 0x0046b4e0 open, @ 0x0046b750
//! next frame, @ 0x0046b790 draw, @ 0x0046b840 frame number): an HNM6
//! video of `datas_a2\hnm\dial\` looped while a line plays, drawn into the
//! back buffer through its `AL` mask.
//!
//! The stream shares the cinematic player's state (@ 0x00616800..): the
//! open (@ 0x0040b7a0) reads the header, then decodes two frames, so the
//! frame shown first is frame 1 and the frame number is 1; each next frame
//! adds 1; once the last frame is decoded (the end test @ 0x0040bd90:
//! decoded ≥ the header's count) the next call rewinds (@ 0x0040bef0:
//! frame 0 decoded again), decodes frame 1 and sets the number back to 1.
//! A 41-frame video thus shows frames 1..40 in a loop, and the head is
//! posed at the same numbers.
//!
//! The end test also ends a video when the first dword of the player's
//! read buffer is 0 (@ 0x0040bdda), a buffer this build never writes
//! (`GlobalAlloc` without zeroing): the cinematics play, so it is not 0 in
//! the game and the frame count decides, as here.

use std::cell::OnceCell;
use std::sync::Arc;

use atlantis_codecs::{AlphaTables, DecodeError, HnmVideo};

/// The dialog's video stream.
pub struct HnmStream {
    path: String,
    data: Arc<[u8]>,
    video: HnmVideo<Arc<[u8]>>,
    /// The frame number (+0x14): −1 before the first frame.
    number: i32,
    /// The end flag of the player (@ 0x005da188).
    ended: bool,
    tables: AlphaTables,
    /// The HD mode's cut edges of the whole loop ([`video_edges`]),
    /// decided the first time they are asked for.
    edges: OnceCell<Option<(bool, bool)>>,
}

impl HnmStream {
    /// `HnmStream::Open` (@ 0x0046b4e0): opens `data` (the file `path`),
    /// builds the RGB565 blend tables and decodes two frames.
    pub fn open(path: &str, data: Arc<[u8]>) -> Result<HnmStream, DecodeError> {
        let video = HnmVideo::new(data.clone())?;
        let mut s = HnmStream {
            path: path.to_string(),
            data,
            video,
            number: -1,
            ended: false,
            tables: AlphaTables::new(false),
            edges: OnceCell::new(),
        };
        s.next_frame()?;
        s.next_frame()?;
        if s.video.alpha().is_none() {
            // `ATTENTION: ouverture d'un HNM sans ALPHA`
            log::info!("{path}: no AL mask, drawn opaque");
        }
        Ok(s)
    }

    /// The file name the stream was opened with.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// One frame of the player (@ 0x0040c140), then the end test.
    fn decode(&mut self) -> Result<(), DecodeError> {
        match self.video.next_frame() {
            Some(Err(e)) => return Err(e),
            Some(Ok(_)) => {}
            None => self.ended = true,
        }
        let count = self.video.frame_count();
        if self.video.frames_decoded() >= count {
            self.ended = true;
        }
        Ok(())
    }

    /// `FUN_0046b750`: the next frame; at the end, back to frame 1.
    pub fn next_frame(&mut self) -> Result<(), DecodeError> {
        if !self.ended {
            self.decode()?;
            self.number += 1;
            return Ok(());
        }
        // @ 0x0040bef0: seek to the first superchunk, decode it into the
        // same surfaces, then one more frame.
        let old = std::mem::replace(&mut self.video, HnmVideo::new(self.data.clone())?);
        self.video = HnmVideo::with_buffers(self.data.clone(), old.into_buffers())?;
        self.ended = false;
        self.decode()?;
        self.ended = false;
        self.decode()?;
        self.number = 1;
        Ok(())
    }

    /// `FUN_0046b840`: the frame number, 0 while it is negative.
    pub fn number(&self) -> i32 {
        self.number.max(0)
    }

    /// The HD mode (a port addition): which pixels of a `pitch`-wide
    /// picture [`HnmStream::draw`] draws the character over, 1 where the
    /// `AL` mask's alpha is not 0 (every pixel of the frame without a
    /// mask), else 0, into `out`.
    pub fn coverage(&self, out: &mut [u8], pitch: usize) {
        coverage(&self.video, out, pitch);
    }

    /// The HD mode's widescreen picture (a port addition): the edges of
    /// the 4:3 picture that cut the character, left and right, the same
    /// for every frame of the line ([`video_edges`]).
    pub fn edges(&self) -> Option<(bool, bool)> {
        *self.edges.get_or_init(|| video_edges(self.data.clone()))
    }

    /// Whether the frame shown has an `AL` mask.
    pub fn has_alpha(&self) -> bool {
        self.video.alpha().is_some()
    }

    /// The frame shown (640 x 480 RGB565).
    pub fn frame(&self) -> &[u16] {
        self.video.frame()
    }

    /// `FUN_0046b790`: draws the frame into `dst` (rows of `pitch` pixels):
    /// through its `AL` mask (@ 0x0046b9b0), or opaque without one (@
    /// 0x004b6cc0, the overlapping rectangle from (0, 0)).
    pub fn draw(&self, dst: &mut [u16], pitch: usize, height: usize) {
        let (w, h) = (self.video.width(), self.video.height());
        match self.video.alpha() {
            Some(al) => {
                if let Err(e) = self.tables.blend(self.video.frame(), dst, al, w, h, pitch) {
                    log::warn!("{}: {e}", self.path);
                }
            }
            None => {
                let frame = self.video.frame();
                for y in 0..h.min(height) {
                    let n = w.min(pitch);
                    dst[y * pitch..y * pitch + n].copy_from_slice(&frame[y * w..y * w + n]);
                }
            }
        }
    }
}

/// [`HnmStream::coverage`] of the frame `video` shows.
fn coverage(video: &HnmVideo<Arc<[u8]>>, out: &mut [u8], pitch: usize) {
    out.fill(0);
    let (w, h) = (video.width(), video.height());
    if w == 0 || pitch < w {
        return;
    }
    let rows = h.min(out.len() / pitch);
    let Some(runs) = video.alpha() else {
        for y in 0..rows {
            out[y * pitch..y * pitch + w].fill(1);
        }
        return;
    };
    let mut p = 0usize;
    for pair in runs.as_chunks::<2>().0 {
        let (n, a) = (usize::from(pair[0]) + 1, pair[1]);
        if a != 0 {
            for q in p..(p + n).min(w * rows) {
                out[(q / w) * pitch + q % w] = 1;
            }
        }
        p += n;
        if p >= w * h {
            break;
        }
    }
}

/// The HD mode's widescreen picture (a port addition): whether the left
/// and the right edges of the 4:3 picture cut a dialog video's character,
/// decided once for the whole line from every frame its loop shows
/// (frames 1 to the last, [`HnmStream::next_frame`]): an edge cutting
/// the character in any of them cuts it for the line. The original draws
/// every frame at the screen's origin (@ 0x0046b790), so the character
/// keeps its place for the whole line; decided frame by frame, a
/// character reaching an edge in some frames only was moved to the wide
/// picture's edge and back. `None` for a video that is not 640 x 480.
pub fn video_edges(data: Arc<[u8]>) -> Option<(bool, bool)> {
    let (sw, sh) = (crate::hd::SCREEN_W, crate::hd::SCREEN_H);
    let mut video = HnmVideo::new(data).ok()?;
    if (video.width(), video.height()) != (sw, sh) {
        return None;
    }
    let count = video.frame_count().max(1);
    let mut body = vec![0u8; sw * sh];
    let (mut left, mut right) = (0, 0);
    for k in 0..count {
        match video.next_frame() {
            Some(Ok(_)) => {}
            Some(Err(_)) => return None,
            None => break,
        }
        // Frame 0 is shown only when it is the video's one frame.
        if k == 0 && count > 1 {
            continue;
        }
        coverage(&video, &mut body, sw);
        let (l, r) = atlantis_engine::hd::dialog_edge_rows(&|i| body[i] != 0);
        left = left.max(l);
        right = right.max(r);
    }
    Some((
        atlantis_engine::hd::dialog_edge_cut(left),
        atlantis_engine::hd::dialog_edge_cut(right),
    ))
}
