use crate::grid::Grid;

pub fn process(input: &str) -> String {
    Grid::parse(input).count_axis_aligned().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "1");
    }
}
