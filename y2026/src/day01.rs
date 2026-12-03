use advent_of_code_common::Solver;
use itertools::Itertools;

struct Part1;
impl Solver<'_> for Part1 {
    type Output = usize;

    fn solve(&self, input: &str) -> Self::Output {
        input
            .lines()
            .map(|line| line.parse::<usize>())
            .flatten()
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|(_k, v)| *v)
            .rev()
            .take(3)
            .map(|(k, _v)| k)
            .product()
    }

    fn file_path(&self) -> std::path::PathBuf {
        crate::default_input_path!()
    }
}

struct Part2;
impl Solver<'_> for Part2 {
    type Output = usize;

    fn solve(&self, input: &str) -> Self::Output {
        input
            .lines()
            .map(|line| line.parse::<usize>())
            .flatten()
            .counts()
            .into_iter()
            .sorted_unstable_by_key(|(_k, v)| *v)
            .take(3)
            .map(|(k, _v)| k)
            .product()
    }

    fn file_path(&self) -> std::path::PathBuf {
        crate::default_input_path!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code_common::expect_solution;
    
    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn example1() {
        assert_eq!(Part1.solve(EXAMPLE), 186276);
    }

    #[test]
    fn part1() {
        expect_solution!(Part1, 0, 50516100);
    }

    #[test]
    fn example2() {
        assert_eq!(Part2.solve(EXAMPLE), 193050);
    }

    #[test]
    fn part2() {
        expect_solution!(Part2, 0, 193050);
    }
}
