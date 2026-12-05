/*
Sometimes, when their code is compiling, the Elves have time for more than three button presses.
They'd like to know every number they can make using the buttons on the fancy microwave.

Of course, even fancy microwaves have limits,
regardless of what the fancy salespeople want you to believe.
In this case, the fancy microwave's screen can only display at most four digits.
As a safety feature, if a button would cause the value displayed by the screen to exceed four digits,
that button instead does nothing.

So, if the displayed value were 4096, pushing [*2] would change the value to 8192.
However, pushing [*2] while the screen shows 8192 would have no effect, leaving the displayed value as 8192.

Consider the above example again.
Starting from 0, you could obtain many different numbers with any number of button presses.
The sum of every distinct number you could obtain is 35332647.
*/
use crate::shared::{find_possible_number, parse_input_to_microwave_interface};
const STARTING_NUMBER: u64 = 0;
const MAX_PRESSES: usize = usize::MAX;
const MAX_VALUE: u64 = 9999;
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
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "35332647");
    }
}
