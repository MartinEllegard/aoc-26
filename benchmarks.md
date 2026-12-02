# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.75 µs ± 313 ns | 2.50 µs | 99900 | 48.0 KiB | 1.84 ms ± 784 µs |
| 01 | 1 | 2 | `day-01-rust-v1` | 34.8 µs | 20.9× | 31.8 µs | 35.6 µs ± 2.48 µs | 45.2 µs | 27898 | 272 KiB | 1.68 ms ± 309 µs |
| 01 | 2 | 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.70 µs ± 408 ns | 2.25 µs | 99900 | 48.0 KiB | 1.78 ms ± 690 µs |
| 01 | 2 | 2 | `day-01-rust-v1` | 31.2 µs | 18.7× | 27.1 µs | 31.8 µs ± 2.87 µs | 40.5 µs | 31297 | 224 KiB | 1.74 ms ± 496 µs |
| 02 | 1 | 1 | `day-02-fsharp-v1` | 5.04 µs | 1.00× | 4.83 µs | 5.26 µs ± 2.47 µs | 7.08 µs | 99900 | 12.5 MiB | 3.76 ms ± 783 µs |
| 02 | 2 | 1 | `day-02-fsharp-v1` | 19.3 µs | 1.00× | 17.7 µs | 19.9 µs ± 15.8 µs | 25.5 µs | 49991 | 8.75 MiB | 3.43 ms ± 465 µs |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 385345e (dirty)
- `day-01-rust-v2`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 385345e (dirty)
- `day-02-fsharp-v1`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 385345e (dirty)
