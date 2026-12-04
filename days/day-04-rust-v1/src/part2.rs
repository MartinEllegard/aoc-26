use crate::shared::find_minimum_instructions;

// Part 2 difference
// There should not be linebreaks in the input
// So new line inputs need to be removed

pub fn process(input: &str) -> String {
    let merged = input.lines().flat_map(str::bytes).collect::<Vec<u8>>();

    find_minimum_instructions(&merged).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "16");
    }

    #[test]
    fn crlf_input_matches_lf_input() {
        let lf = include_str!("../example2.txt").replace("\r\n", "\n");
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(process(&crlf), process(&lf));
    }
}
