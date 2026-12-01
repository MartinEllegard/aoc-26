use std::collections::HashMap;

pub fn process(input: &str) -> String {
    let mut ids = HashMap::new();
    for line in input.lines() {
        let product_ids: u32 = line.parse().expect("Not valid u32");
        *ids.entry(product_ids).or_insert(0) += 1;
    }
    let mut sorted_ids: Vec<_> = ids.into_iter().collect();
    // sorted_ids.sort_by(|a, b| b.1.cmp(&a.1));
    sorted_ids.sort_by_key(|a| std::cmp::Reverse(a.1));

    (sorted_ids[0].0 * sorted_ids[1].0 * sorted_ids[2].0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "186276");
    }
}
