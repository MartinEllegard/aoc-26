# Day 9: Big O

- `C` = number of cells in the grid (140 × 140 = 19,600 in the puzzle input)
- `S` = number of sweeps over the grid until nothing changes (19 in part 1, 56 in part 2)
- `B` = number of ban rounds in part 2 (6 in the puzzle input)

|        | Time                       | Space |
| ------ | -------------------------- | ----- |
| Part 1 | O(C · S), worst case O(C²) | O(C)  |
| Part 2 | O(C · S), worst case O(C²) | O(C)  |

## Part 1

`repair` (`src/shared.rs`) sweeps the whole grid, applying the two deduction rules, until a sweep changes nothing.

- **Per sweep:** every tile reads its four neighbours (`absorb_neighbours`) and applies `deduce`, both constant work, so a sweep is O(C).
- **Number of sweeps:** a deduction travels any distance down or to the right within one sweep, because the grid is updated in place in row order. Going up or to the left it moves one tile per sweep, so S is set by the longest chain of deductions running against the scan order.
- **Worst case:** each tile holds 8 bits (4 "yes", 4 "no") that are only ever set, never cleared. Every sweep except the last sets at least one, so S ≤ 8C + 1, giving O(C²).

## Part 2

`connect_traces` (`src/part2.rs`) alternates `repair` with `ban_early_loops` until a ban pass finds nothing.

- **Per ban pass:** `walk` follows a path from each of its two ends, so every path is walked twice. Paths do not share tiles, so all walks together visit at most 2C tiles and the pass is O(C).
- **Rounds:** B ban passes cost O(C · B). Every round includes at least one sweep, so B ≤ S and the sweeps dominate: O(C · S) in total.
- **Worst case:** the 8-bits-per-tile argument still holds across rounds, since a ban also only sets a bit. Each round but the last sets at least one, so both S and B are O(C), giving O(C²).
- **In practice:** the ban passes found 656, 170, 52, 16, 8 and 0 connections to forbid, and the six `repair` calls took 19, 13, 13, 5, 3 and 3 sweeps.

## Notes

Parsing and `print_time` are linear in the input size for both parts. The grid is a `Vec<Vec<Option<Tile>>>` with two mask bytes per tile, which is the O(C) space; no search or backtracking is needed, so nothing else is allocated.
