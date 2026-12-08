use std::collections::HashMap;

use crate::shared::{parse_rules, Rule};

type Matrix = Vec<Vec<f64>>;

fn index_names<'a>(rules: &[(&'a str, Rule<'a>)]) -> HashMap<&'a str, usize> {
    let mut columns = HashMap::new();
    for (name, rule) in rules {
        let mut add = |n: &'a str| {
            let next = columns.len();
            columns.entry(n).or_insert(next);
        };
        add(name);
        match rule {
            Rule::At(_) => {}
            Rule::Offset { from, .. } => add(from),
            Rule::Between(a, b) => {
                add(a);
                add(b);
            }
        }
    }
    columns
}

fn build_matrix(rules: &[(&str, Rule)], columns: &HashMap<&str, usize>) -> Matrix {
    let name_count = columns.len();
    let (rhs_x, rhs_y) = (name_count, name_count + 1);

    rules
        .iter()
        .map(|(name, rule)| {
            let mut row = vec![0.0; name_count + 2];
            match rule {
                Rule::At((x, y)) => {
                    row[columns[name]] += 1.0;
                    row[rhs_x] = f64::from(*x);
                    row[rhs_y] = f64::from(*y);
                }
                Rule::Offset { delta, from } => {
                    row[columns[name]] += 1.0;
                    row[columns[from]] -= 1.0;
                    row[rhs_x] = f64::from(delta.0);
                    row[rhs_y] = f64::from(delta.1);
                }
                Rule::Between(a, b) => {
                    row[columns[name]] += 2.0;
                    row[columns[a]] -= 1.0;
                    row[columns[b]] -= 1.0;
                }
            }
            row
        })
        .collect()
}

const EPSILON: f64 = 1e-9;

fn reduce(matrix: &mut Matrix, name_count: usize) -> Vec<Option<usize>> {
    let mut pivot_rows = vec![None; name_count];
    let mut pivot_row = 0;

    for col in 0..name_count {
        if pivot_row == matrix.len() {
            break;
        }

        let best = (pivot_row..matrix.len())
            .max_by(|&a, &b| {
                matrix[a][col]
                    .abs()
                    .partial_cmp(&matrix[b][col].abs())
                    .unwrap()
            })
            .expect("range is non-empty");
        if matrix[best][col].abs() < EPSILON {
            continue;
        }

        matrix.swap(pivot_row, best);

        let pivot_value = matrix[pivot_row][col];
        for cell in &mut matrix[pivot_row] {
            *cell /= pivot_value;
        }

        let pivot = matrix[pivot_row].clone();
        for (r, row) in matrix.iter_mut().enumerate() {
            let factor = row[col];
            if r == pivot_row || factor.abs() < EPSILON {
                continue;
            }
            for (cell, p) in row.iter_mut().zip(&pivot) {
                *cell -= factor * p;
            }
        }

        pivot_rows[col] = Some(pivot_row);
        pivot_row += 1;
    }
    pivot_rows
}

pub fn process(input: &str) -> String {
    let rules = parse_rules(input);
    let columns = index_names(&rules);
    let name_count = columns.len();

    let mut matrix = build_matrix(&rules, &columns);
    let pivot_rows = reduce(&mut matrix, name_count);

    let x_col = columns["X"]; // name -> column
    let x_row = pivot_rows[x_col].expect("X has no equation"); // column -> row
    let row = &matrix[x_row];

    let x = row[name_count].round() as i32; // rhs x
    let y = row[name_count + 1].round() as i32; // rhs y
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example2.txt");
        assert_eq!(process(input), "2,4");
    }
}
