use std::collections::HashMap;

use crate::shared::{parse_rules, Coordinates, Positions, Rule};

// type NamedPoint = (String, Coordinates);

fn try_resolve(rule: &Rule, known: &Positions) -> Option<Coordinates> {
    match rule {
        Rule::At(pos) => Some(*pos),
        Rule::Offset { delta, from } => {
            let base = known.get(from)?;
            Some((base.0 + delta.0, base.1 + delta.1))
        }
        Rule::Between(a, b) => {
            let a_pos = known.get(*a)?;
            let b_pos = known.get(*b)?;
            let middle_0 = a_pos.0.midpoint(b_pos.0);
            let middle_1 = a_pos.1.midpoint(b_pos.1);
            Some((middle_0, middle_1))
        }
    }
}

fn resolve(input: &str) -> Option<String> {
    let mut pending = parse_rules(input);
    let mut known: Positions = HashMap::with_capacity(pending.len());

    loop {
        let before = pending.len();

        pending.retain(|(name, rule)| match try_resolve(rule, &known) {
            Some(pos) => {
                known.insert(*name, pos);
                false
            }
            None => true,
        });
        if let Some((x, y)) = known.get("SHOVEL") {
            return Some(format!("{x},{y}"));
        }
        if pending.len() == before {
            return None;
        }
    }
}
pub fn process(input: &str) -> String {
    resolve(input).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "10185,13797");
    }
}
