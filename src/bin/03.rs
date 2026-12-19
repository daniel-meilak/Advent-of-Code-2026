advent_of_code::solution!(3);

const TREE: char = '#';

fn get_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn check_square(grid: &[Vec<char>], p1: (usize, usize), p2: (usize, usize)) -> bool {
    let distance = (p2.0 - p1.0, p2.1 - p1.1);

    let (Some(x1), Some(x2)) = (p2.0.checked_sub(distance.1), p1.0.checked_sub(distance.1)) else {
        return false;
    };

    let bottom_right = grid.get(p2.1 + distance.0).and_then(|line| line.get(x1));
    let bottom_left = grid.get(p1.1 + distance.0).and_then(|line| line.get(x2));

    bottom_right == Some(&TREE) && bottom_left == Some(&TREE)
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = get_grid(input);

    let mut squares = 0;
    for (y, row) in grid.iter().enumerate() {
        let trees = row
            .iter()
            .enumerate()
            .filter_map(|(x, c)| (*c == TREE).then_some(x))
            .collect::<Vec<usize>>();

        for (i, x1) in trees.iter().enumerate() {
            for x2 in &trees[i + 1..] {
                (check_square(&grid, (*x1, y), (*x2, y))).then(|| {
                    squares += 1;
                });
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = get_grid(input);

    let trees: Vec<(usize, usize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, c)| (*c == TREE).then_some((x, y)))
        })
        .collect();

    let mut squares = 0;
    for (i, (x1, y1)) in trees.iter().enumerate() {
        for (x2, y2) in &trees[i + 1..] {
            if x2 <= x1 {
                continue;
            }

            (check_square(&grid, (*x1, *y1), (*x2, *y2))).then(|| squares += 1);
        }
    }

    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
