# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Day 01, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.71 µs ± 337 ns | 2.21 µs | 99900 | 32.0 KiB | 1.52 ms ± 124 µs |
| 2 | `day-01-rust-v1` | 34.5 µs | 20.7× | 32.0 µs | 34.9 µs ± 1.73 µs | 42.9 µs | 28518 | 272 KiB | 1.56 ms ± 127 µs |

## Day 01, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.58 µs | 1.00× | 1.50 µs | 1.61 µs ± 129 ns | 2.00 µs | 99900 | 48.0 KiB | 1.52 ms ± 87.3 µs |
| 2 | `day-01-rust-v1` | 30.8 µs | 19.5× | 27.5 µs | 31.3 µs ± 2.24 µs | 40.9 µs | 31739 | 256 KiB | 1.56 ms ± 112 µs |

## Day 02, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 2.08 µs | 1.00× | 1.96 µs | 2.16 µs ± 220 ns | 2.83 µs | 99900 | 6.39 MiB | 3.19 ms ± 256 µs |
| 2 | `day-02-go-v1` | 2.38 µs | 1.14× | 2.17 µs | 2.44 µs ± 368 ns | 3.71 µs | 99900 | 976 KiB | 1.95 ms ± 86.2 µs |
| 3 | `day-02-fsharp-v1` | 6.29 µs | 3.02× | 6.00 µs | 6.63 µs ± 2.88 µs | 8.92 µs | 99900 | 8.72 MiB | 3.26 ms ± 472 µs |

## Day 02, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 1.96 µs | 1.00× | 1.92 µs | 2.00 µs ± 214 ns | 2.67 µs | 99900 | 8.45 MiB | 3.18 ms ± 351 µs |
| 2 | `day-02-go-v1` | 2.00 µs | 1.02× | 1.96 µs | 2.05 µs ± 248 ns | 2.79 µs | 99900 | 928 KiB | 1.96 ms ± 89.0 µs |
| 3 | `day-02-fsharp-v1` | 7.12 µs | 3.64× | 6.71 µs | 7.31 µs ± 1.23 µs | 9.88 µs | 99900 | 8.70 MiB | 3.18 ms ± 272 µs |

## Day 03, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-03-rust-v2` | 6.75 µs | 1.00× | 6.54 µs | 6.86 µs ± 385 ns | 8.58 µs | 99900 | 96.0 KiB | 1.53 ms ± 74.6 µs |
| 2 | `day-03-rust-v3` | 17.3 µs | 2.57× | 17.1 µs | 17.8 µs ± 1.60 µs | 25.3 µs | 55851 | 272 KiB | 1.56 ms ± 64.9 µs |
| 3 | `day-03-rust-v1` | 50.4 µs | 7.46× | 49.0 µs | 50.9 µs ± 3.19 µs | 66.8 µs | 19502 | 224 KiB | 1.62 ms ± 80.0 µs |
| 4 | `day-03-fsharp-v1` | 12.0 ms | 1772× | 9.61 ms | 11.7 ms ± 769 µs | 12.9 ms | 77 | 8.83 MiB | 15.1 ms ± 377 µs |

## Day 03, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-03-rust-v2` | 117 µs | 1.00× | 108 µs | 118 µs ± 5.02 µs | 138 µs | 8355 | 96.0 KiB | 1.64 ms ± 58.4 µs |
| 2 | `day-03-rust-v3` | 1.10 ms | 9.36× | 1.05 ms | 1.11 ms ± 54.7 µs | 1.29 ms | 814 | 224 KiB | 3.02 ms ± 104 µs |
| 3 | `day-03-rust-v1` | 4.22 ms | 36.1× | 4.19 ms | 4.24 ms ± 75.2 µs | 4.62 ms | 212 | 144 KiB | 5.99 ms ± 180 µs |
| 4 | `day-03-fsharp-v1` | 82.4 ms | 704× | 79.0 ms | 81.7 ms ± 2.12 ms | 84.1 ms | 12 | 9.05 MiB | 86.1 ms ± 2.51 ms |

## Day 04, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-04-rust-v1` | 96.0 µs | 1.00× | 92.5 µs | 99.0 µs ± 6.51 µs | 125 µs | 9936 | 32.0 KiB | 1.74 ms ± 73.4 µs |

## Day 04, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-04-rust-v1` | 1.61 ms | 1.00× | 1.59 ms | 1.63 ms ± 62.2 µs | 1.87 ms | 554 | 272 KiB | 3.31 ms ± 982 µs |

## Day 05, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-05-rust-v1` | 5.46 µs | 1.00× | 4.83 µs | 5.59 µs ± 729 ns | 8.83 µs | 99900 | 496 KiB | 1.55 ms ± 103 µs |

