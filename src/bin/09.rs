// Big simplification for part 2 thanks to 4HbQ https://www.reddit.com/r/adventofcode/s/uMeqChBF8g

use itertools::Itertools;
use rust_utils::point::Point;
use std::collections::HashMap;
use std::sync::LazyLock;

advent_of_code::solution!(9);

#[derive(PartialEq, Eq)]
enum Part {
    One,
    Two,
}

type Grid = HashMap<Point<isize>, Vec<Point<isize>>>;

static DIRECTIONS: LazyLock<HashMap<char, Vec<Point<isize>>>> = LazyLock::new(|| {
    HashMap::from([
        ('|', vec![Point::new(0, -1), Point::new(0, 1)]),
        ('-', vec![Point::new(-1, 0), Point::new(1, 0)]),
        ('F', vec![Point::new(0, 1), Point::new(1, 0)]),
        ('7', vec![Point::new(0, 1), Point::new(-1, 0)]),
        ('L', vec![Point::new(0, -1), Point::new(1, 0)]),
        ('J', vec![Point::new(0, -1), Point::new(-1, 0)]),
        (
            '.',
            vec![
                Point::new(0, -1),
                Point::new(0, 1),
                Point::new(-1, 0),
                Point::new(1, 0),
            ],
        ),
        ('#', vec![]),
    ])
});

fn base_cost(c: char) -> isize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn parse(input: &str) -> Grid {
    let mut grid = HashMap::new();

    for (y, line) in input.trim().lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            let pos = Point::new(x as isize, y as isize);
            let neighbours = DIRECTIONS[&c]
                .clone()
                .iter()
                .map(|d| *d + pos)
                .collect_vec();
            grid.insert(pos, neighbours);
        }
    }

    grid
}

fn resolve(grid: &mut Grid, part: Part) {
    let mut prev = HashMap::new();

    while prev != *grid {
        prev = grid.clone();

        let positions: Vec<_> = grid.keys().cloned().collect();
        for pos in positions {
            if grid[&pos].len() == 2 {
                continue;
            }

            let mut refined = vec![];
            for neighbour in grid[&pos].iter() {
                if let Some(neighbours_neighbours) = grid.get(neighbour)
                    && neighbours_neighbours.contains(&pos)
                {
                    refined.push(*neighbour);
                }
            }
            grid.insert(pos, refined);

            let mut decided_neighbours = vec![];
            for neighbour in grid[&pos].iter() {
                if grid[neighbour].len() == 2 {
                    decided_neighbours.push(*neighbour);
                }
            }

            match decided_neighbours.as_slice() {
                [_, _] => {
                    grid.insert(pos, decided_neighbours);
                }
                [single_neighbour] => {
                    if part != Part::Two {
                        continue;
                    }

                    let mut a = pos;
                    let mut b = *single_neighbour;

                    while grid[&b].len() == 2 {
                        let next = grid[&b]
                            .iter()
                            .copied()
                            .find(|&neighbour| neighbour != a)
                            .unwrap();

                        (a, b) = (b, next);
                    }

                    grid.get_mut(&pos)
                        .unwrap()
                        .retain(|neighbour| neighbour != &b);
                }
                _ => continue,
            }
        }
    }
}

fn cost(grid: &Grid) -> isize {
    let mut cost = 0;
    for (pos, neighbours) in grid.iter() {
        let directions = neighbours.iter().map(|d| *d - *pos).collect_vec();

        let c = DIRECTIONS
            .iter()
            .find(|(_, dirs)| *dirs == &directions)
            .map_or('.', |(&key, _)| key);

        cost += base_cost(c) * (1 + pos.y + (pos.x * 1000));
    }

    cost
}

pub fn part_one(input: &str) -> Option<isize> {
    let mut grid = parse(input);

    resolve(&mut grid, Part::One);

    Some(cost(&grid))
}

pub fn part_two(input: &str) -> Option<isize> {
    let mut grid = parse(input);

    resolve(&mut grid, Part::Two);

    Some(cost(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }
}
