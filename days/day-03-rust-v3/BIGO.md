# Day 3: Big O

- `H`, `W` = grid height and width (141 × 141 in the puzzle input)
- `C` = number of grid cells (H · W)
- `T` = number of trees (1,508 in the puzzle input)
- `tᵣ` = number of trees in row r

| | Time | Space |
|---|---|---|
| Part 1 | O(C + Σ tᵣ²), at most O(C + T · W) | O(T + H) |
| Part 2 | O(C + T²) | O(T + H) |

## Why

- **Finding trees:** `trees` (`src/grid.rs`) scans every cell once, which is O(C), and collects the tree positions in row order.
- **Part 1:** each tree is paired only with the later trees in the same row (`take_while` stops at the end of the row). That is tᵣ² / 2 pairs per row, and a row holds at most W trees.
- **Part 2:** each tree is paired with every later tree, which is T² / 2 pairs. Each pair costs two bounds-checked cell reads.
- **Space:** the list of trees plus the vector of row slices.
