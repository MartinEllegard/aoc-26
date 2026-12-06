use std::collections::{HashMap, HashSet};
use crate::shared::{build_graph, parse_edges, Graph};

type Point = (i32, i32);
type Orientation = fn(Point) -> Point;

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

fn distances(graph: &Graph, start: u32) -> HashMap<u32, i32> {
    let first = (HashSet::from([start]), HashSet::from([start])); // (seen, layer)

    std::iter::successors(Some(first), |(seen, layer)| {
        let next: HashSet<u32> = layer
            .iter()
            .flat_map(|id| &graph[id])
            .copied()
            .filter(|n| !seen.contains(n))
            .collect();
        let seen = seen.union(&next).copied().collect();
        Some((seen, next))
    })
    .map(|(_, layer)| layer)
    .take_while(|layer| !layer.is_empty())
    .enumerate()
    .flat_map(|(depth, layer)| layer.into_iter().map(move |id| (id, depth as i32)))
    .collect()
}

fn local_coords(graph: &Graph) -> HashMap<u32, (i32, i32)> {
    let corners: Vec<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| *id)
        .collect();

    let a = corners[0];
    let dist_a = distances(graph, a);

    let b = corners
        .iter()
        .copied()
        .filter(|&corner| corner != a)
        .min_by_key(|corner| dist_a[corner])
        .expect("grid has more than one corner");
    let side = dist_a[&b];

    let dist_b = distances(graph, b);

    graph
        .keys()
        .map(|&id| {
            let (da, db) = (dist_a[&id], dist_b[&id]);
            (id, ((da - db + side) / 2, (da + db - side) / 2))
        })
        .collect()
}

fn place(local: &HashMap<u32, Point>, anchors: [(u32, Point); 3], wanted: u32) -> Option<Point> {
    let [(first, first_target), rest @ ..] = anchors;

    ORIENTATIONS.iter().find_map(|rotate| {
        let (rx, ry) = rotate(local[&first]);
        let offset = (first_target.0 - rx, first_target.1 - ry);
        let position = |id: u32| {
            let (x, y) = rotate(local[&id]);
            (x + offset.0, y + offset.1)
        };

        rest.iter()
            .all(|&(id, target)| position(id) == target)
            .then(|| position(wanted))
    })
}

fn solve(input: &str, anchors: [(u32, Point); 3], wanted: u32) -> Point {
    let graph = build_graph(parse_edges(input));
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

    //   4 9 2
    //   1 6 5
    //   3 8 7
    fn example_grid() -> HashMap<u32, Point> {
        HashMap::from([
            (4, (0, 0)), (9, (1, 0)), (2, (2, 0)),
            (1, (0, 1)), (6, (1, 1)), (5, (2, 1)),
            (3, (0, 2)), (8, (1, 2)), (7, (2, 2)),
        ])
    }

    #[test]
    fn places_works() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        let position = place(&example_grid(), anchors, 7);

        assert_eq!(position, Some((12, 22)));
    }
}
