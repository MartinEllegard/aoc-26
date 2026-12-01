# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v2` | 1.79 µs | 1.00× | 1.54 µs | 1.78 µs ± 331 ns | 2.17 µs | 99900 | 32.0 KiB | 2.53 ms ± 687 µs |
| 01 | 1 | 2 | `day-01-rust-v1` | 38.8 µs | 21.7× | 34.8 µs | 39.2 µs ± 4.32 µs | 44.1 µs | 25369 | 144 KiB | 2.19 ms ± 659 µs |
| 01 | 2 | 1 | `day-01-rust-v2` | 1.75 µs | 1.00× | 1.62 µs | 1.78 µs ± 495 ns | 2.12 µs | 99900 | -16.0 KiB | 2.42 ms ± 722 µs |
| 01 | 2 | 2 | `day-01-rust-v1` | 34.6 µs | 19.8× | 30.2 µs | 34.9 µs ± 2.10 µs | 41.1 µs | 28470 | 208 KiB | 2.60 ms ± 853 µs |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-01 on Apple M3 Pro, macOS 27.2 (arm64), commit 8eaca50 (dirty)
- `day-01-rust-v2`: benchmarked 2026-12-01 on Apple M3 Pro, macOS 27.2 (arm64), commit 8eaca50 (dirty)
