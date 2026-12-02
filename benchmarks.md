# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Results

| Day | Part | Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 01 | 1 | 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.74 µs ± 266 ns | 2.62 µs | 99900 | 48.0 KiB | 1.52 ms ± 92.9 µs |
| 01 | 1 | 2 | `day-01-rust-v1` | 34.5 µs | 20.7× | 31.9 µs | 35.3 µs ± 2.80 µs | 47.5 µs | 28119 | 256 KiB | 1.55 ms ± 67.3 µs |
| 01 | 2 | 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.46 µs | 1.69 µs ± 202 ns | 2.17 µs | 99900 | 80.0 KiB | 1.54 ms ± 139 µs |
| 01 | 2 | 2 | `day-01-rust-v1` | 31.0 µs | 18.6× | 27.3 µs | 31.4 µs ± 2.09 µs | 39.7 µs | 31694 | 272 KiB | 1.55 ms ± 80.5 µs |
| 02 | 1 | 1 | `day-02-fsharp-v2` | 2.04 µs | 1.00× | 1.96 µs | 2.18 µs ± 373 ns | 3.00 µs | 99900 | 6.39 MiB | 3.16 ms ± 183 µs |
| 02 | 1 | 2 | `day-02-fsharp-v1` | 5.50 µs | 2.69× | 4.92 µs | 5.49 µs ± 1.65 µs | 7.08 µs | 99900 | 12.5 MiB | 3.15 ms ± 179 µs |
| 02 | 1 | 3 | `day-02-fsharp-v3` | 6.67 µs | 3.26× | 6.04 µs | 7.04 µs ± 3.25 µs | 10.3 µs | 99900 | 8.72 MiB | 3.17 ms ± 162 µs |
| 02 | 2 | 1 | `day-02-fsharp-v2` | 1.96 µs | 1.00× | 1.88 µs | 2.04 µs ± 287 ns | 2.75 µs | 99900 | 8.45 MiB | 3.09 ms ± 122 µs |
| 02 | 2 | 2 | `day-02-fsharp-v3` | 7.58 µs | 3.87× | 6.79 µs | 7.61 µs ± 1.08 µs | 9.67 µs | 99900 | 8.69 MiB | 3.21 ms ± 296 µs |
| 02 | 2 | 3 | `day-02-fsharp-v1` | 19.9 µs | 10.1× | 17.8 µs | 19.7 µs ± 2.12 µs | 25.2 µs | 50452 | 12.5 MiB | 3.15 ms ± 154 µs |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 4feae7b
- `day-01-rust-v2`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 4feae7b
- `day-02-fsharp-v1`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 4feae7b
- `day-02-fsharp-v2`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 4feae7b
- `day-02-fsharp-v3`: benchmarked 2026-12-02 on Apple M3 Pro, macOS 27.2 (arm64), commit 4feae7b
