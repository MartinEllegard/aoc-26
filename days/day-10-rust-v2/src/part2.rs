use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use crate::shared::{parse, robots, shelter_distances, Region, WALL};

const NO_LOCAL: u16 = u16::MAX;

/// Create a pocket for each robot
struct Pocket {
    moves: Vec<[u16; 4]>, // moves[local][direction] = local index after that instruction
    dist: Vec<u32>,       // dist[local] = distance to the shelter
    shift: u32,
    mask: u64,
}

pub fn process(input: &str) -> String {
    parse(input)
        .iter()
        .map(|region| region_cost(region).expect("Unpathable"))
        .product::<u64>()
        .to_string()
}

fn region_cost(region: &Region) -> Option<u64> {
    let pockets = build_pockets(region);
    let start: u64 = 0; // every robot starts at local index 0
    let mut best: HashMap<u64, u32> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u32, Reverse<u32>, u64)>> = BinaryHeap::new();

    best.insert(start, 0);
    heap.push(Reverse((heuristic(&pockets, start), Reverse(0), start)));

    while let Some(Reverse((_, Reverse(g), state))) = heap.pop() {
        if heuristic(&pockets, state) == 0 {
            return Some(u64::from(g));
        }

        if g > best[&state] {
            continue;
        }

        for direction in 0..4 {
            let next = step(&pockets, state, direction);
            let g_next = g + 1;
            if best.get(&next).is_none_or(|&old| g_next < old) {
                best.insert(next, g_next);
                heap.push(Reverse((
                    g_next + heuristic(&pockets, next),
                    Reverse(g_next),
                    next,
                )));
            }
        }
    }
    None
}

/// One pocket per robot, each with its own slice of bits in the packed state.
fn build_pockets(region: &Region) -> Vec<Pocket> {
    let dist = shelter_distances(region);
    let mut shift = 0;
    let pockets: Vec<Pocket> = robots(region)
        .into_iter()
        .map(|start| {
            let pocket = build_pocket(region, &dist, start, shift);
            shift += pocket.mask.count_ones();
            pocket
        })
        .collect();
    assert!(
        shift <= u64::BITS,
        "state needs {shift} bits, more than a u64"
    );
    pockets
}

/// Number the tiles of the pocket around start also build its move table.
fn build_pocket(region: &Region, dist: &[u32], start: usize, shift: u32) -> Pocket {
    let w = region.width as isize;
    let mut cells: Vec<usize> = vec![start]; // local index -> grid index
    let mut local_of: Vec<u16> = vec![NO_LOCAL; region.grid.len()]; // grid index -> local index
    let mut queue: VecDeque<usize> = VecDeque::from([start]);
    local_of[start] = 0;

    while let Some(index) = queue.pop_front() {
        for offset in [-w, w, -1, 1] {
            let next = (index as isize + offset) as usize;
            if region.grid[next] == WALL || local_of[next] != NO_LOCAL {
                continue;
            }
            local_of[next] = cells.len() as u16;
            cells.push(next);
            queue.push_back(next);
        }
    }

    let moves = cells
        .iter()
        .map(|&index| {
            [-w, w, -1, 1].map(|offset| {
                let next = (index as isize + offset) as usize;
                if region.grid[next] == WALL {
                    local_of[index]
                } else {
                    local_of[next]
                }
            })
        })
        .collect();

    let bits = usize::BITS - (cells.len() - 1).leading_zeros();
    Pocket {
        moves,
        dist: cells.iter().map(|&index| dist[index]).collect(),
        shift,
        mask: (1u64 << bits) - 1,
    }
}

fn local(pocket: &Pocket, state: u64) -> usize {
    ((state >> pocket.shift) & pocket.mask) as usize
}

/// Apply one instruction to every robot
fn step(pockets: &[Pocket], state: u64, direction: usize) -> u64 {
    pockets.iter().fold(0, |next, pocket| {
        let moved = pocket.moves[local(pocket, state)][direction];
        next | (u64::from(moved) << pocket.shift)
    })
}

/// Largest distance to a shelter over the robots; 0 when every robot is on a shelter
fn heuristic(pockets: &[Pocket], state: u64) -> u32 {
    pockets
        .iter()
        .map(|pocket| pocket.dist[local(pocket, state)])
        .max()
        .unwrap_or(0)
}
#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../example1.txt");

    fn example_regions() -> Vec<Region> {
        parse(INPUT)
    }

    #[test]
    fn example_region_1() {
        let regions = example_regions();

        let region_cost_result = region_cost(&regions[0]).expect("No path found");

        assert_eq!(region_cost_result.to_string(), "21");
    }

    #[test]
    fn example_region_2() {
        let regions = example_regions();

        let region_cost_result = region_cost(&regions[1]).expect("No path found");

        assert_eq!(region_cost_result.to_string(), "16");
    }

    #[test]
    fn example_region_3() {
        let regions = example_regions();

        let region_cost_result = region_cost(&regions[2]).expect("No path found");

        assert_eq!(region_cost_result.to_string(), "34");
    }
}
