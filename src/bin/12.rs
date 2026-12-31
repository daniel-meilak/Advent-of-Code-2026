// Heavily simplified & inspired by 4HbQ https://www.reddit.com/r/adventofcode/s/ntY9MGffS9

use itertools::Itertools;
use regex::Regex;
use rust_utils::point::Point as GenericPoint;
use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(12, 1);

type Point = GenericPoint<isize>;
type Room = HashMap<Point, char>;
type Doors = HashMap<Point, Point>;
type Steps = HashMap<char, HashMap<Point, HashMap<Point, u64>>>;

fn parse_room(input: &str) -> Room {
    let mut grid = HashMap::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                continue;
            }

            grid.insert(Point::new(x as isize, y as isize), c);
        }
    }

    grid
}

fn flatten(
    room: &Room,
    door_positions: &Doors,
    step_count: &Steps,
    direction: Point,
) -> HashMap<Point, u64> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::from([(door_positions[&direction], direction, 0)]);

    while let Some((door, entry, current_steps)) = queue.pop_front() {
        if distances.contains_key(&(door, entry)) {
            continue;
        }

        distances.insert((door, entry), current_steps);

        let Some(tile) = room.get(&door) else {
            continue;
        };

        for (&exit, new_steps) in step_count[tile][&entry].iter() {
            queue.push_back((door + exit, exit * -1, current_steps + new_steps));
        }
    }

    let mut exit_costs = HashMap::new();
    for (&direction, &exit) in door_positions.iter() {
        let step_past_exit = exit + direction;

        if let Some(&distance) = distances.get(&(step_past_exit, direction * -1)) {
            exit_costs.insert(direction, distance);
        }
    }

    exit_costs
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut recursive_rooms = HashMap::new();
    let mut mundane_rooms = HashMap::new();

    let separator = Regex::new(r"(?:\r\n|\r|\n){2,3}").unwrap();

    for (name, recursive, mundane) in separator.split(input.trim()).tuples::<(_, _, _)>() {
        recursive_rooms.insert(name.chars().nth(6).unwrap(), parse_room(recursive));
        mundane_rooms.insert(name.chars().nth(6).unwrap(), parse_room(mundane));
    }

    let width = recursive_rooms.values().next()?.len().isqrt() as isize;
    let door_positions = HashMap::from([
        (Point::new(-1, 0), Point::new(0, width / 2)),
        (Point::new(1, 0), Point::new(width - 1, width / 2)),
        (Point::new(0, -1), Point::new(width / 2, 0)),
        (Point::new(0, 1), Point::new(width / 2, width - 1)),
    ]);

    let mut step_count: Steps = HashMap::new();

    for &entry in door_positions.keys() {
        for &exit in door_positions.keys() {
            if entry == exit {
                continue;
            }

            step_count
                .entry('.')
                .or_default()
                .entry(entry)
                .or_default()
                .insert(exit, 1);
        }
    }

    let mut workshop = vec![mundane_rooms];
    workshop.extend(std::iter::repeat_n(recursive_rooms, 9));

    for rooms in workshop.iter() {
        let mut new_steps = HashMap::new();

        for (&room_name, room) in rooms.iter() {
            let mut room_steps = HashMap::new();

            for &direction in door_positions.keys() {
                room_steps.insert(
                    direction,
                    flatten(room, &door_positions, &step_count, direction),
                );
            }

            new_steps.insert(room_name, room_steps);
        }

        step_count = new_steps;
    }

    Some(step_count[&'T'][&Point::new(-1, 0)][&Point::new(1, 0)] - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
