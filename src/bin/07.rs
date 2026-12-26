// heavily inspired by 4HbQ - https://www.reddit.com/r/adventofcode/s/NaVpNfnn5s

use core::panic;
use std::collections::{HashMap, HashSet};

use rust_utils::point::Point;

advent_of_code::solution!(7);

const VALUE: &str = "ZZZZZ";

fn match_equation(line: &str) -> HashMap<&str, Point<f32>> {
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [a, _, _, c] => {
            HashMap::from([
                (*a, Point::new(1.0, 0.0)),
                (VALUE, c.parse::<Point<_>>().unwrap()),
            ])
        },
        [a, _, c, _, b] => {
            HashMap::from([
                (*a, Point::new(1.0, 0.0)),
                (*b, Point::new(-1.0, 0.0)),
                (VALUE, c.parse::<Point<_>>().unwrap()),
            ])
        },
        [a, _, _, b, _, c] => {
            HashMap::from([
                (*a, Point::new(2.0,0.0)),
                (*b, Point::new(-1.0, 0.0)),
                (*c, Point::new(-1.0, 0.0)),
            ])
        },
        [a] => {
            HashMap::from([(*a, Point::new(-1.0, 0.0))])
        }
        _ => panic!("wrong number of words"),
    }
}

fn gaussian_elimination<'a>(input: &'a str, search_item: &'a str) -> Point<f32> {
    let mut equations = HashMap::new();

    for line in input.trim().lines().chain(std::iter::once(search_item)) {
        let mut current_equation = match_equation(line);

        while let Some(pivot_key) = current_equation.keys().min().filter(|&&key| key < VALUE) {
            let pivot_equation = equations.entry(*pivot_key).or_insert(current_equation.clone());

            let intersection = current_equation
                .keys()
                .copied()
                .chain(pivot_equation.keys().copied())
                .collect::<HashSet<_>>();

            let factor = current_equation[pivot_key].x / pivot_equation[pivot_key].x;

            let mut reduced_equation = HashMap::new();
            for key in intersection {
                if key == *pivot_key {
                    continue;
                }

                let coefficient = current_equation.get(key).copied().unwrap_or_default() - pivot_equation.get(key).copied().unwrap_or_default() * factor;

                if coefficient != Point::new(0.0, 0.0) {
                    reduced_equation.insert(key, coefficient);
                }
            }

            current_equation = reduced_equation;
        }

        if line == search_item {
            return current_equation[VALUE];
        } 
    }

    panic!();
}

pub fn part_one(input: &str) -> Option<String> {
    let Point{ x, y } = gaussian_elimination(input, "SHOVEL");
    
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let Point{ x, y } = gaussian_elimination(input, "X");
    
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("10185,13797"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("10379,13888"));
    }
}
