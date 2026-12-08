# Day 6: Big O

- `V` = number of lights (1,681 = 41 × 41 in the puzzle input)
- `M` = size of the ID range (largest ID + 1, so 2,027 in the puzzle input)

Each light has at most four neighbours, so the number of edges is O(V). The graph is stored in arrays indexed by ID, which is where M comes from.

| | Time | Space |
|---|---|---|
| Part 1 | O(V + M) | O(M) |
| Part 2 | O(V + M) | O(M) |

## Why

- **Building the graph:** `parse` (`src/shared.rs`) writes each edge into fixed four-slot neighbour arrays, which is linear in the input size.
- **Part 1:** `innermost_layer` (`src/part1.rs`) starts from the whole outer ring and expands inward one layer at a time with a `seen` array. Every light is visited once.
- **Part 2:** `distances` (`src/part2.rs`) is a queue-based breadth-first search that visits every light once. It runs twice, and the rest (coordinates, trying eight orientations) is O(V + M).

Compared with v1 this drops the √V factor: nothing is rebuilt per layer, and array indexing replaces hashing.
