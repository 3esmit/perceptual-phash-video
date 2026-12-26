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

## Implementation notes

Rust checks the local cut criterion first. If a candidate is at most twice the largest neighboring distance within ten samples, it skips the wider mean and deviation calculation that libpHash performs first. A tie for the lowest distance within a scene still selects the earliest candidate. The file decoder and bicubic scaling run outside this API, so their cost is excluded from the Rust timings.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Sizes list frame count, width and height. The C++ reference opens a lossless FFV1 clip and scales its frames. Rust receives decoded RGB and 32×32 luma thumbnails.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and libpHash e5bdad184

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 40.53 | 75.67 | 259.8 | 5683.8 | 9181.8 | 75.114× | 13,215 |
| 28×317×188 noise | 1926.6 | 4696.7 | 6174.8 | 301,069 | 403,976 | 64.102× | 212.9 |
| 50×96×64 two scenes | 368.9 | 706.3 | 1276.7 | 38,902 | 80,599 | 55.079× | 1415.8 |
| 65×63×53 motion | 247.0 | 504.3 | 958.9 | 21,586 | 51,511 | 42.805× | 1983.0 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 82.74 | 5862.2 | 2.05 | 17.92 | 1.31 | 7.33 |
| 28×317×188 noise | 4733.2 | 310,630 | 6.84 | 19.76 | 6.09 | 15.21 |
| 50×96×64 two scenes | 848.5 | 35,834 | 2.90 | 18.22 | 2.15 | 8.21 |
| 65×63×53 motion | 482.6 | 22,704 | 2.66 | 18.11 | 1.91 | 8.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 86,016 | 116 | 116 | 2 / 0 | 116 | 32 |
| 28×317×188 noise | 5,034,736 | 144 | 144 | 2 / 0 | 144 | 32 |
| 50×96×64 two scenes | 972,800 | 232 | 232 | 2 / 0 | 232 | 32 |
| 65×63×53 motion | 717,665 | 292 | 292 | 2 / 0 | 292 | 32 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 101.4 | 1084.1 | 82.74 | 0 | 100.01% | 660 | 0 | 0 |
| 28×317×188 noise | 4993.5 | 1022.3 | 4733.2 | 0 | 100.01% | 10 | 0 | 0 |
| 50×96×64 two scenes | 826.3 | 1313.5 | 848.5 | 0 | 100.01% | 70 | 0 | 0 |
| 65×63×53 motion | 468.7 | 1357.2 | 482.6 | 0 | 100.01% | 99 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 2.01 | 2.05 | 1.26 | 132 | 0 |
| 28×317×188 noise | 6.73 | 6.84 | 6.04 | 132 | 0 |
| 50×96×64 two scenes | 2.86 | 2.90 | 2.10 | 132 | 0 |
| 65×63×53 motion | 2.61 | 2.66 | 1.86 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 28×317×188 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 50×96×64 two scenes | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 65×63×53 motion | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 50×96×64 | libpHash 7b99cb07 | 13,046 | 14,057 | 30 and 32 bits differ |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-phash-video/blob/878faee76f41a7d6e825e768a5e1a5772ec633b5/LICENSE).
