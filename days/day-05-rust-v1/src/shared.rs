use std::collections::HashSet;

pub(crate) enum Operations {
    // x = is a number
    Append,    //[x]
    Multiply,  //[*x]
    Divide,    // [/x]
    Replace,   // [x->y]
    Octal,     // [oct]
    Backspace, // [bksp]
}
pub(crate) struct ButtonOperation {
    operation: Operations,
    number: Option<u16>,
    number2: Option<u16>,
}
impl ButtonOperation {
    fn apply(&self, value: u64) -> u64 {
        match self.operation {
            Operations::Append => {
                let a = self.number.unwrap() as u64;
                let digits = a.checked_ilog10().unwrap_or(0) + 1;
                value * 10u64.pow(digits) + a
            },
            Operations::Multiply => {
                let a = self.number.unwrap() as u64;
                value * a
            },
            Operations::Divide => {
                let a = self.number.unwrap() as u64;
                value / a
            },
            Operations::Replace => {
                let a = self.number.unwrap().to_string();
                let b = self.number2.unwrap().to_string();
                value.to_string().replace(a.as_str(), b.as_str()).parse().unwrap()
            },
            Operations::Octal => {
                format!("{:o}", value).parse().unwrap()
            },
            Operations::Backspace => {
                value / 10
            },
        }
    }
}

fn parse_button(input: &str) -> ButtonOperation {
    let operation = input.replace("[", "").replace("]", "");

    // let count = input.len();
    // if count < 3 && count > 6 {panic!("Input is incorrect")}
    match operation {
        s if s.contains('*') => ButtonOperation {
            operation: Operations::Multiply,
            number: Some(s.replace('*', "").parse().unwrap()),
            number2: None,
        },
        s if s.contains('/') => ButtonOperation {
            operation: Operations::Divide,
            number: Some(s.replace('/', "").parse().unwrap()),
            number2: None,
        },
        s if s.contains('o') => ButtonOperation{
            operation: Operations::Octal,
            number: None,
            number2: None,
        },
        s if s.contains('-') => {
            let (a, b) = s.split_once("->").unwrap();
            ButtonOperation {
                operation: Operations::Replace,
                number: Some(a.parse().unwrap()),
                number2: Some(b.parse().unwrap()),
            }
        },
        s if s.contains('b') => {
            ButtonOperation {
                operation: Operations::Backspace,
                number: None,
                number2: None,
            }
        },
        _ => {
            ButtonOperation {
                operation: Operations::Append,
                number: Some(operation.parse().unwrap()),
                number2: None,
            }
        },
    }
}

pub(crate) fn parse_input_to_microwave_interface(input: &str) -> Vec<ButtonOperation> {
    input
        .lines()
        .next()
        .unwrap() // Fine for aoc
        .split(' ')
        .map(parse_button)
        .collect()
}

pub(crate) fn find_possible_number(
    buttons: &[ButtonOperation],
    base: u64,
    max_presses: usize,
    max_value: u64,
) -> HashSet<u64> {
    let mut seen: HashSet<u64> = HashSet::from([base]);
    let mut frontier = vec![base];

    for _ in 0..max_presses {
        if frontier.is_empty() { break; }
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new_value = button.apply(value);
                if new_value > max_value {
                    continue;
                }
                if seen.insert(new_value) {
                    next.push(new_value);
                }
            }
        }
        frontier = next
    }
    seen
}
