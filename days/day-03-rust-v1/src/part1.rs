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
    let room_below = grid.len() - 1 - row;
    let room_right = grid[row].len() - 1 - col;
    let max_size = room_below.min(room_right);

    (1..=max_size)
        .filter(|&size| {
            grid[row][col + size] == TREE
                && grid[row + size][col] == TREE
                && grid[row + size][col + size] == TREE
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "1");
    }
}
