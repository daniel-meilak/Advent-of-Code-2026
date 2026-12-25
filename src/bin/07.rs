use std::{collections::{HashMap, hash_map::Entry}, vec};

advent_of_code::solution!(7);

#[cfg(test)]
const ITEM: &str = "X";

#[cfg(not(test))]
const ITEM: &str = "X";

enum Rule<'a> {
    At(i32, i32),
    Between(&'a str, &'a str),
    From(i32, i32, &'a str),
}

fn get_keys(input: &str) -> HashMap<&str, Vec<&str>> {
    let mut keys: HashMap<&str, Vec<&str>> = HashMap::new();
    
    for line in input.trim().lines() {
        let mut split = line.split(' ');
        let key = split.next().unwrap();

        match keys.entry(key) {
            Entry::Vacant(entry) => { entry.insert(split.collect()); },
            Entry::Occupied(mut entry) => {
                if entry.get().contains(&"X") {
                    entry.insert(split.collect());
                }
            }
        }
        
    }

    keys
}

fn create_rule<'a>(raw_rule: &[&'a str]) -> Rule<'a> {
    match raw_rule[1] {
        "at" => raw_rule[2]
            .split_once(',')
            .map(|(x, y)| Rule::At(x.parse().unwrap(), y.parse().unwrap()))
            .unwrap(),
        "between" => Rule::Between(raw_rule[2], raw_rule[4]),
        _ => raw_rule[1]
            .split_once(',')
            .map(|(x, y)| Rule::From(x.parse().unwrap(), y.parse().unwrap(), raw_rule[3]))
            .unwrap(),
    }
}

fn resolve_rule<'a>(
    rule: &Rule<'a>,
    values: &mut HashMap<&'a str, (i32, i32)>,
    current: &'a str,
    stack: &mut Vec<&'a str>,
) {
    match rule {
        Rule::At(x, y) => {
            values.insert(current, (*x, *y));
            stack.pop();
        }
        Rule::Between(a, b) => match (values.get(a), values.get(b)) {
            (None, None) => {
                stack.push(a);
                stack.push(b);
            }
            (None, _) => stack.push(a),
            (_, None) => stack.push(b),
            (Some(a_value), Some(b_value)) => {
                values.insert(
                    current,
                    ((a_value.0 + b_value.0) / 2, (a_value.1 + b_value.1) / 2),
                );
                stack.pop();
            }
        },
        Rule::From(x, y, a) => {
            if let Some(a_value) = values.get(a) {
                values.insert(current, (a_value.0 + *x, a_value.1 + *y));
                stack.pop();
            }

            stack.push(a);
        }
    }
}

fn resolve_locations<'a>(start: &'a str,keys: &HashMap<&'a str, Vec<&'a str>>) -> HashMap<&'a str, (i32, i32)> {
    let mut stack = vec![start];
    let mut values = HashMap::new();
    let mut rules = HashMap::new();

    while let Some(&current) = stack.last() {
        if values.contains_key(current) {
            stack.pop();
            continue;
        }

        let rule = rules
            .entry(current)
            .or_insert_with(|| create_rule(&keys[current]));

        resolve_rule(rule, &mut values, current, &mut stack);
    }

    values
}

fn distance(locations: &[(i32, i32)], origin: &(i32, i32)) -> i32 {
    let mut closest = i32::MAX;

    for loc in locations {
        if loc == origin {
            continue;
        }

        let distance = ((origin.0 - loc.0).pow(2) + (origin.1 - loc.1).pow(2)).isqrt();

        closest = closest.min(distance);
    }

    closest
}

pub fn part_one(input: &str) -> Option<String> {
    let keys = get_keys(input);
    let start = "SHOVEL";

    let values = resolve_locations(start, &keys);

    let (x,y) = values[start];
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let keys = get_keys(input);

    let values = resolve_locations(ITEM, &keys);

    let (x,y) = values[ITEM];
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
        assert_eq!(result.as_deref(), Some("10606,13707"));
    }
}
