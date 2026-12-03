use advent_of_code_common::Solver;

struct Part1;
impl Solver<'_> for Part1 {
    type Output = usize;

    fn solve(&self, _input: &str) -> Self::Output {
        todo!()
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
    #[ignore]
    fn example1() {
        todo!()
    }

    #[test]
    #[ignore]
    fn part1() {
        expect_solution!(Part1, 0, 0);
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
