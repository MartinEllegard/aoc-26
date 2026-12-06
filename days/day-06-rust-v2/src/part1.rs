use crate::shared::{parse, Graph, MAX_NEIGHBORS};

fn outer_ring(graph: &Graph) -> Vec<u32> {
    graph
        .ids()
        .filter(|&id| graph.degree(id) < MAX_NEIGHBORS)
        .collect()
}

fn expand_layer(graph: &Graph, layer: &[u32], seen: &mut [bool], next: &mut Vec<u32>) {
    next.clear();
    for &id in layer {
        for &neighbor in graph.neighbors(id) {
            if !seen[neighbor as usize] {
                seen[neighbor as usize] = true;
                next.push(neighbor);
            }
        }
    }
}

fn innermost_layer(graph: &Graph) -> Vec<u32> {
    let mut seen = vec![false; graph.capacity()];
    let mut layer = outer_ring(graph);
    for &id in &layer {
        seen[id as usize] = true;
    }
    let mut next = Vec::with_capacity(layer.len());

    loop {
        expand_layer(graph, &layer, &mut seen, &mut next);
        if next.is_empty() {
            return layer;
        }
        std::mem::swap(&mut layer, &mut next);
    }
}

pub fn process(input: &str) -> String {
    let graph = parse(input);

    match innermost_layer(&graph).as_slice() {
        [middle] => middle.to_string(),
        _ => panic!("grid has no single middle light"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(process(include_str!("../example1.txt")), "6");
    }
}
