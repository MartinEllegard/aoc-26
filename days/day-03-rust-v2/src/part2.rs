use crate::grid::Grid;

pub fn process(input: &str) -> String {
    Grid::parse(input).count_all_squares().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "6");
    }
}
