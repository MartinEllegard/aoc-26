const TREE: u8 = b'#';

pub fn process(input: &str) -> String {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    grid.iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == TREE)
                .map(move |(col, _)| (row, col))
        })
        .map(|(row, col)| count_squares_from(&grid, row, col))
        .sum::<usize>()
        .to_string()
}

fn count_squares_from(grid: &[&[u8]], row: usize, col: usize) -> usize {
    let height = grid.len();
    let width = grid[row].len();

    (1..width - col)
        .flat_map(|right| (0..=col).map(move |down| (right, down)))
        .filter(|&(right, down)| row + right + down < height)
        .filter(|&(right, down)| {
            grid[row + down][col + right] == TREE
                && grid[row + right][col - down] == TREE
                && grid[row + right + down][col - down + right] == TREE
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "6");
    }
}
