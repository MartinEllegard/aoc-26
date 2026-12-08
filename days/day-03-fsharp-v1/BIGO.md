# Day 3: Big O

- `C` = number of grid cells (141 × 141 = 19,881 in the puzzle input)
- `T` = number of trees (1,508 in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(C + T²) | O(T) |
| Part 2 | O(C + T²) | O(T) |

## Why

- **Parsing:** `parseTrees` (`src/Shared.fs`) scans every cell once, which is O(C), and keeps only the trees.
- **Counting:** `countSquares` pairs every tree with every other tree, which is T² pairs. Each pair costs a cheap predicate plus at most two hash-set lookups, which are O(1) expected.
- **Parts:** the two parts differ only in the predicate. Part 1 accepts only trees to the right in the same row, but it still scans all T trees to find them, so it is also O(T²).
