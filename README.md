# [Advent of Code](https://adventofcode.com/) — 2026

Every solution lives in its
own directory under `days/`, named `day-NN-<lang>-vN` (`days/day-01-rust-v1`,
`days/day-01-rust-v2`, `days/day-01-zig-v1`, …), so a day can be solved more
than once, in the same language or another one. Every solution exposes the
same `just` recipes regardless of language. Benchmarking is in-process: a
shared driver (`aoc-toolkit bench`) asks the built
executable to time only its `process()` call per part, so runtime startup and
the task-runner wrapper never affect the numbers. When
[hyperfine](https://github.com/sharkdp/hyperfine) is installed it adds the
whole-process wall time as an extra column.

## Current progress on M3 Pro

| Day       | Fastest solution   |    Part 1 |     Part 2 |      Day total |
| --------- | ------------------ | --------: | ---------: | -------------: |
| 1         | `day-01-rust-v2`   |   1.67 µs |    1.58 µs |        3.25 µs |
| 2         | `day-02-fsharp-v2` |   2.08 µs |    1.96 µs |        4.04 µs |
| 3         | `day-03-rust-v2`   |   6.75 µs |  117.00 µs |      123.75 µs |
| 4         | `day-04-rust-v1`   |  96.00 µs |   1.609 ms |       1.705 ms |
| 5         | `day-05-rust-v1`   |   5.46 µs |   1.496 ms |       1.501 ms |
| 6         | `day-06-rust-v2`   |  65.42 µs |   81.62 µs |      147.04 µs |
| 7         | `day-07-rust-v1`   | 143.08 µs |   2.482 ms |       2.625 ms |
| 8         | `day-08-go-v1`     |   0.29 µs |    0.54 µs |        0.83 µs |
| 9         | `day-09-rust-v1`   |  1.226 ms |   4.553 ms |       5.779 ms |
| 10        | `day-10-rust-v1`   |  33.04 µs | 102.455 ms |     102.488 ms |
| **Total** |                    |           |            | **114.378 ms** |

## Complexity

Big O of every solution, with the in-process median times from
`benchmarks.json`. Each solution directory has a `BIGO.md` that explains its
row. Where Space shows two values, they are part 1 / part 2.

| Solution           | Part 1 time           | Part 2 time           | Space           | Part 1 median | Part 2 median |
| ------------------ | --------------------- | --------------------- | --------------- | ------------: | ------------: |
| `day-01-rust-v1`   | O(n + u log u)        | O(n + u log u)        | O(u)            |       34.5 µs |       30.8 µs |
| `day-01-rust-v2`   | O(n)                  | O(n)                  | O(1)            |       1.67 µs |       1.58 µs |
| `day-02-fsharp-v1` | O(n)                  | O(n)                  | O(n)            |       6.29 µs |       7.13 µs |
| `day-02-fsharp-v2` | O(n)                  | O(n)                  | O(1)            |       2.08 µs |       1.96 µs |
| `day-02-go-v1`     | O(n)                  | O(n)                  | O(1)            |       2.38 µs |       2.00 µs |
| `day-03-fsharp-v1` | O(C + T²)             | O(C + T²)             | O(T)            |       12.0 ms |       82.4 ms |
| `day-03-rust-v1`   | O(C + T · n)          | O(C + T · n²)         | O(H)            |       50.4 µs |       4.22 ms |
| `day-03-rust-v2`   | O(C + T · n / 64)     | O(C + T · n² / 64)    | O(C / 64) words |       6.75 µs |        117 µs |
| `day-03-rust-v3`   | O(C + Σ tᵣ²)          | O(C + T²)             | O(T + H)        |       17.3 µs |       1.10 ms |
| `day-04-rust-v1`   | O(Σ mᵢ · pᵢ)          | O(M · p), worst O(M²) | O(m) / O(M)     |       96.0 µs |       1.61 ms |
| `day-05-rust-v1`   | O(Bᵏ · d)             | O(V · B)              | O(Bᵏ) / O(V)    |       5.46 µs |       1.50 ms |
| `day-06-rust-v1`   | O(V · √V)             | O(V · √V)             | O(V)            |       1.89 ms |       1.99 ms |
| `day-06-rust-v2`   | O(V + M)              | O(V + M)              | O(M)            |       65.4 µs |       81.6 µs |
| `day-07-rust-v1`   | O(R · D), worst O(R²) | O(R · N²)             | O(R) / O(R · N) |        143 µs |       2.48 ms |
| `day-08-go-v1`     | O(K · log log P)      | O(K · log log P)      | O(K)            |        292 ns |        542 ns |
| `day-09-rust-v1`   | O(C · S), worst O(C²) | O(C · S), worst O(C²) | O(C)            |       1.23 ms |       4.55 ms |
| `day-10-rust-v1`   | O(C)                  | O(V · R · log V)      | O(C) / O(V · R) |       33.0 µs |        102 ms |

The symbols mean different things per day:

- **Day 1:** n is the line count and u the number of distinct IDs.
- **Day 2:** n is the program length.
- **Day 3:** C is the cell count, T the tree count, n the longer side, H the height, and tᵣ the trees in row r.
- **Day 4:** m is one barcode's length, M the total number of colours, and p the answer for a barcode.
- **Day 5:** B is the button count, k the press limit, V the number of displayable values, and d the digits in a value.
- **Day 6:** V is the light count and M the size of the ID range.
- **Day 7:** R is the rule count, N the number of distinct names, and D the depth of the longest dependency chain.
- **Day 8:** K is the password length and P the password's end position.
- **Day 9:** C is the cell count and S the number of sweeps over the grid until nothing changes.
- **Day 10:** C is the cell count, R the robots in a region, and V the number of joint robot states the search reaches.

## Getting started

Clone with `git clone --recurse-submodules <url>`, or run
`git submodule update --init` in an existing clone. `toolkit/` is the
[aoc-toolkit](https://github.com/cg-homelab/aoc-toolkit)
submodule: the language templates and the `aoc-toolkit` CLI.

## Requirements

- [just](https://github.com/casey/just) 1.17 or newer — task runner
- [uv](https://docs.astral.sh/uv/) — runs the `aoc-toolkit` CLI (scaffolding, benchmarking, aggregation); it installs Python 3.13 for the toolkit on first use. Needed for every language, not just python
- Optional: [hyperfine](https://github.com/sharkdp/hyperfine) — adds the whole-process Wall column to benchmarks
- Per language, only if you use it: `cargo` (rust), `go`, [`uv`](https://github.com/astral-sh/uv) (python, already required above), [`bun`](https://bun.sh) (ts), `php`, [.NET 10 SDK](https://dotnet.microsoft.com/download) (csharp, fsharp), [`zig`](https://ziglang.org/download/) 0.17+
- C#/F# `just build` and `just bench` publish a Native AOT binary, which needs a C toolchain (Xcode Command Line Tools on macOS, `clang` + `zlib1g-dev` on Linux, the Visual Studio C++ workload on Windows). The first publish downloads the ILCompiler packages. `just run` uses `dotnet run` (JIT) for fast iteration, while `just bench` times the AOT binary.
  If your `dotnet` comes from Homebrew (a non-portable build), the AOT link step may fail with `ld: library 'ssl' not found`; fix it with `export LIBRARY_PATH=/opt/homebrew/opt/openssl@3/lib:/opt/homebrew/opt/brotli/lib`.

On Windows, install [Git for Windows](https://gitforwindows.org/) and point
just at its shell by adding this to the root `justfile`:

```just
set windows-shell := ["sh", "-cu"]
```

Windows has no peak-RSS
support in the harnesses, so the Peak RSS Δ column shows `n/a` there.

## Workflow

```sh
just new-day 3 rust     # scaffold days/day-03-rust-v1/ from toolkit/templates/rust
# paste your puzzle input into days/day-03-rust-v1/input.txt
just run 3 1            # run part 1 (day 3 has one solution, so no question asked)
just test 3             # tests against example input
just bench 3            # in-process bench of both parts -> days/day-03-rust-v1/bench.json, then refresh benchmarks.json / benchmarks.md
just bench 3 --time 3 --no-hyperfine   # extra flags go straight to the bench driver

just new-day 3 rust     # second attempt: days/day-03-rust-v2/ (input.txt copied from v1)
just new-day 3 zig      # another language: days/day-03-zig-v1/
just new-day            # no arguments: prompts for the day and the language
just run 3 1            # day 3 now has three solutions: pick one from a numbered list
just run day-03-rust-v2 1   # or name the solution directory to skip the prompt

just bench-all          # bench every solution (flags pass through too), then refresh benchmarks.json / benchmarks.md
just benchmarks         # refresh benchmarks.json / benchmarks.md from existing bench.json files, no benchmarking
just benchmarks ranking # same, in the other table layout (see tablemode below)
just test-all           # run every solution's tests
just update-templates   # pull newer language templates, then commit the submodule pointer
```

`just new-day [day] [lang]` prompts for whatever you leave out. The new
directory's version is the highest existing version for that day and language
plus one (`-v1` when there is none); gaps left by deleted versions are never
reused, so deleting `-v2` of `-v1`…`-v3` still makes the next one `-v4`.

`just run`, `just test` and `just bench` take a target that is either a day
number or a solution directory name (`day-03-rust-v2`, `days/` prefix
optional). A day number with exactly one solution runs it directly. With
several, an interactive terminal shows a numbered list to choose from; without
a terminal (CI, pipes) the recipe fails and lists the candidates, so pass the
directory name there. The lookup is done by `aoc-toolkit resolve`.

Languages: `rust`, `go`, `python`, `ts`, `php`, `csharp`, `fsharp`, `zig` (see the [aoc-toolkit](https://github.com/cg-homelab/aoc-toolkit) repo).

## Per-solution contract

Each solution directory (`days/day-NN-<lang>-vN`: two-digit day, template
name, version starting at 1) has a `justfile` with the same recipes:

| Recipe               | Behavior                                                                                                            |
| -------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `just run <part>`    | Solve part 1 or 2 against `input.txt`, print the answer                                                             |
| `just test`          | Language-native tests against `example1.txt`/`example2.txt`                                                         |
| `just build`         | Produce an optimized artifact (no-op where not applicable)                                                          |
| `just bench [flags]` | Build, then time `process()` in-process for both parts (+ hyperfine wall time when installed), writing `bench.json` |

The solution executable takes the part number as its only argument
(`<cmd> 1` / `<cmd> 2`) and reads `input.txt` from the solution directory.
It also has a bench mode, `<cmd> bench <part> <input-path> <iterations>`,
which times `process()` that many times and prints one JSON line for the
driver; the protocol is described under
[Executable contract](https://github.com/cg-homelab/aoc-toolkit#executable-contract)
in the toolkit README.
Templates ship a working placeholder (part 1: line count, part 2: total
characters across lines) so everything passes right after scaffolding.

`input.txt` and `bench.json` are gitignored — AoC asks that puzzle inputs are
not republished. When you scaffold another solution for a day that already has
one, the scaffolder copies the day's latest non-empty `input.txt` from an
existing sibling solution into the new directory; it creates an empty
`input.txt` only when no sibling has one. The copies are independent
afterwards, so editing one solution's input does not change the others.
Both `just bench <target>` and `just bench-all` merge the per-solution
`bench.json` into `benchmarks.json`, the source of truth, and render
`benchmarks.md` from it. A solution's entry is replaced only when that
solution is benchmarked, and records the date, machine and commit it was
produced on. Both `benchmarks.json` and `benchmarks.md` are meant to be
committed. The layout of `benchmarks.md` is set by the `tablemode` variable at
the top of the `justfile`, either `single` (the default) or `ranking`; override
it per call with `just tablemode=ranking bench 3`. `just benchmarks [mode]`
runs the same merge without benchmarking: it picks up newer local
`bench.json` files, drops entries whose directory is gone, and rewrites both
files. `single` writes one table under
`## Results`, ordered by day, part and median, with Day, Part, Rank and
Solution columns. `ranking` writes one table per day and part
(`## Day 01, part 1`), fastest first. Rank and ×fastest compare the solutions
of the same day and part. Both layouts end with a `## Runs` list that has one
bullet per solution with the date, machine and commit it was benchmarked on.
Each row has Min, Median, Mean ± σ and p99 of the
in-process `process()` time, the number of measured Iterations, the Peak RSS Δ
(growth of the process's peak resident memory during the loop), and Wall, the
whole-process time measured by hyperfine (`n/a` when hyperfine is not
installed or `--no-hyperfine` was passed). Answers never appear in it.
Numbers under about 1 µs mostly measure clock overhead, and the RSS delta is
only indicative for garbage-collected runtimes. The driver runs each part for
about a second (at least 10 iterations, plus warmup); for a very slow part use
`just bench 3 --iterations 1 --warmup 0`.

## CI

`.github/workflows/ci.yml` runs on pushes, pull requests and a weekly schedule:

- `toolkit`: the unit tests of the `aoc-toolkit` CLI in the `toolkit`
  submodule (`uv run --directory toolkit --locked pytest -q`), at the pinned commit.
- `scaffold`: a smoke test that scaffolds `day-01-python-v1` from the pinned
  templates, then runs test, run and bench on it and checks the `bench.json`
  answers, `benchmarks.json` and the ranked row in `benchmarks.md`.
- `days`: `just test-all` over the committed solutions (skipped when there are none).

The committed solutions are not benchmarked in CI because puzzle inputs are
gitignored and runner timings are noisy (the `scaffold` job only checks that
the bench pipeline works on the placeholder); `benchmarks.md` is produced
locally and committed together with `benchmarks.json`.

## Updating templates

Run `just update-templates` to pull the latest language templates, then commit
the changed `toolkit` pointer. Dependabot also opens a PR when the
templates repo moves.

## Adding a language

See the README of the
[aoc-toolkit](https://github.com/cg-homelab/aoc-toolkit) repo.
