use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::shared::{parse, robots, shelter_distances, Region, WALL};

pub fn process(input: &str) -> String {
    parse(input)
        .iter()
        .map(|region| region_cost(region).expect("Unpathable"))
        .product::<u64>()
        .to_string()
}

fn region_cost(region: &Region) -> Option<u64> {
    let w = region.width as isize;
    let dist = shelter_distances(region);
    let start = robots(region);
    let mut best: HashMap<Vec<usize>, u32> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u32, Reverse<u32>, Vec<usize>)>> = BinaryHeap::new();

    let h = heuristic(&dist, &start);
    best.insert(start.clone(), 0);
    heap.push(Reverse((h, Reverse(0), start)));

    while let Some(Reverse((_, Reverse(g), state))) = heap.pop() {
        if heuristic(&dist, &state) == 0 {
            return Some(u64::from(g));
        }

        if g > best[&state] {
            continue;
        }

        for offset in [-w, w, -1, 1] {
            let next = step(region, &state, offset);
            let g_next = g + 1;
            if best.get(&next).is_none_or(|&old| g_next < old) {
                best.insert(next.clone(), g_next);
                heap.push(Reverse((
                    g_next + heuristic(&dist, &next),
                    Reverse(g_next),
                    next,
                )));
            }
        }
    }
    None
}

/// Compute if next step works for all possitions
fn step(region: &Region, state: &[usize], offset: isize) -> Vec<usize> {
    state
        .iter()
        .map(|&pos| {
            let next = pos as isize + offset;
            if region.grid[next as usize] == WALL {
                pos
            } else {
                next as usize
            }
        })
        .collect()
}

/// Largest distance[pos] over the robots in state, it's 0 when every robot is on a shelter
/// Works as a goal checker
fn heuristic(dist: &[u32], state: &[usize]) -> u32 {
    state.iter().map(|&pos| dist[pos]).max().unwrap_or(0)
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
