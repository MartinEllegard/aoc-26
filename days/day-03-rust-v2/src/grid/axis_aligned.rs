use super::bitsets::{two_windows, BitPos, FIXED_WINDOW_WORDS, WORD_BITS};
use super::square::Tree;
use super::Grid;

impl Grid {
    pub fn count_axis_aligned(&self) -> usize {
        let mut total = 0;
        for row in 0..self.height {
            for col in self.columns_of_trees(row) {
                total += self.axis_aligned_hits(Tree { row, col });
            }
        }
        total
    }

    fn axis_aligned_hits(&self, tree: Tree) -> usize {
        let mut hits = self.fixed_words_hits(tree);
        if self.max_side(tree, 0) > FIXED_WINDOW_WORDS * WORD_BITS {
            hits += self.remaining_words_hits(tree);
        }
        hits
    }

    // With no drop, the second and far corners both count bits from `row + 1`,
    // so their bitsets are ANDed word by word and shifted only once.
    #[inline(always)]
    fn fixed_words_hits(&self, tree: Tree) -> usize {
        let corners = tree.corner_windows(0, self.height);
        let along_row = BitPos::of(corners.first_corner_start);
        let along_col = BitPos::of(corners.second_corner_start);
        let first = self
            .rows
            .three_words(corners.first_corner_row, along_row.word);
        let second = self
            .cols
            .three_words(corners.second_corner_col, along_col.word);
        let far = self
            .diags
            .three_words(corners.far_corner_diagonal, along_col.word);
        let second_and_far = [0, 1, 2].map(|i| second[i] & far[i]);

        let first_windows = two_windows(first, along_row.shift);
        let col_windows = two_windows(second_and_far, along_col.shift);
        let hits = [0, 1].map(|i| (first_windows[i] & col_windows[i]).count_ones());
        (hits[0] + hits[1]) as usize
    }

    fn remaining_words_hits(&self, tree: Tree) -> usize {
        let corners = tree.corner_windows(0, self.height);
        (FIXED_WINDOW_WORDS..self.longest_side().div_ceil(WORD_BITS))
            .map(|word| self.corner_hits(&corners, word * WORD_BITS))
            .sum()
    }
}
