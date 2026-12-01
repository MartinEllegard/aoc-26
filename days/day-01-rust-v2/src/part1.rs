use crate::shared::{histogram, top3_product};

pub fn process(input: &str) -> String {
    top3_product(&histogram(input)).to_string()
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
