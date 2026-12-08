# Day 8: Big O

Both parts run the same code (`shared.GetPassword`), so they share one complexity.

- `K` = password length
- `P` = end position of the password (start + length)

| | Time | Space |
|---|---|---|
| Part 1 | O(K · log log P) | O(K) |
| Part 2 | O(K · log log P) | O(K) |

## Why

- **Per letter:** `LetterAt` (`shared/shared.go`) traces a position back to where it was copied from. A position `p` in step `n`'s block (`n ≈ √(2p)`) maps to a source in `[n, 2n−1]`, so each iteration shrinks `p` to at most about `√(8p)`. Repeated square-rooting reaches the seed in O(log log P) iterations.
- **Per iteration:** `StepsNeeded` is O(1): one `math.Sqrt` plus correction loops that run at most a step or two.
- **Per password:** `GetPassword` calls `LetterAt` K times and holds only the K-byte output buffer.

Part 2 adds 10^14 to the start, which barely changes the work because log log P grows so slowly (10^14 → ~2.8 × 10^7 → ~1.5 × 10^4 → ~350 → …). With K fixed at 16 it is effectively constant time.

Parsing is linear in the input size.

## Original part 1

The commented-out first solution in `part1/part1.go` builds the whole extended string: O(P) time and O(P) space. That is fine for P ≈ 1,700, but would need a ~100 TB buffer for part 2.
