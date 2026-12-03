use crate::{Solution, reader::read_lines};
use anyhow::{Result, anyhow};

type Input<T> = Vec<T>;


fn read_input(file_name: &str) -> Result<Input<String>> {
    Ok(read_lines(file_name)?
        .map_while(Result::ok)
        .map(|line| {
            line.to_string()
        })
        .collect())
}

pub struct DayXNumber;

impl Solution for DayXNumber {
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
    use crate::years::y2026::dayXNumber::DayXNumber;

    #[test]
    fn part_1() {
        let d = DayXNumber;
        let file = "./inputs/2026/dayXNumber.test";
        let result = d.part_a(file).unwrap();
        let expected = String::from("186276");
        assert_eq!(result, expected)
    }
    // #[test]
    // fn part_2() {
    //     let d = DayXNumber;
    //     let file = "./inputs/2026/dayXNumber.test";
    //     let result = d.part_b(file).unwrap();
    //     let expected = String::from("6");
    //     assert_eq!(result, expected)
    // }
}
