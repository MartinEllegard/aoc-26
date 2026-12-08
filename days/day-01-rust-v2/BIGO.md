# Day 1: Big O

- `n` = number of input lines (1,995 in the puzzle input)
- `M` = size of the ID range (`MAX_ID`, fixed at 1,000)

| | Time | Space |
|---|---|---|
| Part 1 | O(n + M), which is O(n) since M is fixed | O(M), which is O(1) |
| Part 2 | O(n + M), which is O(n) since M is fixed | O(M), which is O(1) |

## Why

- **Counting:** `histogram` (`src/shared.rs`) counts into a fixed array indexed by ID. The fast path reads 4-byte `ddd\n` records and the fallback reads byte by byte; both are linear in the input size.
- **Ranking:** `top3_product` and `bottom3_product` make one pass over the M counts, keeping the best three, so there is no sort.

Compared with v1 this removes the hash map and the O(u log u) sort.
