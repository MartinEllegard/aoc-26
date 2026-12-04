use crate::grid::{is_tree, parse, trees, Grid, Tree};

pub fn process(input: &str) -> String {
    let grid = parse(input);
    let trees = trees(&grid);

    trees
        .iter()
        .enumerate()
        .flat_map(|(index, &first)| {
            trees[index + 1..]
                .iter()
                .map(move |&second| (first, second))
        })
        .filter(|&((_, col), (_, second_col))| second_col > col)
        .filter(|&(first, second)| other_corners_are_trees(&grid, first, second))
        .count()
        .to_string()
}

fn other_corners_are_trees(grid: &Grid, (row, col): Tree, (second_row, second_col): Tree) -> bool {
    let down = second_row - row;
    let right = second_col - col;
    let Some(left_col) = col.checked_sub(down) else {
        return false;
    };
    is_tree(grid, row + right, left_col) && is_tree(grid, row + right + down, left_col + right)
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
