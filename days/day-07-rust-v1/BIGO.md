# Day 7: Big O

- `R` = number of rules (801 in the puzzle input)
- `N` = number of distinct location names
- `D` = depth of the longest dependency chain

|        | Time                               | Space    |
| ------ | ---------------------------------- | -------- |
| Part 1 | O(R · D), worst case O(R²)         | O(R)     |
| Part 2 | O(R · N²), about O(N³) since R ≈ N | O(R · N) |

## Part 1

`resolve` (`src/part1.rs`) repeats passes over the pending rules until SHOVEL is known.

- **Per pass:** `retain` visits every pending rule once, with one or two hash lookups each, so a pass is O(R).
- **Number of passes:** at most D, because each pass resolves at least everything one level deeper. `known` is updated during the pass, so a favourably ordered input resolves several levels per pass.
- **Worst case:** a single long chain listed in reverse order resolves one rule per pass, giving O(R²).

## Part 2

`reduce` (`src/part2.rs`) runs Gauss-Jordan elimination on a dense R × (N+2) matrix.

- **Building the matrix:** O(R · N), which is also the memory cost.
- **Per pivot column:** the pivot search is O(R), and eliminating that column from every other row is O(R · N).
- **Total:** up to min(R, N) pivots, so O(R · N²).
- **In practice:** rows whose factor is below `EPSILON` are skipped, and each rule touches at most three names, so most rows are skipped early on. That lowers the constant, not the bound, since elimination fills the matrix in as it goes.

## Notes

Parsing is linear in the input size for both parts. Hash lookups are treated as O(1); strictly they cost the length of the name, which is at most a few characters.
