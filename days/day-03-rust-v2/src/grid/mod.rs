mod all_squares;
mod axis_aligned;
mod bitsets;
mod parse;
mod square;

use bitsets::{positions_of_set_bits, BitSets, WORD_BITS};
use square::{CornerWindows, Tree};

// Trees as three bitset families, so a whole run of candidate squares is
// checked with one AND and one popcount:
//   rows:  set = row,                     bit = column
//   cols:  set = column,                  bit = row
//   diags: set = column - row (+ offset), bit = row
pub struct Grid {
    height: usize,
    width: usize,
    rows: BitSets,
    cols: BitSets,
    diags: BitSets,
}

impl Grid {
    fn from_rows(rows: BitSets, width: usize, height: usize) -> Self {
        let longest_side = width.max(height);
        let mut cols = BitSets::new(width, longest_side);
        let mut diags = BitSets::new(height + width - 1, longest_side);
        for row in 0..height {
            for col in columns_of_trees(&rows, width, row) {
                let diagonal = Tree { row, col }
                    .corner_windows(0, height)
                    .far_corner_diagonal;
                cols.insert(col, row);
                diags.insert(diagonal, row);
            }
        }
        Grid {
            height,
            width,
            rows,
            cols,
            diags,
        }
    }

    fn longest_side(&self) -> usize {
        self.width.max(self.height)
    }

    fn columns_of_trees(&self, row: usize) -> impl Iterator<Item = usize> + '_ {
        columns_of_trees(&self.rows, self.width, row)
    }

    // Number of `side` values for which the three corners of this square are
    // trees, over 64 consecutive sides starting `side_offset` past side 1.
    #[inline(always)]
    fn corner_hits(&self, corners: &CornerWindows, side_offset: usize) -> usize {
        let first = self.rows.window(
            corners.first_corner_row,
            corners.first_corner_start + side_offset,
        );
        let second = self.cols.window(
            corners.second_corner_col,
            corners.second_corner_start + side_offset,
        );
        let far = self.diags.window(
            corners.far_corner_diagonal,
            corners.far_corner_start + side_offset,
        );
        (first & second & far).count_ones() as usize
    }

    fn max_side(&self, tree: Tree, drop: usize) -> usize {
        (self.width - 1 - tree.col).min(self.height - 1 - tree.row - drop)
    }
}

fn columns_of_trees(rows: &BitSets, width: usize, row: usize) -> impl Iterator<Item = usize> + '_ {
    let words_with_cells = width.div_ceil(WORD_BITS);
    positions_of_set_bits(&rows.set_words(row)[..words_with_cells])
}
