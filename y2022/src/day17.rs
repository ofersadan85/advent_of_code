use advent_of_code_macros::aoc_tests;
use itertools::Itertools;
use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Pixel {
    Empty,
    Moving,
    Full,
}

impl Display for Pixel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "."),
            Self::Moving => write!(f, "@"),
            Self::Full => write!(f, "#"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Down,
}

enum Shape {
    Row,
    Plus,
    LRev,
    Col,
    Square,
}

impl Shape {
    const COUNT: usize = 5;

    fn from_int(i: usize) -> Self {
        match i {
            0 => Self::Row,
            1 => Self::Plus,
            2 => Self::LRev,
            3 => Self::Col,
            4 => Self::Square,
            _ => panic!("Invalid shape"),
        }
    }

    fn to_vec(&self, width: usize) -> Vec<Vec<Pixel>> {
        match self {
            Self::Row => {
                let mut p = vec![vec![Pixel::Empty; width]];
                (2..6).for_each(|i| p[0][i] = Pixel::Moving);
                p
            }
            Self::Plus => {
                let mut p = vec![vec![Pixel::Empty; width]; 3];
                (2..5).for_each(|i| p[1][i] = Pixel::Moving);
                (0..3).for_each(|i| p[i][3] = Pixel::Moving);
                p
            }
            Self::LRev => {
                let mut p = vec![vec![Pixel::Empty; width]; 3];
                (2..5).for_each(|i| p[2][i] = Pixel::Moving);
                (0..3).for_each(|i| p[i][4] = Pixel::Moving);
                p
            }
            Self::Col => {
                let mut p = vec![vec![Pixel::Empty; width]; 4];
                (0..4).for_each(|i| p[i][2] = Pixel::Moving);
                p
            }
            Self::Square => {
                let mut p = vec![vec![Pixel::Empty; width]; 2];
                (2..4).for_each(|i| p[0][i] = Pixel::Moving);
                (2..4).for_each(|i| p[1][i] = Pixel::Moving);
                p
            }
        }
    }
}

struct Game {
    board: VecDeque<Vec<Pixel>>,
    width: usize,
    shape_index: usize,
    jet_index: usize,
    top_of_mover: usize,
}

impl Display for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = self
            .board
            .iter()
            .map(|row| row.iter().map(Pixel::to_string).collect::<String>())
            .join("\n");
        writeln!(f, "{result}")
    }
}

impl Game {
    const SPAWN_GAP: usize = 3;

    const fn new(width: usize) -> Self {
        Self {
            board: VecDeque::new(),
            width,
            shape_index: 0,
            jet_index: 0,
            top_of_mover: 0,
        }
    }

    fn add_shape(&mut self) {
        let mut shape = Shape::from_int(self.shape_index % Shape::COUNT).to_vec(self.width);
        self.shape_index += 1;
        for _ in 0..Self::SPAWN_GAP {
            self.board.push_front(vec![Pixel::Empty; self.width]);
        }
        while let Some(row) = shape.pop() {
            self.board.push_front(row);
        }
        self.top_of_mover = 0;
    }

    fn prune_top(&mut self) {
        loop {
            let top_empty = self.board[0].iter().all(|p| *p == Pixel::Empty);
            if top_empty {
                self.board.pop_front();
            } else {
                break;
            }
        }
    }

