use std::{collections::HashMap, sync::LazyLock};

advent_of_code::solution!(2);

static DISTANCES: LazyLock<HashMap<(char, char), u64>> = LazyLock::new(|| {
    HashMap::from([
        (('r', 'o'), 1),
        (('r', 'y'), 2),
        (('r', 'g'), 3),
        (('r', 'b'), 4),
        (('r', 'v'), 5),
        (('o', 'r'), 5),
        (('o', 'y'), 1),
        (('o', 'g'), 2),
        (('o', 'b'), 3),
        (('o', 'v'), 4),
        (('y', 'r'), 4),
        (('y', 'o'), 5),
        (('y', 'g'), 1),
        (('y', 'b'), 2),
        (('y', 'v'), 3),
        (('g', 'r'), 3),
        (('g', 'o'), 4),
        (('g', 'y'), 5),
        (('g', 'b'), 1),
        (('g', 'v'), 2),
        (('b', 'r'), 2),
        (('b', 'o'), 3),
        (('b', 'y'), 4),
        (('b', 'g'), 5),
        (('b', 'v'), 1),
        (('v', 'r'), 1),
        (('v', 'o'), 2),
        (('v', 'y'), 3),
        (('v', 'g'), 4),
        (('v', 'b'), 5),
    ])
});

pub fn part_one(input: &str) -> Option<u64> {
    let mut distance = 0;
    let mut position = 'r';

    for step in input.trim().chars() {
        if position == step {
            distance += 6;
            continue;
        } else {
            distance += DISTANCES[&(position, step)];
        }

        position = step;
    }

    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    const ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut count = HashMap::new();

    for step in input.trim().chars() {
        count
            .entry(step)
            .and_modify(|value| *value += 1)
            .or_insert(1);
    }

    let mut distance = 0;
    let mut position = 'r';
    for step in ORDER {
        if !count.contains_key(&step) {
            continue;
        }

        if position == step {
            distance += 6;
        } else {
            distance += DISTANCES[&(position, step)];
            position = step;
        }

        distance += 6 * (count[&step] - 1);
    }

    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
