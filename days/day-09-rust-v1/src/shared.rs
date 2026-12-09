// One bit per direction.
const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;
const ALL: u8 = UP | DOWN | LEFT | RIGHT;

type Direction = (u8, isize, isize);
/// (direction bit, row step, column step)
pub(crate) const DIRECTIONS: [Direction; 4] =
    [(UP, -1, 0), (DOWN, 1, 0), (LEFT, 0, -1), (RIGHT, 0, 1)];

pub(crate) type Grid = Vec<Vec<Option<Tile>>>;

/// A symbol in the input parsed as tile
/// a bit set in neither mask = still unknown
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Tile {
    /// directions we know ARE connected
    pub(crate) yes: u8,

    /// directions we know are NOT connected
    pub(crate) no: u8,
}
impl Tile {
    /// `None` means obstruction: it is not a trace at all.
    fn from_symbol(symbol: u8) -> Option<Tile> {
        let yes = match symbol {
            b'#' => return None,
            b'.' => return Some(Tile { yes: 0, no: 0 }), // nothing known yet
            b'|' => UP | DOWN,
            b'-' => LEFT | RIGHT,
            b'F' => DOWN | RIGHT,
            b'7' => DOWN | LEFT,
            b'L' => UP | RIGHT,
            b'J' => UP | LEFT,
            _ => panic!("unexpected tile {:?}", symbol as char),
        };
        // A known shape: everything that is not "yes" is "no".
        Some(Tile {
            yes,
            no: ALL & !yes,
        })
    }

    /// Two deduction rules.
    /// If yes has two directions:
    /// Set no to all directions that is not yes
    /// If no has two directions:
    /// Set yes to all directions that is not no
    fn deduce(self) -> Tile {
        if self.yes.count_ones() == 2 {
            Tile {
                yes: self.yes,
                no: ALL & !self.yes,
            }
        } else if self.no.count_ones() == 2 {
            Tile {
                yes: ALL & !self.no,
                no: self.no,
            }
        } else {
            self
        }
    }

    /// `None` while the shape is still undetermined.
    /// Use bitmask to infer print time
    fn base_print_time(self) -> Option<u64> {
        match self.yes {
            y if y == UP | DOWN => Some(2),    // |
            y if y == LEFT | RIGHT => Some(3), // -
            y if y == DOWN | RIGHT => Some(5), // F
            y if y == DOWN | LEFT => Some(7),  // 7
            y if y == UP | RIGHT => Some(11),  // L
            y if y == UP | LEFT => Some(13),   // J
            _ => None,
        }
    }
}

pub(crate) fn opposite(direction: u8) -> u8 {
    match direction {
        UP => DOWN,
        DOWN => UP,
        LEFT => RIGHT,
        _ => LEFT,
    }
}

pub(crate) fn parse(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.bytes().map(Tile::from_symbol).collect())
        .collect()
}

/// `None` covers both "off the board" and "obstruction":
/// either way, nothing can connect there.
fn neighbour(grid: &Grid, row: usize, col: usize, d_row: isize, d_col: isize) -> Option<Tile> {
    let n_row = row.checked_add_signed(d_row)?;
    let n_col = col.checked_add_signed(d_col)?;
    *grid.get(n_row)?.get(n_col)?
}

/// The neighbour pass for one tile: pull in what the four sides already know.
fn absorb_neighbours(grid: &Grid, row: usize, col: usize, tile: Tile) -> Tile {
    DIRECTIONS
        .iter()
        .fold(tile, |tile, &(direction, d_row, d_col)| {
            match neighbour(grid, row, col, d_row, d_col) {
                // Edge or obstruction: definitely no connection this way.
                None => Tile {
                    no: tile.no | direction,
                    ..tile
                },
                // A trace: copy whatever it knows about the side facing us.
                Some(other) => {
                    let facing = opposite(direction);
                    Tile {
                        yes: if other.yes & facing != 0 {
                            tile.yes | direction
                        } else {
                            tile.yes
                        },
                        no: if other.no & facing != 0 {
                            tile.no | direction
                        } else {
                            tile.no
                        },
                    }
                }
            }
        })
}

/// The fixpoint loop: sweep until a full pass changes nothing.
pub(crate) fn repair(mut grid: Grid) -> Grid {
    loop {
        let mut changed = false;
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let Some(tile) = grid[row][col] else { continue }; // skip '#'
                let updated = absorb_neighbours(&grid, row, col, tile).deduce();
                if updated != tile {
                    grid[row][col] = Some(updated);
                    changed = true;
                }
            }
        }
        if !changed {
            return grid;
        }
    }
}

// pub(crate) fn connect_traces(mut grid: Grid) -> Grid {
//     loop {
//         let mut changed = false;
//
//         for row in 0..grid.len() {
//             for col in 0..grid[row].len() {
//                 let Some(tile) = grid[row][col] else { continue };
//             }
//         }
//
//         if !changed {
//             return grid;
//         }
//     }
// }

/// Extract the sum of print time by checking the bitmask of all the tiles in the grid
pub(crate) fn print_time(grid: &Grid) -> u64 {
    grid.iter()
        .enumerate()
        .flat_map(|(row, tiles)| {
            tiles.iter().enumerate().filter_map(move |(col, tile)| {
                let base = (*tile)?.base_print_time()?;
                Some(base * (1 + row as u64 + 1000 * col as u64))
            })
        })
        .sum()
}
