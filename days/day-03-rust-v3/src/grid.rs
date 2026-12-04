const TREE: u8 = b'#';

pub type Grid<'a> = Vec<&'a [u8]>;
pub type Tree = (usize, usize);

pub fn parse(input: &str) -> Grid<'_> {
    input.lines().map(str::as_bytes).collect()
}

pub fn is_tree(grid: &Grid, row: usize, col: usize) -> bool {
    grid.get(row).and_then(|line| line.get(col)) == Some(&TREE)
}

pub fn trees(grid: &Grid) -> Vec<Tree> {
    grid.iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == TREE)
                .map(move |(col, _)| (row, col))
        })
        .collect()
}
