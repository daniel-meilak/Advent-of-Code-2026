use std::collections::{HashMap, HashSet, VecDeque};

use rust_utils::point::Point as PointType;

advent_of_code::solution!(6);

type Graph = HashMap<u16, HashSet<u16>>;
type Point = PointType<isize>;
type Matrix = (Point, Point);

#[cfg(test)]
const POINT1: Point = Point { x: 11, y: 20 };
#[cfg(test)]
const POINT2: Point = Point { x: 10, y: 22 };
#[cfg(test)]
const POINT3: Point = Point { x: 12, y: 20 };
#[cfg(test)]
const ID_TO_FIND: u16 = 7;

#[cfg(not(test))]
const POINT1: Point = Point { x: 47, y: 30 };
#[cfg(not(test))]
const POINT2: Point = Point { x: 29, y: 59 };
#[cfg(not(test))]
const POINT3: Point = Point { x: 56, y: 35 };
#[cfg(not(test))]
const ID_TO_FIND: u16 = 2026;

fn parse(input: &str) -> Graph {
    let mut graph = HashMap::new();

    let lines = input
        .lines()
        .map(|line| line.split('-').collect::<Vec<_>>());

    for node in lines {
        let id = node[0].parse::<u16>().unwrap();
        let connections = node[1]
            .split(',')
            .map(|s| s.parse::<u16>().unwrap())
            .collect();

        graph.insert(id, connections);
    }

    graph
}

fn fill_in(graph: &mut Graph) {
    let missing_connections: Vec<_> = graph
        .iter()
        .flat_map(|(&id, connections)| connections.iter().map(move |&connection| (connection, id)))
        .collect();

    for (connection, id) in missing_connections {
        graph.entry(connection).or_default().insert(id);
    }
}

fn find_corners(graph: &Graph) -> Vec<u16> {
    let mut corners = Vec::new();

    for (id, connections) in graph {
        if connections.len() == 2 {
            corners.push(*id);
        }
    }

    corners
}

fn find_centre(graph: &Graph, corners: Vec<u16>) -> u16 {
    let mut queue: VecDeque<_> = corners.iter().map(|id| (0, id)).collect();
    let mut visited = HashSet::new();
    let mut highest = (0, 0);

    while let Some((tier, id)) = queue.pop_front() {
        if !visited.insert(id) {
            continue;
        }

        if tier > highest.0 {
            highest = (tier, *id);
        }

        queue.extend(graph[id].iter().map(|node| (tier + 1, node)));
    }

    highest.1
}

fn path_between_corners(graph: &Graph, start: u16, ends: Vec<u16>) -> Vec<u16> {
    let mut queue = VecDeque::from([start]);
    let mut visited = HashSet::from([start]);
    let mut came_from = HashMap::new();

    let end = loop {
        let current = queue.pop_front().unwrap();

        if ends.contains(&current) {
            break current;
        }

        for &connection in &graph[&current] {
            if visited.insert(connection) {
                came_from.insert(connection, current);
                queue.push_back(connection);
            }
        }
    };

    let mut path = vec![end];
    let mut current = end;
    while current != start {
        current = came_from[&current];
        path.push(current);
    }

    path
}

fn get_positions(graph: &Graph, frontier: Vec<u16>) -> HashMap<u16, Point> {
    let mut path = frontier.clone();
    let mut positions = HashMap::new();
    let mut visited: HashSet<u16> = HashSet::new();

    for y in 0..path.len() {
        visited.extend(path.iter());
        let mut next_frontier = Vec::new();
        // for (x, id) in path.iter().enumerate() {

        // }

        for (x, id) in path.iter().enumerate() {
            positions.insert(*id, Point::new(x as isize, y as isize));

            for connection in graph[id].iter() {
                if visited.contains(connection) {
                    continue;
                }

                next_frontier.push(*connection);
                break;
            }
        }

        path = next_frontier;
    }

    positions
}

fn find_translation(a: Point, b: Point, c: Point) -> Matrix {
    let u = b - a;
    let v = c - a;
    let u_ = POINT2 - POINT1;
    let v_ = POINT3 - POINT1;

    let d = u.x * v.y - v.x * u.y;

    (
        Point::new(u_.x * v.y - v_.x * u.y, v_.x * u.x - u_.x * v.x) / d,
        Point::new(u_.y * v.y - v_.y * u.y, v_.y * u.x - u_.y * v.x) / d,
    )
}

fn apply_translation(m: Matrix, a: Point, p: Point) -> String {
    let mut result = p - a;
    result = Point::new(
        m.0.x * result.x + m.0.y * result.y,
        m.1.x * result.x + m.1.y * result.y,
    );
    result += POINT1;

    format!("{},{}", result.x, result.y)
}

pub fn part_one(input: &str) -> Option<u16> {
    let mut graph = parse(input);

    fill_in(&mut graph);

    let corners = find_corners(&graph);

    Some(find_centre(&graph, corners))
}

pub fn part_two(input: &str) -> Option<String> {
    let mut graph = parse(input);

    fill_in(&mut graph);

    let mut corners = find_corners(&graph);

    let path = path_between_corners(&graph, corners.pop().unwrap(), corners);

    let positions = get_positions(&graph, path);

    let matrix = find_translation(positions[&1], positions[&2], positions[&3]);

    Some(apply_translation(
        matrix,
        positions[&1],
        positions[&ID_TO_FIND],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("12,22"));
    }
}
