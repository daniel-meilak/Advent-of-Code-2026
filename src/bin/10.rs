use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use itertools::Itertools;
use rust_utils::{grid::Grid, point::Point};

advent_of_code::solution!(10);

const DIRECTIONS: [Point<isize>; 4] = [
    Point::new(0, -1),
    Point::new(0, 1),
    Point::new(-1, 0),
    Point::new(1, 0)
];

fn parse(input: &str) -> (Grid<char>, Vec<Point<usize>>, Vec<Point<usize>>) {
    let mut grid = Vec::new();
    let mut starting_positions = Vec::new();
    let mut shelters = Vec::new();

    for (y, line) in input.lines().enumerate() {
        let mut row = Vec::new();

        for (x, c) in line.chars().enumerate() {
            match c {
                '@' => starting_positions.push(Point::new(x, y)),
                'S' => shelters.push(Point::new(x, y)),
                _ => {}
            }

            row.push(c)
        }

        grid.push(row);
    }

    (Grid::from_rows(grid).unwrap(), starting_positions, shelters)
}

fn distances_from(grid: &Grid<char>, start: Point<usize>) -> Grid<Option<usize>> {
    let mut distances = Grid::new(grid.width(), grid.height(), None);
    let mut queue = VecDeque::from([start]);

    distances[start] = Some(0);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[current].unwrap() + 1;

        for dir in DIRECTIONS {
            let next = current.wrapping_add_signed(dir);

            if grid[next] != '#' && distances[next].is_none() {
                distances[next] = Some(next_distance);
                queue.push_back(next);
            }
        }
    }

    distances
}

fn instructions(input: &str) -> usize {
    let (grid, positions, shelters) = parse(input);

    positions
        .iter()
        .zip(shelters)
        .filter_map(|(&start, shelter)| {
            let distances = distances_from(&grid, start);
            distances[shelter]
        })
        .sum()
}

fn heuristic(positions: &[Point<usize>], shelter_distances: &[Grid<Option<usize>>]) -> usize {
    positions
        .iter()
        .zip(shelter_distances)
        .filter_map(|(&pos, distances)| distances[pos])
        .max()
        .unwrap()
}

fn broadcast(input: &str) -> usize {
    let (grid, positions, shelters) = parse(input);

    let distances: Vec<_> = shelters
        .iter()
        .map(|&shelter| distances_from(&grid, shelter))
        .collect();

    let mut minimum_steps = 0;
    let mut queue = BinaryHeap::new();
    let mut best_steps = HashMap::from([(positions.clone(), 0)]);

    queue.push(Reverse((heuristic(&positions, &distances), positions, 0)));

    while let Some(Reverse((_, current, steps))) = queue.pop() {
        if steps > best_steps[&current] {
            continue;
        }

        if shelters == current {
            minimum_steps = steps;
            break;
        }

        for dir in DIRECTIONS {
            let mut next = Vec::new();

            for pos in current.iter() {
                let next_pos = pos.wrapping_add_signed(dir);

                next.push(if grid[next_pos] == '#' {
                    *pos
                } else {
                    next_pos
                });
            }

            let next_steps = steps + 1;
            if best_steps
                .get(&next)
                .is_some_and(|&previous| previous <= next_steps)
            {
                continue;
            }

            best_steps.insert(next.clone(), next_steps);
            queue.push(Reverse((
                next_steps + heuristic(&next, &distances),
                next,
                next_steps,
            )));
        }
    }

    minimum_steps
}

pub fn part_one(input: &str) -> Option<usize> {
    let maps = input.trim().split("\n\n").collect_vec();

    Some(maps.iter().map(|&grid| instructions(grid)).product())
}

pub fn part_two(input: &str) -> Option<usize> {
    let maps = input.trim().split("\n\n").collect_vec();

    Some(maps.iter().map(|&grid| broadcast(grid)).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
