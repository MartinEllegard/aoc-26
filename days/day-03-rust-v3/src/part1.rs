use crate::grid::{is_tree, parse, trees, Grid, Tree};

pub fn process(input: &str) -> String {
    let grid = parse(input);
    let trees = trees(&grid);

    trees
        .iter()
        .enumerate()
        .flat_map(|(index, &left)| {
            trees[index + 1..]
                .iter()
                .take_while(move |&&(row, _)| row == left.0)
                .map(move |&right| (left, right))
        })
        .filter(|&(left, right)| other_corners_are_trees(&grid, left, right))
        .count()
        .to_string()
}

fn other_corners_are_trees(grid: &Grid, (row, left): Tree, (_, right): Tree) -> bool {
    let size = right - left;
    is_tree(grid, row + size, left) && is_tree(grid, row + size, right)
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
