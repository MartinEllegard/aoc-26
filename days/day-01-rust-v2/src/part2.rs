use crate::shared::{histogram, bottom3_product};

pub fn process(input: &str) -> String {
    bottom3_product(&histogram(input)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "193050");
    }
}
