use super::bitsets::WORD_BITS;
use super::square::Tree;
use super::Grid;

impl Grid {
    pub fn count_all_squares(&self) -> usize {
        // For the trees of one row, the second corner's window always starts at
        // the same bit, so it is computed once per column per row.
        let mut second_corner_windows = vec![0u64; self.width];
        let mut total = 0;
        for row in 0..self.height.saturating_sub(1) {
            let mut cols_of_trees = self.columns_of_trees(row).peekable();
            if cols_of_trees.peek().is_none() {
                continue;
            }
            self.fill_second_corner_windows(row, &mut second_corner_windows);
            for col in cols_of_trees.filter(|&col| col + 1 < self.width) {
                total += self.count_squares_from(Tree { row, col }, &second_corner_windows);
            }
        }
        total
    }

    fn fill_second_corner_windows(&self, row: usize, windows: &mut [u64]) {
        for (col, window) in windows.iter_mut().enumerate() {
            *window = self.cols.window(col, row + 1);
        }
    }

    fn count_squares_from(&self, tree: Tree, second_corner_windows: &[u64]) -> usize {
        let max_drop = tree.col.min(self.height - 2 - tree.row);
        let first_single_word_drop = self.first_single_word_drop(tree).min(max_drop + 1);
        self.multi_word_hits(tree, first_single_word_drop)
            + self.single_word_hits(
                tree,
                first_single_word_drop..=max_drop,
                second_corner_windows,
            )
    }

    // The longest side only shrinks as the drop grows, so windows needing more
    // than one word come first and the rest start at this drop.
    fn first_single_word_drop(&self, tree: Tree) -> usize {
        if self.width - 1 - tree.col <= WORD_BITS {
            0
        } else {
            (self.height - 1 - tree.row).saturating_sub(WORD_BITS)
        }
    }

    fn multi_word_hits(&self, tree: Tree, drops_below: usize) -> usize {
        let mut hits = 0;
        for drop in 0..drops_below {
            let corners = tree.corner_windows(drop, self.height);
            for side_offset in (0..self.max_side(tree, drop)).step_by(WORD_BITS) {
                hits += self.corner_hits(&corners, side_offset);
            }
        }
        hits
    }

    fn single_word_hits(
        &self,
        tree: Tree,
        drops: std::ops::RangeInclusive<usize>,
        second_corner_windows: &[u64],
    ) -> usize {
        let hits_at = |drop: usize| {
            let corners = tree.corner_windows(drop, self.height);
            let first = self
                .rows
                .window(corners.first_corner_row, corners.first_corner_start);
            let far = self
                .diags
                .window(corners.far_corner_diagonal, corners.far_corner_start);
            (first & second_corner_windows[corners.second_corner_col] & far).count_ones() as usize
        };
        // Two independent sums let consecutive drops overlap in the pipeline.
        let (mut even, mut odd) = (0, 0);
        let mut drop = *drops.start();
        while drop < *drops.end() {
            even += hits_at(drop);
            odd += hits_at(drop + 1);
            drop += 2;
        }
        if drop == *drops.end() {
            even += hits_at(drop);
        }
        even + odd
    }
}
