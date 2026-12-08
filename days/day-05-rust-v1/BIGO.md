# Day 5: Big O

- `B` = number of buttons (9 in the puzzle input)
- `k` = maximum number of presses (3 in part 1)
- `V` = number of values the display can show (10,000 in part 2: 0 to 9999)
- `d` = number of digits in a value

| | Time | Space |
|---|---|---|
| Part 1 | O(Bᵏ · d) | O(Bᵏ) |
| Part 2 | O(V · B) | O(V) |

## Why

`find_possible_number` (`src/shared.rs`) is a breadth-first search over display values, one layer per press, that never revisits a value.

- **Per button press:** `apply` is O(d). Arithmetic buttons are O(1), but replace and octal go through a string.
- **Part 1:** layer i holds at most Bⁱ new values, so the search applies at most B + B² + … + Bᵏ buttons. That is 819 for this input.
- **Part 2:** values above 9999 are discarded, so at most V values are ever seen. Each is expanded once with B buttons, and every value has at most four digits, so each press is O(1). The search ends when a layer finds nothing new.
