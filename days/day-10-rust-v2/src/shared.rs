use std::collections::VecDeque;

pub const ROBOT: u8 = b'@';
pub const WALL: u8 = b'#';
pub const SHELTER: u8 = b'S';

pub struct Region {
    pub grid: Vec<u8>,
    pub width: usize,
}

pub fn parse(input: &str) -> Vec<Region> {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            let width = region.lines().next().map_or(0, str::len);
            let grid: Vec<u8> = region.lines().flat_map(str::bytes).collect();

            debug_assert_eq!(grid.len() % width, 0);

            Region { grid, width }
        })
        .collect()
}

pub fn robots(region: &Region) -> Vec<usize> {
    region
        .grid
        .iter()
        .enumerate()
        .filter(|&(_, &tile)| tile == ROBOT)
        .map(|(i, _)| i)
        .collect()
}

/// Compute an vector that holds each positions distance from a shelter
pub fn shelter_distances(region: &Region) -> Vec<u32> {
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut dist: Vec<u32> = vec![u32::MAX; region.grid.len()];

    for (i, &tile) in region.grid.iter().enumerate() {
        if tile == SHELTER {
            dist[i] = 0;
            queue.push_back(i);
        }
    }

    while let Some(index) = queue.pop_front() {
        let w = region.width;
        for next in [index - w, index + w, index - 1, index + 1] {
            if region.grid[next] == WALL || dist[next] != u32::MAX {
                continue;
            }
            dist[next] = dist[index] + 1;
            queue.push_back(next);
        }
    }
    dist
}
