/*
The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following, where A and B are placeholders for numbers:

[A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
[*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
[/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
[A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
[oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
[bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.

Task:
Rather than call you every time they want to cook something in the microwave,
the Elves would like to know every number that they can reach with at most three button presses (starting from the screen displaying 0).

Answer:
The sum of all of these numbers (counting each distinct number only once).
*/
use crate::shared::{find_possible_number, parse_input_to_microwave_interface};
const STARTING_NUMBER: u64 = 0;
const MAX_PRESSES: usize = 3;
const MAX_VALUE: u64 = u64::MAX;
pub fn process(input: &str) -> String {
    let buttons = parse_input_to_microwave_interface(input);
    // Find possible
    find_possible_number(&buttons, STARTING_NUMBER, MAX_PRESSES, MAX_VALUE)
        .iter()
        .sum::<u64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "4268");
    }
}
