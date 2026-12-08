# Day 1: Big O

- `n` = number of input lines (1,995 in the puzzle input)
- `u` = number of distinct IDs (500 in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(n + u log u) | O(u) |
| Part 2 | O(n + u log u) | O(u) |

## Why

- **Counting:** each line is parsed and counted in a `HashMap`, which is O(n) expected.
- **Ranking:** the distinct IDs are sorted by count, which is O(u log u). Only three entries are used, so the sort does more work than needed.
- **Parts:** part 1 and part 2 differ only in sort direction (most common versus least common), so they cost the same.
