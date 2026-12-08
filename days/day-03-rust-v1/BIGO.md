# Day 3: Big O

- `H`, `W` = grid height and width (141 × 141 in the puzzle input)
- `n` = the longer side of the grid
- `C` = number of grid cells (H · W)
- `T` = number of trees (1,508 in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(C + T · n) | O(H) |
| Part 2 | O(C + T · n²) | O(H) |

## Why

- **Finding trees:** every cell is scanned once, which is O(C).
- **Part 1:** for each tree, `count_squares_from` tries every square size that fits below and to the right, which is at most n sizes with three cell reads each.
- **Part 2:** for each tree, it tries every (right, down) pair. That is (W − col − 1) · (col + 1) pairs, at most W²/4, so O(n²) per tree.
- **Space:** the grid is a vector of row slices into the input, so only H slice headers are allocated.
