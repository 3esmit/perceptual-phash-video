# perceptual-phash-video

Rust implementation of libpHash video fingerprints using scene detection and keyframe DCT hashes.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-phash-video.git perceptual-phash-video
```

```rust
use perceptual_phash_video::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_phash_video::hash(&[image, image], &[127; 1024 * 2]).unwrap();
```

Start at frame zero and sample every `step = round(fps / 2)` frames. Supply `floor(frame_count / step)` samples, between 1 and 16,384. Repeat each full-resolution gray8 pixel across three channels in row-major order, with each side between 1 and 4096 pixels. Concatenate one bicubic 32×32 gray8 thumbnail per sample in `thumbnails`, using 1024 bytes each.

The `Vec<u64>` contains one 64-bit DCT hash per selected keyframe in time order. A single sample yields an empty vector. The source compares sequences with `ph_dct_videohash_dist` using a threshold of 21.

Differences between 64-bin luma histograms identify scene changes. The hash uses the corresponding thumbnail, so generate it directly from the same source frame.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
