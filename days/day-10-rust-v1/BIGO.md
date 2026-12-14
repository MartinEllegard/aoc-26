# Day 10: Big O

- `C` = total number of grid cells over all regions (6,763 in the puzzle input: 297 + 511 + 369 + 833 + 4,753)
- `R` = number of robots in a region (2 to 12 in the puzzle input)
- `P` = number of open tiles in one robot's pocket (17 to 1,151 in the puzzle input)
- `V` = number of joint robot states the A* search reaches in a region

|        | Time                                 | Space    |
| ------ | ------------------------------------ | -------- |
| Part 1 | O(C)                                 | O(C)     |
| Part 2 | O(V · R · log V), worst case V = Pᴿ | O(V · R) |

## Part 1

`region_cost` (`src/part1.rs`) builds one distance map per region with `shelter_distances` (`src/shared.rs`) and reads the distance of each robot.

- **Distance map:** `shelter_distances` is one multi-source BFS seeded with every shelter. Each open tile is enqueued at most once and each dequeued tile checks its four neighbours, so the BFS is O(C).
- **Robot scan:** `robots` reads every cell once, O(C). Each robot's distance lookup is O(1).
- **Parsing:** `parse` copies every byte once, O(C).
- **Space:** the grid bytes, one `u32` distance per cell, and a list of R robot positions. That is O(C).

## Part 2

`region_cost` (`src/part2.rs`) runs A* over joint states. A state is a `Vec<usize>` holding each robot's flat grid index. An instruction is one of four offsets, and `step` moves every robot one tile in that direction unless the target is a wall, in which case it stays.

- **Heuristic:** `heuristic` is the largest `dist[pos]` over the robots. One instruction moves each robot at most one tile, so each robot needs at least its own distance in instructions, and the maximum is a lower bound. One move changes each robot's distance by at most 1, so the maximum also changes by at most 1, which makes the heuristic consistent. The first goal popped (every robot on a shelter, heuristic 0) therefore has the optimal cost.
- **Bookkeeping:** `best` (`HashMap<Vec<usize>, u32>`) keeps the cheapest known cost per state. `heap` (`BinaryHeap<Reverse<(f, g, state)>>`) pops the lowest f first. Stale heap entries are skipped when `g > best[state]`.
- **Per reached state:** four successors. Each is built by `step` in O(R), hashed and compared in the map in O(R), and pushed onto the heap. A heap operation makes O(log V) comparisons, and a comparison that ties on f and g compares the vectors, which is O(R). Together this gives O(V · R · log V).
- **Worst case:** each robot stays in its own pocket, so V is at most the product of the pocket sizes, which is Pᴿ when every pocket has P tiles.
- **Setup:** `shelter_distances` and `robots` add O(C). For the puzzle input the search term dominates this.
- **Why A* and not BFS:** the joint state space is the product of the pocket sizes, e.g. 17¹² ≈ 5.8 × 10¹⁴ for the 12-robot region, far too many to enumerate. The heuristic keeps the search to tens of thousands of states.
- **In practice:** states reached per region, in input order (states are the entries in `best` when the goal is popped):

| Robots | P     | States  |
| -----: | ----: | ------: |
|      4 |    31 |  19,046 |
|     12 |    17 |  79,285 |
|      5 |    31 |  70,169 |
|      3 |   127 |  73,898 |
|      2 | 1,151 | 103,355 |

Total: 345,753 states across the five regions.

## Notes

- **Grid layout:** each region is a flat `Vec<u8>` with a width. Neighbours are at `index ± 1` and `index ± width`, so no two-dimensional indexing is needed.
- **Isolated pockets:** every robot is walled into its own pocket with exactly one shelter. This makes Part 1 a plain sum of distances. It also means robots never share a tile in Part 2, so `step` does not check for collisions.
- **Memory:** in the benchmark, peak RSS grew by about 800 KiB for part 1 and about 31 MiB for part 2. This is consistent with O(C) against O(V · R).
