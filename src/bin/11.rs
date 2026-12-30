use itertools::Itertools;

advent_of_code::solution!(11);

fn parse(line: &str) -> (i64, &str, Option<(&str, i64)>) {
    match line.split_whitespace().collect_vec().as_slice() {
        [_, _, a, "-", _] => (a.parse().unwrap(), "-", None),
        [_, _, _, "+", a] => (a.parse().unwrap(), "+", None),
        [_, _, a, "-", _, _, _, op @ ("<" | ">"), y] => {
            (a.parse().unwrap(), "-", Some((*op, y.parse().unwrap())))
        }
        [_, _, _, "+", a, _, _, op @ ("<" | ">"), y] => {
            (a.parse().unwrap(), "+", Some((*op, y.parse().unwrap())))
        }
        _ => panic!(),
    }
}

fn inverse(ids: &[i64], a: i64, op: &str) -> Vec<i64> {
    match op {
        "+" => ids.iter().map(|id| id - a).collect_vec(),
        _ => ids.iter().rev().map(|id| a - id + 1).collect_vec(),
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let mut acc = 2026;

    for line in input.trim().lines() {
        let (a, op, condition) = parse(line);

        let applies = match condition {
            Some(("<", y)) => acc < y,
            Some((">", y)) => acc > y,
            _ => true,
        };

        if applies {
            acc = if op == "-" { a - acc } else { acc + a };
        }
    }

    Some(acc)
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut ids = vec![2026, 2027];

    for line in input.trim().lines().rev() {
        let (a, op, condition) = parse(line);

        let previous_ids = inverse(&ids, a, op);

        let Some((comparator, y)) = condition else {
            ids = previous_ids;
            continue;
        };

        let (mut left, mut right, cut) = match comparator {
            ">" => (ids, previous_ids, y + 1),
            _ => (previous_ids, ids, y),
        };

        left.retain(|&id| id < cut);
        right.retain(|&id| id > cut);

        let include_cutoff = (left.len() + right.len()) % 2 != 0;
        ids = left
            .into_iter()
            .chain(include_cutoff.then_some(cut))
            .chain(right)
            .collect();
    }

    Some(ids.chunks_exact(2).map(|r| r[1] - r[0]).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
