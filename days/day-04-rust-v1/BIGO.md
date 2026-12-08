# Day 4: Big O

- `L` = number of barcodes (4,000 in the puzzle input)
- `m` = length of one barcode (at most 8 in the puzzle input)
- `M` = total number of colours across all barcodes (20,000 in the puzzle input)
- `p` = the answer for a barcode (its minimum number of instructions)

| | Time | Space |
|---|---|---|
| Part 1 | O(Σ mᵢ · pᵢ), worst case O(L · m²) | O(m) |
| Part 2 | O(M · p), worst case O(M²) | O(M) |

## Why

`find_minimum_instructions` (`src/shared.rs`) tries each candidate length from 1 up to the answer p.

- **Per candidate:** `fits` resets the candidate's slots, which is O(candidate length), then scans the barcode, which is O(m) at most. It stops at the first conflict, so failing candidates are often cheaper than a full scan.
- **Per barcode:** p candidates at up to O(m) each gives O(m · p), and p can be as large as m.
- **Part 1:** every barcode is solved on its own. Since m is at most 8 here, this is effectively linear in the input size.
- **Part 2:** the lines are merged into one barcode of length M, so the same search runs once with m = M. The merged copy and the slot buffer are both M-sized.
