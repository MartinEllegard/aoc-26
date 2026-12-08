# Day 6: Big O

- `V` = number of lights (1,681 = 41 × 41 in the puzzle input)
- `s` = side of the grid (√V, so 41)

Each light has at most four neighbours, so the number of edges is O(V).

| | Time | Space |
|---|---|---|
| Part 1 | O(V · √V) | O(V) |
| Part 2 | O(V · √V) | O(V) |

## Why

- **Building the graph:** one hash-map insert per edge direction, which is O(V) expected.
- **Part 1:** `peel` (`src/part1.rs`) keeps only the lights with four neighbours and rebuilds the graph, which removes the outer ring. Each round costs the current size, and it takes about s / 2 rounds, so the total is s² + (s − 2)² + … ≈ s³ / 6.
- **Part 2:** `distances` (`src/part2.rs`) is a layered breadth-first search that rebuilds the whole `seen` set for every layer. That is O(V) per layer over up to 2s layers. It runs twice, and the rest (coordinates, trying eight orientations) is O(V).
