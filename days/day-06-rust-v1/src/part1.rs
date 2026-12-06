use std::collections::HashSet;
use crate::shared::{build_graph, parse_edges, Graph};

fn peel(graph: &Graph) -> Graph {
    let survivors: HashSet<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 4)
        .map(|(id, _)| *id)
        .collect();

    survivors
        .iter()
        .map(|id| {
            let neighbors = graph[id]
                .iter()
                .copied()
                .filter(|n| survivors.contains(n))
                .collect();
            (*id, neighbors)
        })
        .collect()
}
pub fn process(input: &str) -> String {
    let graph = build_graph(parse_edges(input));

    std::iter::successors(Some(graph), |g| Some(peel(g)))
        .find(|g| g.len() <= 1)
        .and_then(|g| g.keys().next().copied())
        .map(|id| id.to_string())
        .expect("grid has no single middle light")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "6");
    }
}
