#![doc = include_str!("../README.md")]
//! libpHash video fingerprints for decoded frames and thumbnails.
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// Sample every `round(fps / 2)` frames starting at frame zero. Send gray8
/// repeated across all three channels, with each side up to 4096 pixels.
/// Concatenate one 32 × 32 bicubic gray8 thumbnail per frame in `thumbnails`.
/// Returns the selected keyframe hashes in chronological order.
///
/// Supply 1 to 16,384 frames. Invalid frame data or thumbnails return an error.
pub fn hash(frames: &[Rgb<'_>], thumbnails: &[u8]) -> Result<Vec<u64>, &'static str> {
    if frames.is_empty() {
        return Err("expected at least one video frame");
    }
    if frames.len() > 16384 {
        return Err("too many video frames");
    }
    if thumbnails.len() != frames.len() * 1024 {
        return Err("invalid keyframe thumbnails");
    }
    for frame in frames {
        if !(1..=4096).contains(&frame.width)
            || !(1..=4096).contains(&frame.height)
            || frame.pixels.len() != frame.width * frame.height * 3
        {
            return Err("invalid video frame");
        }
        if frame
            .pixels
            .chunks_exact(3)
            .any(|p| p[0] != p[1] || p[1] != p[2])
        {
            return Err("expected luma replicated in all three channels");
        }
    }
    Ok(algorithm::hash(frames, thumbnails))
}

#[test]
fn rejects_empty_and_malformed_frames() {
    assert_eq!(hash(&[], &[]), Err("expected at least one video frame"));
    let bad = Rgb {
        width: usize::MAX,
        height: 1,
        pixels: &[],
    };
    assert_eq!(hash(&[bad], &[0; 1024]), Err("invalid video frame"));
}

#[test]
fn requires_replicated_luma_and_one_thumbnail_per_frame() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0; 3],
    };
    assert_eq!(hash(&[frame], &[]), Err("invalid keyframe thumbnails"));
    assert!(hash(&[frame], &[0; 1024]).unwrap().is_empty());
    assert_eq!(hash(&[frame, frame], &[0; 2048]).unwrap(), [0]);
    let color = Rgb {
        pixels: &[255, 0, 0],
        ..frame
    };
    assert_eq!(
        hash(&[color], &[0; 1024]),
        Err("expected luma replicated in all three channels")
    );
}
