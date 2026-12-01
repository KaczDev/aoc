use crate::Solution;
use anyhow::{Result, anyhow};
use std::{fs, str::FromStr};

type Input<T> = Vec<T>;


fn read_input(file_name: &str) -> Result<Input<String>> {
    Ok(fs::read_to_string(file_name)?
        .lines()
        .map(|line|  line.to_string())
        .collect())
}

pub struct Day1;

impl Solution for Day1 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let mut res: usize = 0;
        Ok(format!("{}", res))
    }

    fn part_b(&self, file_name: &str) -> Result<String> {
        let mut res: usize = 0;
        Ok(format!("{}", res))
    }
}

#[cfg(test)]
mod tests {
    pub use crate::solution::Solution;
    use crate::years::y2026::day1::Day1;

    #[test]
    fn part_1() {
        let d1 = Day1;
        let file = "./inputs/2026/day1.test";
        let result = d1.part_a(file).unwrap();
        let expected = String::from("186276");
        assert_eq!(result, expected)
    }
    // #[test]
    // fn part_2() {
    //     let d1 = Day1;
    //     let file = "./inputs/2026/day1.test";
    //     let result = d1.part_b(file).unwrap();
    //     let expected = String::from("6");
    //     assert_eq!(result, expected)
    // }
}
