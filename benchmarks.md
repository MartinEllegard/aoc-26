# Benchmarks

Generated from `benchmarks.json` by `just bench <day>` / `just bench-all` / `just benchmarks [mode]`. In-process columns time `process()` only; Wall is hyperfine's whole-process time when hyperfine was installed. Rank and ×fastest compare medians within one day and part. Numbers from different machines are not comparable; see Runs.

## Day 01, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.71 µs | 1.00× | 1.50 µs | 1.76 µs ± 265 ns | 2.29 µs | 99900 | 64.0 KiB | 1.56 ms ± 119 µs |
| 2 | `day-01-rust-v1` | 36.3 µs | 21.3× | 32.1 µs | 36.6 µs ± 2.60 µs | 46.1 µs | 27168 | 208 KiB | 1.62 ms ± 153 µs |

## Day 01, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-01-rust-v2` | 1.67 µs | 1.00× | 1.50 µs | 1.68 µs ± 144 ns | 2.12 µs | 99900 | 32.0 KiB | 1.52 ms ± 71.2 µs |
| 2 | `day-01-rust-v1` | 32.1 µs | 19.2× | 27.5 µs | 32.4 µs ± 2.44 µs | 41.2 µs | 30731 | 240 KiB | 1.62 ms ± 117 µs |

## Day 02, part 1

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 2.25 µs | 1.00× | 2.00 µs | 2.25 µs ± 222 ns | 2.79 µs | 99900 | 6.39 MiB | 3.12 ms ± 162 µs |
| 2 | `day-02-go-v1` | 2.33 µs | 1.04× | 2.12 µs | 2.39 µs ± 305 ns | 3.42 µs | 99900 | 688 KiB | 1.98 ms ± 198 µs |
| 3 | `day-02-fsharp-v1` | 6.83 µs | 3.04× | 6.04 µs | 7.07 µs ± 3.49 µs | 8.62 µs | 99900 | 8.72 MiB | 3.28 ms ± 478 µs |

## Day 02, part 2

| Rank | Solution | Median | ×fastest | Min | Mean ± σ | p99 | Iterations | Peak RSS Δ | Wall (hyperfine) |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | `day-02-fsharp-v2` | 2.00 µs | 1.00× | 1.88 µs | 2.03 µs ± 268 ns | 2.75 µs | 99900 | 8.47 MiB | 3.10 ms ± 160 µs |
| 2 | `day-02-go-v1` | 2.04 µs | 1.02× | 1.92 µs | 2.09 µs ± 236 ns | 2.75 µs | 99900 | 704 KiB | 2.01 ms ± 336 µs |
| 3 | `day-02-fsharp-v1` | 7.54 µs | 3.77× | 6.79 µs | 7.63 µs ± 1.14 µs | 9.50 µs | 99900 | 8.67 MiB | 3.12 ms ± 267 µs |

## Runs

- `day-01-rust-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit b8700c9 (dirty)
- `day-01-rust-v2`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit b8700c9 (dirty)
- `day-02-fsharp-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit b8700c9 (dirty)
- `day-02-fsharp-v2`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit b8700c9 (dirty)
- `day-02-go-v1`: benchmarked 2026-12-03 on Apple M3 Pro, macOS 27.2 (arm64), commit cdb1340
