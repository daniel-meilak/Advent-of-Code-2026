use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use itertools::Itertools;
use rust_utils::point::Point as GenericPoint;

advent_of_code::solution!(10);

type Point = GenericPoint<usize>;

const DIRECTIONS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn parse(input: &str) -> (Vec<Vec<char>>, Vec<Point>, Vec<Point>) {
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

    (grid, starting_positions, shelters)
}

fn distances_from(grid: &[Vec<char>], start: Point) -> Vec<Vec<Option<usize>>> {
    let mut distances = grid.iter().map(|row| vec![None; row.len()]).collect_vec();
    let mut queue = VecDeque::from([start]);

    distances[start.y][start.x] = Some(0);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[current.y][current.x].unwrap() + 1;

        for (dx, dy) in DIRECTIONS {
            let next = Point::new(
                current.x.wrapping_add_signed(dx),
                current.y.wrapping_add_signed(dy),
            );

            if grid[next.y][next.x] != '#' && distances[next.y][next.x].is_none() {
                distances[next.y][next.x] = Some(next_distance);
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
            distances[shelter.y][shelter.x]
        })
        .sum()
}

fn heuristic(positions: &[Point], shelter_distances: &[Vec<Vec<Option<usize>>>]) -> usize {
    positions
        .iter()
        .zip(shelter_distances)
        .filter_map(|(pos, distances)| distances[pos.y][pos.x])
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

        for (dx, dy) in DIRECTIONS {
            let mut next = Vec::new();

            for pos in current.iter() {
                let x = pos.x.wrapping_add_signed(dx);
                let y = pos.y.wrapping_add_signed(dy);

                next.push(if grid[y][x] == '#' {
                    *pos
                } else {
                    Point::new(x, y)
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
