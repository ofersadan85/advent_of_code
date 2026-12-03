use advent_of_code_common::{
    Solver,
    grid::{Coords, Grid, GridCell},
};

const fn is_tree_cell(cell: &GridCell) -> bool {
    cell.data == '#'
}

fn is_aligned_square(grid: &Grid, point: &impl Coords, size: isize) -> bool {
    let size = size - 1;
    let point = point.as_point();
    grid.get(&point).is_some_and(is_tree_cell)
        && grid.get(&(point + (size, 0))).is_some_and(is_tree_cell)
        && grid.get(&(point + (0, size))).is_some_and(is_tree_cell)
        && grid.get(&(point + (size, size))).is_some_and(is_tree_cell)
}

struct Part1;
impl Solver<'_> for Part1 {
    type Output = usize;

    fn solve(&self, input: &str) -> Self::Output {
        let grid: Grid = input.parse().expect("valid input");
        let max_size = grid.width().min(grid.height());
        (2..=max_size)
            .map(|size| {
                grid.cells
                    .iter()
                    .filter(|(p, _)| is_aligned_square(&grid, *p, size))
                    .count()
            })
            .sum()
    }

    fn file_path(&self) -> std::path::PathBuf {
        crate::default_input_path!()
    }
}

struct Part2;
impl Solver<'_> for Part2 {
    type Output = usize;

    fn solve(&self, _input: &str) -> Self::Output {
        todo!()
    }

    fn file_path(&self) -> std::path::PathBuf {
        crate::default_input_path!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code_common::expect_solution;

    #[test]
    fn example1() {
        let input = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(Part1.solve(input), 30);
        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert_eq!(Part1.solve(input), 5);
    }

    #[test]
    fn part1() {
        expect_solution!(Part1, 0, 398);
    }

    #[test]
    #[ignore]
    fn example2() {
        todo!()
    }

    #[test]
    #[ignore]
    fn part2() {
        expect_solution!(Part2, 0, 0);
    }
}
