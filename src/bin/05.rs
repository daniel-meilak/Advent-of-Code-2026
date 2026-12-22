use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

advent_of_code::solution!(5);

fn digits(value: u64) -> u32 {
    if value == 0 { 1 } else { value.ilog10() + 1 }
}

fn to_digit(c: char) -> u64 {
    u64::from(c.to_digit(10).unwrap())
}

fn replace(value: u64, from: char, to: char) -> u64 {
    value
        .to_string()
        .replace(from, &to.to_string())
        .parse()
        .unwrap()
}

fn parse(button: &[char], value: u64) -> u64 {
    match button[1] {
        '*' => value * to_digit(button[2]),
        '/' => value / to_digit(button[2]),
        'o' => format!("{value:o}").parse().unwrap(),
        'b' => value / 10,
        _ => match button[2] {
            ']' => value * 10 + to_digit(button[1]),
            '-' => replace(value, button[1], button[4]),
            _ => panic!(),
        },
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let operations: Vec<Vec<_>> = input
        .trim()
        .split(" ")
        .map(|s| s.chars().collect())
        .collect();

    let mut unique_results = HashSet::new();
    for combination in itertools::repeat_n(operations.iter(), 3).multi_cartesian_product() {
        let mut value = 0;
        for operation in combination {
            value = parse(operation, value);
        }

        unique_results.insert(value);
    }

    Some(unique_results.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let operations: Vec<Vec<_>> = input
        .trim()
        .split(" ")
        .map(|s| s.chars().collect())
        .collect();

    let allowed_ops = (1_u64 << operations.len()) - 1;
    let mut unique_results = HashSet::new();
    let mut seen = HashMap::new();
    let mut queue = VecDeque::new();

    queue.push_back((0, allowed_ops));

    while let Some((current, ops)) = queue.pop_front() {
        if ops.is_power_of_two() {
            continue;
        }

        if seen
            .get(&current)
            .is_some_and(|&old_ops| ops & old_ops == ops)
        {
            continue;
        }

        seen.insert(current, ops);

        let mut remaining = ops;
        while remaining != 0 {
            let op_index = remaining.trailing_zeros() as usize;
            let op_bit = 1_u64 << op_index;
            remaining &= remaining - 1;

            let new = parse(&operations[op_index], current);
            if digits(new) > 4 {
                queue.push_back((current, ops & !op_bit));
            } else {
                unique_results.insert(new);
                queue.push_back((new, ops));
            }
        }
    }

    Some(unique_results.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result: Option<u64> = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
