use crate::shared::{parse, print_time, repair};

pub fn process(input: &str) -> String {
    print_time(&repair(parse(input))).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "1853455");
    }
}
