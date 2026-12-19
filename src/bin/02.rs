advent_of_code::solution!(2);

fn value(c: char) -> usize {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0,
    }
}

fn distances(a: usize, b: usize) -> usize {
    if b > a {
        b - a
    } else {
        6 - a + b
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut distance = 0;
    let mut position = 1;

    for step in input.trim().chars().map(value) {
        if position == step {
            distance += 6;
            continue;
        } else {
            distance += distances(position, step);
        }

        position = step;
    }

    Some(distance)
}

pub fn part_two(input: &str) -> Option<usize> {
    let order = [1, 6, 5, 4, 3, 2];
    let mut count = [0; 7];

    for step in input.trim().chars().map(value) {
        count[step] += 1;
    }

    let mut distance = 0;
    let mut position = 1;
    for step in order {
        if count[step] == 0 {
            continue;
        }

        if position == step {
            distance += 6;
        } else {
            distance += distances(position, step);
            position = step;
        }

        distance += 6 * (count[step] - 1);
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
