# Day 2: Big O

- `n` = length of the program (1,072 symbols in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(n) | O(1) |
| Part 2 | O(n) | O(1) |

## Why

- **Part 1:** one pass over the program, with an O(1) `ClockwiseDistance` per symbol.
- **Part 2:** one pass to count symbols into a six-element array, then a loop over the six colours in `visitOrder`, which is constant work.

`strings.TrimSpace` returns a substring, so nothing n-sized is allocated.
