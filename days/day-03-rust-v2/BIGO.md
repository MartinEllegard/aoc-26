# Day 3: Big O

- `H`, `W` = grid height and width (141 × 141 in the puzzle input)
- `n` = the longer side of the grid
- `C` = number of grid cells (H · W)
- `T` = number of trees (1,508 in the puzzle input)
- `w` = machine word size (64 bits)

| | Time | Space |
|---|---|---|
| Part 1 | O(C + T · n / w) | O(C / w) words |
| Part 2 | O(C + T · n² / w) | O(C / w) words |

## Why

Trees are stored as three families of bitsets (rows, columns, diagonals), so 64 candidate square sizes are checked with one AND and one popcount.

- **Parsing:** `Grid::parse` packs the cells into bits and builds the column and diagonal bitsets, which is O(C).
- **Part 1:** for each tree, all side lengths are covered by ⌈n / w⌉ words. That is at most three words per tree for this input.
- **Part 2:** for each tree, every drop is tried, which is up to n drops, and each drop covers its side lengths in ⌈n / w⌉ words. Filling the per-row second-corner windows adds O(W) per row, which is O(C) in total.
- **Space:** three bitset families of about n sets each, n bits per set.

The bound is the same shape as v1 divided by the word size: the bitsets do not change how the work grows, they do 64 checks per operation.
