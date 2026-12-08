# Day 2: Big O

- `n` = length of the program (1,072 symbols in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(n) | O(n) |
| Part 2 | O(n) | O(n) |

## Why

- **Part 1:** one pass over the symbols, with an O(1) distance calculation per step. The pipeline allocates several n-sized arrays (`ToCharArray`, `Array.map`, `Array.append`, `Array.pairwise`), which is where the O(n) space comes from.
- **Part 2:** `Array.countBy` counts the symbols in one pass. The rest loops over the six colours, which is constant work. The space is O(n) for the character array; the count map holds at most six entries.