## Day 05, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-05-rust-v1` | 1.50 ms | 1.00× | 1.40 ms | 1.49 ms ± 39.9 µs | 1.59 ms | 603 | 944 KiB | 3.57 ms ± 233 µs |

## Day 06, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-06-rust-v2` | 65.4 µs | 1.00× | 65.0 µs | 66.7 µs ± 4.07 µs | 89.0 µs | 14807 | 336 KiB | 1.64 ms ± 82.2 µs |
| 2 | `day-06-rust-v1` | 1.89 ms | 28.9× | 1.86 ms | 1.91 ms ± 44.8 µs | 2.09 ms | 468 | 896 KiB | 3.67 ms ± 146 µs |

## Day 06, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-06-rust-v2` | 81.6 µs | 1.00× | 75.6 µs | 81.7 µs ± 3.30 µs | 90.9 µs | 12134 | 432 KiB | 1.66 ms ± 66.6 µs |
| 2 | `day-06-rust-v1` | 1.99 ms | 24.3× | 1.93 ms | 1.99 ms ± 38.3 µs | 2.10 ms | 453 | 912 KiB | 3.71 ms ± 160 µs |

## Day 07, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-07-rust-v1` | 143 µs | 1.00× | 139 µs | 145 µs ± 5.14 µs | 164 µs | 6777 | 288 KiB | 1.74 ms ± 82.1 µs |

## Day 07, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-07-rust-v1` | 2.48 ms | 1.00× | 2.28 ms | 2.50 ms ± 116 µs | 2.92 ms | 363 | 6.81 MiB | 4.34 ms ± 239 µs |

## Day 08, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-08-go-v1` | 292 ns | 1.00× | 208 ns | 315 ns ± 362 ns | 416 ns | 99900 | 4.27 MiB | 1.95 ms ± 99.4 µs |

## Day 08, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-08-go-v1` | 542 ns | 1.00× | 459 ns | 562 ns ± 432 ns | 750 ns | 99900 | 4.34 MiB | 2.00 ms ± 807 µs |

## Day 09, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-09-rust-v1` | 1.23 ms | 1.00× | 1.17 ms | 1.23 ms ± 36.5 µs | 1.36 ms | 725 | 192 KiB | 3.08 ms ± 239 µs |

## Day 09, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-09-rust-v1` | 4.55 ms | 1.00× | 4.48 ms | 4.62 ms ± 137 µs | 5.05 ms | 195 | 224 KiB | 6.54 ms ± 365 µs |

## Day 10, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-10-rust-v1` | 33.0 µs | 1.00× | 30.6 µs | 32.8 µs ± 2.92 µs | 45.1 µs | 30275 | 800 KiB | 1.54 ms ± 60.5 µs |
| 2 | `day-10-rust-v2` | 33.0 µs | 1.00× | 30.7 µs | 32.6 µs ± 2.09 µs | 42.5 µs | 30440 | 704 KiB | 1.56 ms ± 86.5 µs |

## Day 10, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-10-rust-v2` | 79.2 ms | 1.00× | 77.3 ms | 79.1 ms ± 1.41 ms | 81.2 ms | 12 | 21.8 MiB | 82.1 ms ± 1.68 ms |
| 2 | `day-10-rust-v1` | 102 ms | 1.29× | 100 ms | 103 ms ± 2.71 ms | 108 ms | 9 | 31.0 MiB | 107 ms ± 2.07 ms |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-01-rust-v2`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-02-fsharp-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-02-fsharp-v2`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-02-go-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-03-fsharp-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-03-rust-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-03-rust-v2`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-03-rust-v3`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-04-rust-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-05-rust-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-06-rust-v1`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-06-rust-v2`: benchmarked 2026-12-07 on Apple M3 Pro, macOS 27.2 (arm64), commit 73bf482
- `day-07-rust-v1`: benchmarked 2026-12-08 on Apple M3 Pro, macOS 27.2 (arm64), commit f302a40 (dirty)
- `day-08-go-v1`: benchmarked 2026-12-08 on Apple M3 Pro, macOS 27.2 (arm64), commit 4a2c91c (dirty)
- `day-09-rust-v1`: benchmarked 2026-12-09 on Apple M3 Pro, macOS 27.2 (arm64), commit 1f93cb2 (dirty)
- `day-10-rust-v1`: benchmarked 2026-12-14 on Apple M3 Pro, macOS 27.2 (arm64), commit 3f09118 (dirty)
- `day-10-rust-v2`: benchmarked 2026-12-14 on Apple M3 Pro, macOS 27.2 (arm64), commit 0631dca (dirty)
