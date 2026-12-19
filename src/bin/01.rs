use std::collections::HashMap;

advent_of_code::solution!(1);

fn sorted_id_list(input: &str) -> Option<Vec<(u64, u64)>> {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u64>().ok()?;

        counts
            .entry(id)
            .and_modify(|x: &mut u64| *x += 1)
            .or_insert(1);
    }

    let mut ids: Vec<_> = counts.into_iter().collect();
    ids.sort_by_key(|a| std::cmp::Reverse(a.1));
    Some(ids)
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = sorted_id_list(input)?;

    let sum = ids[..3].iter().map(|(id, _)| *id).product();

    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = sorted_id_list(input)?;

    let sum = ids[ids.len().saturating_sub(3)..]
        .iter()
        .map(|(id, _)| *id)
        .product();

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
