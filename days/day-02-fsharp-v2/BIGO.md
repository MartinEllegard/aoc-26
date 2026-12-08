# Day 2: Big O

- `n` = length of the program (1,072 symbols in the puzzle input)

| | Time | Space |
|---|---|---|
| Part 1 | O(n) | O(1) |
| Part 2 | O(n) | O(1) |

## Why

- **Part 1:** one pass over a span of the input, with an O(1) distance calculation per symbol and two mutable counters.
- **Part 2:** one pass to count symbols into a six-element array, then a loop over the six colours, which is constant work.

Compared with v1 the time is the same, but reading the input as a span removes the n-sized intermediate arrays.
