use crate::pet::{Pet, PetKind, PetState, RgbaFrame};
use std::time::Duration;

// ─── Embedded sprite bytes ────────────────────────────────────────────────────
//
// At build time, cargo embeds the GIF files from assets/cat/ into the binary.
// Replace the placeholder paths with real sprites before releasing.

static IDLE_GIF: &[u8] = include_bytes!("../../assets/cat/idle.gif");
static WALK_GIF: &[u8] = include_bytes!("../../assets/cat/walk.gif");
static SLEEP_GIF: &[u8] = include_bytes!("../../assets/cat/sleep.gif");
static INTERACT_GIF: &[u8] = include_bytes!("../../assets/cat/interact.gif");
static ALERT_GIF: &[u8] = include_bytes!("../../assets/cat/alert.gif");

// ─── Cat ──────────────────────────────────────────────────────────────────────

pub struct Cat {
    idle_frames: Vec<RgbaFrame>,
    walk_frames: Vec<RgbaFrame>,
    sleep_frames: Vec<RgbaFrame>,
    interact_frames: Vec<RgbaFrame>,
    alert_frames: Vec<RgbaFrame>,

    walk_direction: f32,
}

impl Cat {
    pub fn new() -> Self {
        Self {
            idle_frames: decode_gif(IDLE_GIF),
            walk_frames: decode_gif(WALK_GIF),
            sleep_frames: decode_gif(SLEEP_GIF),
            interact_frames: decode_gif(INTERACT_GIF),
            alert_frames: decode_gif(ALERT_GIF),

            walk_direction: 1.0,
        }
    }
}

impl Pet for Cat {
    fn name(&self) -> &str {
        "Cat"
    }
    fn kind(&self) -> PetKind {
        PetKind::Cat
    }

    fn frames(&self, state: PetState) -> &[RgbaFrame] {
        match state {
            PetState::Idle => &self.idle_frames,
            PetState::Walk => &self.walk_frames,
            PetState::Sleep => &self.sleep_frames,
            PetState::Interact => &self.interact_frames,
            PetState::Alert => &self.alert_frames,
        }
    }

    fn tick(&mut self, _dt: Duration, state: PetState) -> Option<PetState> {
        let _ = state; // Animation completion is owned by StateMachine.
        None
    }

    fn walk_direction(&self) -> f32 {
        self.walk_direction
    }

    fn set_walk_direction(&mut self, dir: f32) {
        self.walk_direction = dir;
    }
}

// ─── GIF decoder ─────────────────────────────────────────────────────────────

/// Decode a GIF byte slice into a Vec of RGBA frames with per-frame delay.
pub const MAX_DECODED_BYTES: usize = 32 * 1024 * 1024;
const MAX_FRAMES: usize = 256;
const MAX_DIMENSION: u32 = 1024;

pub fn decode_gif(data: &[u8]) -> Vec<RgbaFrame> {
    match try_decode_gif(data) {
        Ok(frames) => frames,
        Err(e) => {
            log::warn!("GIF decode error: {e}");
            vec![placeholder_frame()]
        }
    }
}

pub fn try_decode_gif(data: &[u8]) -> anyhow::Result<Vec<RgbaFrame>> {
    use image::codecs::gif::GifDecoder;
    use image::{AnimationDecoder, ImageDecoder, Limits};
    use std::io::Cursor;

    let mut decoder = GifDecoder::new(Cursor::new(data))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_DECODED_BYTES as u64);
    decoder.set_limits(limits)?;
    let mut frames = Vec::new();
    let mut total_bytes = 0usize;
    for frame in decoder.into_frames() {
        anyhow::ensure!(frames.len() < MAX_FRAMES, "GIF exceeds frame limit");
        let frame = frame?;
        let (n, d) = frame.delay().numer_denom_ms();
        let delay_ms = n.checked_div(d).unwrap_or(100);
        let delay = Duration::from_millis(delay_ms.max(16) as u64);
        let img = frame.into_buffer();
        total_bytes = total_bytes
            .checked_add(img.as_raw().len())
            .ok_or_else(|| anyhow::anyhow!("GIF size overflow"))?;
        anyhow::ensure!(
            total_bytes <= MAX_DECODED_BYTES,
            "GIF exceeds decoded byte limit"
        );
        frames.push(RgbaFrame {
            width: img.width(),
            height: img.height(),
            pixels: img.into_raw(),
            delay,
        });
    }
    anyhow::ensure!(!frames.is_empty(), "GIF has no frames");
    Ok(frames)
}

/// 64×64 magenta placeholder — visible if a GIF fails to load.
fn placeholder_frame() -> RgbaFrame {
    let w = 64u32;
    let h = 64u32;
    let pixels = (0..w * h).flat_map(|_| [255u8, 0, 255, 255]).collect();
    RgbaFrame {
        pixels,
        width: w,
        height: h,
        delay: Duration::from_millis(100),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gif(width: u32, height: u32, count: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            for _ in 0..count {
                encoder
                    .encode_frame(image::Frame::new(image::RgbaImage::new(width, height)))
                    .unwrap();
            }
        }
        bytes
    }

    #[test]
    fn rejects_oversized_dimensions_and_frame_count() {
        assert!(try_decode_gif(&gif(MAX_DIMENSION + 1, 1, 1)).is_err());
        assert!(try_decode_gif(&gif(1, 1, MAX_FRAMES + 1)).is_err());
    }

    #[test]
    fn rejects_total_decoded_memory_and_corrupt_data() {
        assert!(try_decode_gif(&gif(1024, 1024, 9)).is_err());
        assert!(try_decode_gif(b"not a gif").is_err());
        let mut truncated = gif(8, 8, 1);
        truncated.truncate(truncated.len() / 2);
        assert!(try_decode_gif(&truncated).is_err());
    }

    #[test]
    fn embedded_sprites_decode() {
        for data in [IDLE_GIF, WALK_GIF, SLEEP_GIF, INTERACT_GIF, ALERT_GIF] {
            assert!(!try_decode_gif(data).unwrap().is_empty());
        }
    }
}