    fn get_mover_coordinates(&self) -> Vec<(usize, usize)> {
        let lookup_range = self.top_of_mover..(self.top_of_mover + 4).min(self.board.len());
        self.board
            .range(lookup_range)
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, p)| {
                    if *p == Pixel::Moving {
                        Some((x, y + self.top_of_mover))
                    } else {
                        None
                    }
                })
            })
            .collect()
    }

    fn move_step(&mut self, dir: Direction) -> bool {
        use Direction::{Down, Left, Right};
        use Pixel::{Empty, Full, Moving};
        let mover_coords = self.get_mover_coordinates();
        if mover_coords.is_empty() {
            return false;
        }
        let (min_x, max_x, max_y) = mover_coords
            .iter()
            .fold((self.width, 0, 0), |(min_x, max_x, max_y), (x, y)| {
                (min_x.min(*x), max_x.max(*x), max_y.max(*y))
            });

        let can_move = match dir {
            Left => {
                min_x > 0
                    && mover_coords
                        .iter()
                        .all(|(x, y)| self.board[*y][*x - 1] != Full)
            }
            Right => {
                max_x + 1 < self.width
                    && mover_coords
                        .iter()
                        .all(|(x, y)| self.board[*y][*x + 1] != Full)
            }
            Down => {
                max_y + 1 < self.board.len()
                    && mover_coords
                        .iter()
                        .all(|(x, y)| self.board[*y + 1][*x] != Full)
            }
        };
        if can_move {
            for &(x, y) in &mover_coords {
                self.board[y][x] = Empty;
            }
            for &(x, y) in &mover_coords {
                match dir {
                    Left => self.board[y][x - 1] = Moving,
                    Right => self.board[y][x + 1] = Moving,
                    Down => self.board[y + 1][x] = Moving,
                }
            }
            if dir == Down {
                self.top_of_mover += 1;
            }
        } else if dir == Down {
            for &(x, y) in &mover_coords {
                self.board[y][x] = Full;
            }
            self.top_of_mover = 0;
            self.prune_top();
        }
        can_move
    }

    // Return how many rows of the previous tower were checked for collisions.
    fn drop_shape(&mut self, jets: &[u8]) -> usize {
        let height = self.board.len();
        let mut bottom = height + Self::SPAWN_GAP;
        self.add_shape();
        loop {
            let direction = match jets[self.jet_index] {
                b'<' => Direction::Left,
                b'>' => Direction::Right,
                _ => panic!("Invalid jet"),
            };
            self.jet_index = (self.jet_index + 1) % jets.len();
            self.move_step(direction);
            if !self.move_step(Direction::Down) {
                // The final downward move probes one row below the rock.
                return (height + 1).saturating_sub(bottom);
            }
            bottom -= 1;
        }
    }
}

fn play(directions: &str, shapes: usize) -> usize {
    let mut game = Game::new(7);
    let jets = directions.trim().as_bytes();
    for _ in 0..shapes {
        game.drop_shape(jets);
    }
    game.board.len()
}

fn part_2(directions: &str, shapes: usize) -> usize {
    let jets = directions.trim().as_bytes();
    let mut game = Game::new(7);
    let mut seen = HashMap::new();
    let mut depth = 0;
    for count in 1..=shapes {
        let checked = game.drop_shape(jets);
        // A repeat is safe only if every move since the earlier state
        // depended on the captured rows or on rocks added afterwards.
        if checked > depth {
            depth = checked;
            seen.clear();
        }
        let top = game
            .board
            .iter()
            .take(depth)
            .flatten()
            .copied()
            .collect_vec();
        let state = (count % Shape::COUNT, game.jet_index, top);
        let height = game.board.len();
        if let Some((prev_count, prev_height)) = seen.insert(state, (count, height)) {
            let period = count - prev_count;
            let remaining = shapes - count;
            let skipped = (remaining / period) * (height - prev_height);
            for _ in 0..remaining % period {
                game.drop_shape(jets);
            }
            return game.board.len() + skipped;
        }
    }
    game.board.len()
}

#[aoc_tests]
mod tests {
    const EXAMPLE: &str = ">>><<><>><<<>><>>><<<>>><<<><<<>><>><<>>";

    #[test]
    fn example_1() {
        assert_eq!(play(EXAMPLE, 2022), 3068);
    }

    #[test]
    fn task_1() {
        assert_eq!(play(&read_input(), 2022), 3188);
    }

    #[test]
    fn example_2() {
        let shapes = 1_000_000_000_000;
        assert_eq!(part_2(EXAMPLE, shapes), 1_514_285_714_288);
        assert_eq!(part_2("<", shapes), 2_200_000_000_000);
        assert_eq!(part_2(">", shapes), 2_600_000_000_000);
    }

    #[test]
    fn example_cycle_detection() {
        // Matching only the top row would skip a false cycle here.
        assert_eq!(part_2(">><<", 33), 65);
        assert_eq!(part_2("<<<<>", 1001), 2103);
        for jets in ["<<<<>", "<<>><<>>", "<><><>>", EXAMPLE] {
            for count in [0, 1, 35, 1001, 2022] {
                assert_eq!(part_2(jets, count), play(jets, count), "{jets} {count}");
            }
        }
    }

    #[test]
    fn task_2() {
        let jets = read_input();
        assert_eq!(part_2(&jets, 10_000), play(&jets, 10_000));

        // Repeating the jet pattern changes its length but not the jet stream.
        let shapes = 1_000_000_000_000;
        let height = part_2(&jets, shapes);
        assert_eq!(height, part_2(&jets.trim().repeat(2), shapes));
        println!("Part 2: {height}");
    }
}
