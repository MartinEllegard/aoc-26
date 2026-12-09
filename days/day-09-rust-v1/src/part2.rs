use crate::shared::{opposite, parse, print_time, repair, Grid, Tile, DIRECTIONS};

/// Get every tile on the path, starting from the end at (row, col).
fn walk(grid: &Grid, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    std::iter::successors(Some((row, col, 0u8)), move |&(row, col, came_from)| {
        // The one "yes" direction we did not arrive by; 0 at the far end.
        let out = grid[row][col]?.yes & !came_from;
        let &(_, d_row, d_col) = DIRECTIONS
            .iter()
            .find(|&&(direction, _, _)| direction == out)?;
        Some((
            row.checked_add_signed(d_row)?,
            col.checked_add_signed(d_col)?,
            opposite(out),
        ))
    })
    .map(|(row, col, _)| (row, col))
}

/// The direction bit that leads from `from` to `to`,
/// or `None` if the tiles are not direct neighbours.
fn direction_to(from: (usize, usize), to: (usize, usize)) -> Option<u8> {
    DIRECTIONS
        .iter()
        .find(|&&(_, d_row, d_col)| {
            from.0.checked_add_signed(d_row) == Some(to.0)
                && from.1.checked_add_signed(d_col) == Some(to.1)
        })
        .map(|&(direction, _, _)| direction)
}

/// One ban pass: wherever the two ends of a path are neighbours,
/// ban connections that would close the path into a loop too early.
/// Returns grid and if something was banned.
fn ban_early_loops(mut grid: Grid) -> (Grid, bool) {
    let total_traces = grid.iter().flatten().flatten().count();
    let mut changed = false;
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let Some(tile) = grid[row][col] else { continue }; // skip '#'
            if tile.yes.count_ones() != 1 {
                continue; // not the end of a path
            }
            let (steps, other_end) = walk(&grid, row, col).enumerate().last().unwrap();
            if steps + 1 == total_traces {
                continue; // closing this path completes the single big loop
            }
            let Some(direction) = direction_to((row, col), other_end) else {
                continue; // the ends are not neighbours
            };
            if (tile.yes | tile.no) & direction != 0 {
                continue; // already decided
            }
            grid[row][col] = Some(Tile {
                no: tile.no | direction,
                ..tile
            });
            changed = true;
        }
    }
    (grid, changed)
}

/// Alternate between repair and the ban pass until the ban does not return a change.
fn connect_traces(mut grid: Grid) -> Grid {
    loop {
        let (banned, changed) = ban_early_loops(repair(grid));
        if !changed {
            return banned;
        }
        grid = banned;
    }
}

pub fn process(input: &str) -> String {
    print_time(&connect_traces(parse(input))).to_string()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_example_repairs_to_662985() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "662985");
    }

    #[test]
    fn large_example_repairs_to_2663193() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "2663193");
    }
}
