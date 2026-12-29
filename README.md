# phash-video

Version 0.1.0

Rust implementation of libpHash video fingerprints using scene detection and keyframe DCT hashes.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| libpHash | **99.08%** | 86.64×–140.16× | 4/4 | 4/4 |

The reference decodes and scales video. Rust receives decoded frames and thumbnails.

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-phash-video.git --branch main phash-video
```

```rust
use phash_video::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = phash_video::hash(&[image, image], &[127; 1024 * 2]).unwrap();
```

Start at frame zero and sample every `step = round(fps / 2)` frames. Supply `floor(frame_count / step)` samples, between 1 and 16,384. Repeat each full-resolution gray8 pixel across three channels in row-major order, with each side between 1 and 4096 pixels. Concatenate one bicubic 32×32 gray8 thumbnail per sample in `thumbnails`, using 1024 bytes each.

The `Vec<u64>` contains one 64-bit DCT hash per selected keyframe in time order. A single sample yields an empty vector. The source compares sequences with `ph_dct_videohash_dist` using a threshold of 21.

Differences between 64-bin luma histograms identify scene changes. The hash uses the corresponding thumbnail, so generate it directly from the same source frame.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

Sizes list frame count, width and height. The C++ reference opens a lossless FFV1 clip and scales its frames. Rust receives decoded RGB and 32×32 luma thumbnails.

### `hash` vs. libpHash

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | **99.29% less** | 140.16× | 40.553 | 5,683.769 |
| 28×317×188 noise | **99.14% less** | 116.25× | 2,589.742 | 301,068.663 |
| 50×96×64 two scenes | **99.01% less** | 101.46× | 383.428 | 38,902.111 |
| 65×63×53 motion | **98.85% less** | 86.64× | 249.134 | 21,585.697 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 21×32×32 cuts | 508.9 | 9181.8 | 24,659 |
| 28×317×188 noise | 7413.0 | 403,976 | 386.1 |
| 50×96×64 two scenes | 4063.6 | 80,599 | 2608.1 |
| 65×63×53 motion | 472.5 | 51,511 | 4013.9 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 124.9 | 5862.2 | 2.18 | 17.92 | 1.41 | 7.27 |
| 28×317×188 noise | 4718.2 | 310,630 | 6.71 | 19.76 | 5.94 | 15.15 |
| 50×96×64 two scenes | 724.7 | 35,834 | 3.03 | 18.22 | 2.26 | 8.15 |
| 65×63×53 motion | 728.0 | 22,704 | 2.79 | 18.11 | 2.01 | 8.15 |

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
| 21×32×32 cuts | 73.63 | 2022.8 | 123.1 | 1.87 | 99.59% | 1232 | 0 | 9 |
| 28×317×188 noise | 5120.9 | 1854.0 | 4718.2 | 0 | 99.12% | 19 | 0 | 4 |
| 50×96×64 two scenes | 465.0 | 2419.6 | 724.7 | 0 | 99.56% | 130 | 0 | 4 |
| 65×63×53 motion | 484.2 | 2747.2 | 728.0 | 0 | 97.89% | 200 | 0 | 5 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 21×32×32 cuts | 2.02 | 2.18 | 1.39 | 132 | 0 |
| 28×317×188 noise | 6.61 | 6.71 | 5.92 | 132 | 0 |
| 50×96×64 two scenes | 2.73 | 3.03 | 2.23 | 132 | 0 |
| 65×63×53 motion | 2.62 | 2.79 | 1.99 | 132 | 0 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Rust timings use the shared libraries from release/0.1. The reference measurements come from a separate run on the same inputs. CPU load can differ between runs.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust checks the local cut criterion first. If a candidate is at most twice the largest neighboring distance within ten samples, it skips the wider mean and deviation calculation that libpHash performs first. A tie for the lowest distance within a scene selects the earliest candidate. The file decoder and bicubic scaling run outside this API, so their cost is excluded from the Rust timings.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [pHash reference source](https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-phash-video/blob/main/LICENSE).
