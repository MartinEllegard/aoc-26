use crate::shared::{parse, robots, shelter_distances, Region};

pub fn process(input: &str) -> String {
    // Placeholder: number of lines in the input.
    parse(input)
        .iter()
        .map(region_cost)
        .product::<u64>()
        .to_string()
}

fn region_cost(region: &Region) -> u64 {
    let dist = shelter_distances(region);
    robots(region)
        .into_iter()
        .map(|robot| {
            assert_ne!(dist[robot], u32::MAX, "robot has no reachable shelter");
            u64::from(dist[robot])
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "48384");
    }
}
