// Origin of a square: `drop` cells down and `side` cells right gives the first
// corner; the second and far corners follow from rotating that step.
#[derive(Clone, Copy)]
pub struct Tree {
    pub row: usize,
    pub col: usize,
}

// For each corner: the bitset it lives in, and the bit where side = 1.
pub struct CornerWindows {
    pub first_corner_row: usize,
    pub first_corner_start: usize,
    pub second_corner_col: usize,
    pub second_corner_start: usize,
    pub far_corner_diagonal: usize,
    pub far_corner_start: usize,
}

impl Tree {
    pub fn corner_windows(self, drop: usize, grid_height: usize) -> CornerWindows {
        let Tree { row, col } = self;
        CornerWindows {
            first_corner_row: row + drop,
            first_corner_start: col + 1,
            second_corner_col: col - drop,
            second_corner_start: row + 1,
            // Diagonals are numbered by (col - row), shifted to stay non-negative.
            far_corner_diagonal: col + grid_height - 1 - row - 2 * drop,
            far_corner_start: row + drop + 1,
        }
    }
}
