use advent_of_code_common::file::lines_as_digits_radix;
use advent_of_code_common::v2::{get_neighbors, V2};
use anyhow::{anyhow, Context, Result};
use itertools::iproduct;
use std::collections::VecDeque;
use std::hash::Hash;

const PATH: &str = "../inputs/2022/day12.txt";
const EXAMPLE: &str = "Sabqponm
abcryxxl
accszExk
acctuvwj
abdefghi";

#[derive(Debug, Eq, Clone, Copy)]
struct Node {
    x: usize,
    y: usize,
    value: u32,
    distance: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl Hash for Node {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.x.hash(state);
        self.y.hash(state);
    }
}

impl Node {
    const fn new(x: usize, y: usize, value: u32) -> Self {
        Self {
            x,
            y,
            value,
            distance: usize::MAX,
        }
    }
}

#[derive(Debug, Clone)]
struct Maze {
    data: V2<Node>,
    start: Node,
    end: Node,
}

fn input(example: bool) -> Result<Maze> {
    let data_str = if example {
        EXAMPLE.to_string()
    } else {
        std::fs::read_to_string(PATH).context("failed to read input file")?
    }
    .replace('S', "9")
    .replace('E', "1");
    let data_int: V2<u32> =
        lines_as_digits_radix(&data_str, 36).ok_or_else(|| anyhow!("Invalid input"))?;
    let (height, width) = (data_int.len(), data_int[0].len());
    let mut data: V2<Node> = data_int
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(|(x, value)| Node::new(x, y, *value))
                .collect()
        })
        .collect();
    let end = iproduct!(0..height, 0..width)
        .find(|&(y, x)| data_int[y][x] == 9)
        .map(|(y, x)| Node::new(x, y, 9))
        .with_context(|| "No end found")?;
    let start = iproduct!(0..height, 0..width)
        .find(|&(y, x)| data_int[y][x] == 1)
        .map(|(y, x)| Node::new(x, y, 36))
        .with_context(|| "No start found")?;
    data[end.y][end.x] = end;
    data[start.y][start.x] = start;

    Ok(Maze { data, start, end })
}

fn update_distances(data: &V2<Node>, end: &Node) -> V2<Node> {
    let mut data = data.clone();
    let (h, w) = (data.len(), data[0].len());
    data[end.y][end.x].distance = 0;

    // Every step costs one, so a FIFO queue discovers each cell at its shortest distance.
    let mut visit_next = VecDeque::from([(end.x, end.y)]);
    while let Some((current_x, current_y)) = visit_next.pop_front() {
        let current = data[current_y][current_x];
        for (x, y) in get_neighbors(current_x, current_y, w, h, false) {
            let next = &mut data[y][x];
            if next.distance == usize::MAX && next.value >= current.value - 1 {
                next.distance = current.distance + 1;
                visit_next.push_back((x, y));
            }
        }
    }
    data
}

#[test]
fn example_shortest_path_in_one_pass() {
    // A stack follows the detour up the right column before the direct route.
    let data: V2<Node> = (0..50)
        .map(|y| vec![Node::new(0, y, 10), Node::new(1, y, 10)])
        .collect();
    let distances = update_distances(&data, &data[48][0]);
    assert_eq!(distances[0][0].distance, 48);
}

#[test]
fn example_1() {
    let mut maze = input(true).unwrap();
    maze.data = update_distances(&maze.data, &maze.start);
    maze.end = maze.data[maze.end.y][maze.end.x];
    assert_eq!(maze.end.distance, 31);
}

#[test]
fn task_1() {
    let mut maze = input(false).unwrap();
    maze.data = update_distances(&maze.data, &maze.start);
    maze.end = maze.data[maze.end.y][maze.end.x];
    assert_eq!(maze.end.distance, 412);
}

#[test]
fn example_2() {
    let mut maze = input(true).unwrap();
    maze.data = update_distances(&maze.data, &maze.start);
    let closest = maze
        .data
        .iter()
        .flatten()
        .filter(|n| n.value == 10)
        .min_by_key(|n| n.distance)
        .unwrap()
        .distance;
    assert_eq!(closest, 29);
}

#[test]
fn task_2() {
    let mut maze = input(false).unwrap();
    maze.data = update_distances(&maze.data, &maze.start);
    let closest = maze
        .data
        .iter()
        .flatten()
        .filter(|n| n.value == 10)
        .min_by_key(|n| n.distance)
        .unwrap()
        .distance;
    assert_eq!(closest, 402);
}
