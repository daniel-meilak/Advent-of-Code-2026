use itertools::Itertools;

advent_of_code::solution!(8);

fn from_iter(pass_length: usize, index: usize) -> usize {
    (((-7.0 + 8.0 * (index - pass_length + 1) as f64).sqrt() - 1.0) / 2.0).floor() as usize
}

fn original_index(pass_length: usize, index: usize) -> usize {
    let mut current_index = index;

    while current_index >= pass_length {
        let iter = from_iter(pass_length, current_index);
        current_index = iter + ((iter + 1) * (iter + 2)) / 2 + pass_length - current_index - 1;
    }

    current_index
}

fn parse(input: &str) -> (Vec<char>, usize, usize) {
    let (_, a, _, _, b, _, _, c) = input.split_whitespace().collect_tuple().unwrap();

    let seed = a.chars().collect_vec();
    let start = b.parse::<usize>().unwrap() - 1;
    let count = c.parse::<usize>().unwrap();

    (seed, start, count)
}

fn get_password(input: &str, offset: usize) -> String {
    let (seed, mut start, count) = parse(input);

    start += offset;

    let mut password = String::new();
    for i in 0..count {
        password.push(seed[original_index(seed.len(), start + i)]);
    }

    password
}

pub fn part_one(input: &str) -> Option<String> {
    Some(get_password(input, 0))
}

pub fn part_two(input: &str) -> Option<String> {
    Some(get_password(input, 100000000000000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("dceacbed"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("edebcaac"));
    }
}
