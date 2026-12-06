use std::collections::{HashMap, HashSet};

pub type Graph = HashMap<u32, HashSet<u32>>;

pub fn parse_edges(input: &str) -> impl Iterator<Item = (u32, u32)> + '_ {
    input.lines().flat_map(|line| {
        let (id, rest) = line.split_once('-').unwrap();
        let id: u32 = id.parse().unwrap();
        rest.split(',')
            .map(move |n| n.parse::<u32>().unwrap())
            .flat_map(move |n| [(id, n), (n, id)])
    })
}

pub fn build_graph(edges: impl Iterator<Item = (u32, u32)>) -> Graph {
    edges.fold(HashMap::new(), |mut graph, (a, b)| {
        graph.entry(a).or_default().insert(b);
        graph
    })
}

pub fn peel(graph: &Graph) -> Graph {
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
