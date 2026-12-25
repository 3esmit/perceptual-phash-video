//! libpHash video fingerprint. Scene detection uses full-resolution luma,
//! while the DCT uses a separate bicubic conversion of the original frame.

use crate::Rgb;
use perceptual_lib_dct as lib_dct;
use perceptual_lib_mh::blur_line;
use std::array;

const SIDE: usize = 32;
const AREA: usize = SIDE * SIDE;

/// Supply floor(frame_count / step) samples starting at frame zero, where
/// step = round(r_frame_rate / 2). Each sample has a gray8 frame replicated
/// into RGB and a matching 32×32 packed gray8 thumbnail in `thumbnails`.
pub fn hash(frames: &[Rgb<'_>], thumbnails: &[u8]) -> Vec<u64> {
    if frames.len() < 2 || frames.len().checked_mul(AREA) != Some(thumbnails.len()) {
        return Vec::new();
    }

    let mut previous = [0.0_f32; 64];
    let distances: Vec<f32> = frames
        .iter()
        .map(|frame| {
            let mut histogram = [0u32; 64];
            for pixel in frame.pixels.chunks_exact(3) {
                // CImg's floor(64 * value / 255), capped at bin 63.
                histogram[(pixel[0] >> 2) as usize] += 1;
            }
            let mut distance = 0.0;
            for (old, count) in previous.iter_mut().zip(histogram) {
                let current = count as f32;
                distance += (current - *old).abs();
                *old = current;
            }
            distance
        })
        .collect();

    keyframes(&distances)
        .into_iter()
        .map(|i| fingerprint(&thumbnails[i * AREA..(i + 1) * AREA]))
        .collect()
}

fn is_cut(distances: &[f32], i: usize) -> bool {
    // A cut must exceed twice every other distance in the local window.
    // This strict comparison also excludes ties for the local maximum.
    let start = i.saturating_sub(10);
    let end = (i + 11).min(distances.len());
    if distances[start..i]
        .iter()
        .chain(&distances[i + 1..end])
        .any(|&other| distances[i] <= 2.0 * other)
    {
        return false;
    }
    let window = &distances[i.saturating_sub(50)..(i + 51).min(distances.len())];
    let n = window.len() as f32;
    let mean = window.iter().sum::<f32>() / n;
    let deviation = window.iter().map(|d| (mean - d).abs()).sum::<f32>() / n;
    distances[i] > mean + 3.0 * deviation
}

fn keyframes(distances: &[f32]) -> Vec<usize> {
    let mut selected = Vec::new();
    let mut start = 0;
    for end in 1..distances.len() {
        if end + 1 == distances.len() || is_cut(distances, end) {
            // The first minimum wins. Adjacent boundaries select the latter.
            let mut best = start + 1;
            for i in start + 2..end {
                if distances[i] < distances[best] {
                    best = i;
                }
            }
            selected.push(best);
            start = end;
        }
    }
    selected
}

fn fingerprint(thumbnail: &[u8]) -> u64 {
    let mut gray = [0u8; AREA];
    gray.copy_from_slice(thumbnail);
    let mut scratch = [0.0; SIDE];
    for row in gray.chunks_exact_mut(SIDE) {
        blur_line(row, 1, &mut scratch);
    }
    for x in 0..SIDE {
        blur_line(&mut gray[x..], SIDE, &mut scratch);
    }
    let input = array::from_fn(|y| array::from_fn(|x| gray[y * SIDE + x] as f32));
    // libpHash returns an integer with the DC coefficient in bit zero.
    lib_dct::bits(&input)
        .into_iter()
        .enumerate()
        .fold(0, |word, (i, bit)| word | (u64::from(bit) << i))
}

#[test]
fn selects_first_minimum_between_cuts() {
    assert!(keyframes(&[]).is_empty());
    assert!(keyframes(&[100.0]).is_empty());
    assert_eq!(keyframes(&[100.0, 30.0]), [1]);
    let mut d = [10.0; 40];
    d[0] = 100.0;
    d[6] = 2.0;
    d[7] = 2.0;
    d[20] = 85.0;
    d[27] = 1.0;
    assert_eq!(keyframes(&d), [6, 27]);
    d[19] = 43.0;
    assert_eq!(keyframes(&d), [27]);
}

#[test]
fn matches_libphash_on_two_scenes() {
    // Reference: 2 fps gray8 FFV1 AVI with 25 copies of each pattern.
    let mut thumbnails = Vec::new();
    let mut pixels = Vec::new();
    for i in 0..50 {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let v = ((x * 37 + y * 17 + x * y) % 128) as u8;
                let gray = if i < 25 { v } else { 255 - v };
                thumbnails.push(gray);
                pixels.extend([gray; 3]);
            }
        }
    }
    let frames: Vec<_> = pixels
        .chunks_exact(3 * AREA)
        .map(|pixels| Rgb {
            width: SIDE,
            height: SIDE,
            pixels,
        })
        .collect();
    assert_eq!(
        hash(&frames, &thumbnails),
        [0x15b370e86ae1393d, 0xea4c8f07951ec6c3]
    );
}
