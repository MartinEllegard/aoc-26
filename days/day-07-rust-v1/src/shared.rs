use std::collections::HashMap;

pub(crate) type Coordinates = (i32, i32);
pub(crate) type Positions<'a> = HashMap<&'a str, Coordinates>;

pub(crate) enum Rule<'a> {
    At(Coordinates),
    Offset { delta: Coordinates, from: &'a str },
    Between(&'a str, &'a str),
}

pub(crate) fn parse_rules(input: &str) -> Vec<(&str, Rule<'_>)> {
    input.lines().map(parse_line).collect()
}

fn parse_line(input: &str) -> (&str, Rule<'_>) {
    let (name, second) = input.split_once(" ").unwrap();
    (name, parse_line_rule(second))
}

fn parse_line_rule(input: &str) -> Rule<'_> {
    match input {
        between if between.contains("between") => {
            let (_, others) = between.split_once("between ").unwrap();
            // D is between E and B
            let (a, b) = others.split_once(" and ").unwrap();
            Rule::Between(a, b)
        }
        is_at if is_at.contains("is at") => {
            let coords = extract_coordinates(is_at.split_once("is at ").unwrap().1);
            Rule::At(coords)
        }
        _ => {
            let main = input.split_once("is ").unwrap().1;
            let (part1, part2) = main.split_once(" from ").unwrap();
            let coords = extract_coordinates(part1);
            Rule::Offset {
                delta: coords,
                from: part2,
            }
        }
    }
}

fn extract_coordinates(input: &str) -> Coordinates {
    let split = input.split_once(",").unwrap();
    (
        split.0.parse::<i32>().unwrap(),
        split.1.parse::<i32>().unwrap(),
    )
}
