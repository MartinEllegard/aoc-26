use crate::shared::{parse, Graph};
use std::collections::VecDeque;

pub type Point = (i32, i32);
type Orientation = fn(Point) -> Point;

const UNREACHED: i32 = -1;
const CORNER_DEGREE: usize = 2;

const ORIENTATIONS: [Orientation; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-x, y),
    |(x, y)| (x, -y),
    |(x, y)| (-x, -y),
    |(x, y)| (y, x),
    |(x, y)| (-y, x),
    |(x, y)| (y, -x),
    |(x, y)| (-y, -x),
];

pub fn distances(graph: &Graph, start: u32) -> Vec<i32> {
    let mut dist = vec![UNREACHED; graph.capacity()];
    let mut queue = VecDeque::from([start]);
    dist[start as usize] = 0;

    while let Some(id) = queue.pop_front() {
        let next_dist = dist[id as usize] + 1;
        for &neighbor in graph.neighbors(id) {
            if dist[neighbor as usize] == UNREACHED {
                dist[neighbor as usize] = next_dist;
                queue.push_back(neighbor);
            }
        }
    }
    dist
}

fn corners(graph: &Graph) -> Vec<u32> {
    graph
        .ids()
        .filter(|&id| graph.degree(id) == CORNER_DEGREE)
        .collect()
}

fn assert_all_reached(graph: &Graph, dist: &[i32]) {
    assert!(
        graph.ids().all(|id| dist[id as usize] != UNREACHED),
        "grid is not connected"
    );
}

fn local_coords(graph: &Graph) -> Vec<Option<Point>> {
    let corners = corners(graph);
    let a = *corners.first().expect("grid has no corners");
    let dist_a = distances(graph, a);
    assert_all_reached(graph, &dist_a);

    let b = corners
        .iter()
        .copied()
        .filter(|&corner| corner != a)
        .min_by_key(|&corner| dist_a[corner as usize])
        .expect("grid has more than one corner");
    let side = dist_a[b as usize];
    let dist_b = distances(graph, b);
    assert_all_reached(graph, &dist_b);

    let mut local = vec![None; graph.capacity()];
    for id in graph.ids() {
        let (da, db) = (dist_a[id as usize], dist_b[id as usize]);
        local[id as usize] = Some(((da - db + side) / 2, (da + db - side) / 2));
    }
    local
}

fn lookup(local: &[Option<Point>], id: u32) -> Point {
    local
        .get(id as usize)
        .copied()
        .flatten()
        .unwrap_or_else(|| panic!("light {id} is not in the grid"))
}

/// `None` means no orientation fits; panics if any involved light is absent.
pub fn place(local: &[Option<Point>], anchors: [(u32, Point); 3], wanted: u32) -> Option<Point> {
    let [(first, first_target), rest @ ..] = anchors;
    let wanted_local = lookup(local, wanted);
    let rest_local = rest.map(|(id, target)| (lookup(local, id), target));
    let first_local = lookup(local, first);

    ORIENTATIONS.iter().find_map(|rotate| {
        let (rx, ry) = rotate(first_local);
        let offset = (first_target.0 - rx, first_target.1 - ry);
        let position = |point: Point| {
            let (x, y) = rotate(point);
            (x + offset.0, y + offset.1)
        };

        rest_local
            .iter()
            .all(|&(point, target)| position(point) == target)
            .then(|| position(wanted_local))
    })
}

pub fn solve(input: &str, anchors: [(u32, Point); 3], wanted: u32) -> Point {
    let graph = parse(input);
    let local = local_coords(&graph);
    place(&local, anchors, wanted).expect("no orientation fits the anchors")
}

pub fn process(input: &str) -> String {
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = solve(input, anchors, 2026);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANCHORS: [(u32, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    //   4 9 2
    //   1 6 5
    //   3 8 7
    fn example_grid() -> Vec<Option<Point>> {
        let mut local = vec![None; 10];
        for (id, point) in [
            (4, (0, 0)),
            (9, (1, 0)),
            (2, (2, 0)),
            (1, (0, 1)),
            (6, (1, 1)),
            (5, (2, 1)),
            (3, (0, 2)),
            (8, (1, 2)),
            (7, (2, 2)),
        ] {
            local[id] = Some(point);
        }
        local
    }

    #[test]
    fn place_finds_wanted_light() {
        assert_eq!(place(&example_grid(), ANCHORS, 7), Some((12, 22)));
    }
}
