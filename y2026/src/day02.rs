use advent_of_code_common::Solver;
use itertools::Itertools;

const SEQ: &str = "roygbv";

struct Part1;
impl Solver<'_> for Part1 {
    type Output = usize;

    fn solve(&self, input: &str) -> Self::Output {
        let mut iter = SEQ.chars().cycle().enumerate();
        input
            .chars()
            .map(|c| iter.find(|(_i, ch)| *ch == c).expect("char is present"))
            .last()
            .expect("has moved")
            .0
    }

    fn file_path(&self) -> std::path::PathBuf {
        crate::default_input_path!()
    }
}

struct Part2;
impl Solver<'_> for Part2 {
    type Output = usize;

    fn solve(&self, input: &str) -> Self::Output {
        let counts = input.chars().counts();
        eprint!("{counts:?}");
        let _full_loops = counts.values().sum::<usize>() * SEQ.len();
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
        assert_eq!(Part1.solve("obbvb"), 16);
    }

    #[test]
    fn part1() {
        expect_solution!(Part1, 0, 3559);
    }

    #[test]
    fn example2() {
        assert_eq!(Part2.solve("rybryb"), 32);
        assert_eq!(Part2.solve("vrvbvg"), 33);
        assert_eq!(Part2.solve("groovyyoyo"), 55);
        assert_eq!(Part2.solve("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part2() {
        expect_solution!(Part2, 0, 193050);
    }
}
