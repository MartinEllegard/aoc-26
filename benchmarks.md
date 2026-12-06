# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Day 01, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.76 µs ± 341 ns | 3.00 µs | 99900 | 48.0 KiB | 1.54 ms ± 229 µs |
| 2 | `day-01-rust-v1` | 34.6 µs | 20.8× | 31.6 µs | 35.2 µs ± 2.73 µs | 47.1 µs | 28154 | 272 KiB | 1.56 ms ± 102 µs |

## Day 01, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.58 µs | 1.00× | 1.50 µs | 1.62 µs ± 156 ns | 2.08 µs | 99900 | 32.0 KiB | 1.53 ms ± 174 µs |
| 2 | `day-01-rust-v1` | 30.3 µs | 19.2× | 27.0 µs | 30.8 µs ± 2.07 µs | 39.9 µs | 32263 | 256 KiB | 1.56 ms ± 66.3 µs |

## Day 02, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 2.04 µs | 1.00× | 1.96 µs | 2.10 µs ± 259 ns | 2.79 µs | 99900 | 6.38 MiB | 3.14 ms ± 180 µs |
| 2 | `day-02-go-v1` | 2.38 µs | 1.16× | 2.21 µs | 2.56 µs ± 595 ns | 4.25 µs | 99900 | 960 KiB | 1.96 ms ± 76.0 µs |
| 3 | `day-02-fsharp-v1` | 6.29 µs | 3.08× | 6.00 µs | 6.64 µs ± 2.85 µs | 8.79 µs | 99900 | 8.72 MiB | 3.17 ms ± 174 µs |

## Day 02, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 2.00 µs | 1.00× | 1.92 µs | 2.01 µs ± 218 ns | 2.71 µs | 99900 | 8.45 MiB | 3.08 ms ± 148 µs |
| 2 | `day-02-go-v1` | 2.04 µs | 1.02× | 1.92 µs | 2.08 µs ± 281 ns | 2.75 µs | 99900 | 832 KiB | 2.00 ms ± 150 µs |
| 3 | `day-02-fsharp-v1` | 7.04 µs | 3.52× | 6.79 µs | 7.20 µs ± 995 ns | 8.96 µs | 99900 | 8.69 MiB | 3.15 ms ± 196 µs |

## Day 03, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-03-rust-v2` | 6.75 µs | 1.00× | 6.25 µs | 6.93 µs ± 764 ns | 10.6 µs | 99900 | 96.0 KiB | 1.55 ms ± 99.2 µs |
| 2 | `day-03-rust-v3` | 17.4 µs | 2.57× | 17.0 µs | 17.7 µs ± 1.11 µs | 23.6 µs | 56298 | 288 KiB | 1.61 ms ± 202 µs |
| 3 | `day-03-rust-v1` | 51.4 µs | 7.62× | 50.2 µs | 53.1 µs ± 4.41 µs | 74.6 µs | 18606 | 192 KiB | 1.61 ms ± 97.0 µs |
| 4 | `day-03-fsharp-v1` | 12.4 ms | 1842× | 10.0 ms | 12.1 ms ± 809 µs | 13.1 ms | 75 | 8.83 MiB | 16.8 ms ± 529 µs |

## Day 03, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-03-rust-v2` | 118 µs | 1.00× | 109 µs | 144 µs ± 326 µs | 422 µs | 6866 | 96.0 KiB | 1.95 ms ± 825 µs |
| 2 | `day-03-rust-v3` | 1.08 ms | 9.20× | 1.05 ms | 1.10 ms ± 44.6 µs | 1.26 ms | 821 | 224 KiB | 3.05 ms ± 104 µs |
| 3 | `day-03-rust-v1` | 4.25 ms | 36.1× | 4.20 ms | 4.31 ms ± 129 µs | 4.64 ms | 210 | 128 KiB | 6.01 ms ± 326 µs |
| 4 | `day-03-fsharp-v1` | 89.5 ms | 761× | 87.4 ms | 90.0 ms ± 1.86 ms | 94.4 ms | 11 | 8.92 MiB | 94.8 ms ± 1.51 ms |

## Day 04, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-04-rust-v1` | 101 µs | 1.00× | 100 µs | 103 µs ± 4.58 µs | 125 µs | 9618 | 64.0 KiB | 1.75 ms ± 142 µs |

## Day 04, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-04-rust-v1` | 1.61 ms | 1.00× | 1.59 ms | 1.63 ms ± 37.6 µs | 1.75 ms | 553 | 272 KiB | 3.35 ms ± 545 µs |

## Day 05, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-05-rust-v1` | 5.21 µs | 1.00× | 4.79 µs | 5.34 µs ± 448 ns | 7.08 µs | 99900 | 512 KiB | 1.54 ms ± 109 µs |

## Day 05, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-05-rust-v1` | 1.41 ms | 1.00× | 1.38 ms | 1.41 ms ± 19.4 µs | 1.50 ms | 633 | 912 KiB | 3.47 ms ± 128 µs |

## Day 06, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-06-rust-v2` | 65.3 µs | 1.00× | 64.9 µs | 66.3 µs ± 3.01 µs | 80.1 µs | 14930 | 336 KiB | 1.65 ms ± 102 µs |
| 2 | `day-06-rust-v1` | 1.98 ms | 30.3× | 1.91 ms | 1.98 ms ± 33.7 µs | 2.06 ms | 452 | 896 KiB | 3.70 ms ± 144 µs |

## Day 06, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-06-rust-v2` | 76.0 µs | 1.00× | 75.2 µs | 79.1 µs ± 7.38 µs | 101 µs | 12517 | 480 KiB | 1.65 ms ± 108 µs |
| 2 | `day-06-rust-v1` | 1.96 ms | 25.8× | 1.93 ms | 1.99 ms ± 104 µs | 2.58 ms | 452 | 960 KiB | 3.77 ms ± 313 µs |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-01-rust-v2`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-02-fsharp-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-02-fsharp-v2`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-02-go-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-03-fsharp-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit ccb00a4
- `day-03-rust-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-03-rust-v2`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit 171cbc6
- `day-03-rust-v3`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit ccb00a4
- `day-04-rust-v1`: benchmarked 2026-12-04 on Apple M3 Pro, macOS 27.2 (arm64), commit 4cf9260
- `day-05-rust-v1`: benchmarked 2026-12-05 on Apple M3 Pro, macOS 27.2 (arm64), commit 6414f9a
- `day-06-rust-v1`: benchmarked 2026-12-06 on Apple M3 Pro, macOS 27.2 (arm64), commit 371c80f
- `day-06-rust-v2`: benchmarked 2026-12-06 on Apple M3 Pro, macOS 27.2 (arm64), commit 2870f31
