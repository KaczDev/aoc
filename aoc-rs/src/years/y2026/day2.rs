use std::collections::HashMap;

use crate::{Solution, reader::read_lines};
use anyhow::{Result, anyhow};

type Input<T> = Vec<T>;

fn read_input(file_name: &str) -> Result<Input<char>> {
    Ok(read_lines(file_name)?
        .map_while(Result::ok)
        .take(1)
        .next()
        .expect("Not a line")
        .chars()
        .collect())
}

pub struct Day2;

impl Solution for Day2 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let mut dist: usize = 0;
        let instructions = read_input(file_name)?;
        // circular buffer for `roygbv`
        let mut indexes = HashMap::new();
        indexes.insert('r', 0);
        indexes.insert('o', 1);
        indexes.insert('y', 2);
        indexes.insert('g', 3);
        indexes.insert('b', 4);
        indexes.insert('v', 5);

        let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
        let mut pos = 0; // start at 'r'
        // println!("Instruction {:?}", instructions);
        for inst in instructions {
            let mut new_pos = pos;
            let cur = waypoints[pos % waypoints.len()];
            let cur_idx = indexes[&cur];
            let next_idx = indexes[&inst];
            // println!("{cur} - {inst}");
            if cur == inst {
                //same -> jump whole list
                let add = waypoints.len();
                dist += add;
                // println!("I: {:?}, dist: {:?}, add: {:?}", inst, dist, add);
                continue;
            }
            if cur_idx > next_idx {
                // move back in list
                new_pos += waypoints.len() - cur_idx + next_idx;
            } else {
                //move forward in list
                new_pos += next_idx - cur_idx;
            }

            let add = new_pos - pos;
            dist += add;
            pos = new_pos;

            // println!("I: {:?}, dist: {:?}, add: {:?}", inst, dist, add);
        }
        Ok(format!("{}", dist))
    }

    fn part_b(&self, file_name: &str) -> Result<String> {
        let mut res: usize = 0;
        let instructions = read_input(file_name)?;
        Ok(format!("{}", res))
    }
}

#[cfg(test)]
mod tests {
    pub use crate::solution::Solution;
    use crate::years::y2026::day2::Day2;

    // macro_rules! file_test {
    //     ($name:ident, $file:expr, $expected:expr) => {
    //         #[test]
    //         fn $name() {
    //             let result = Day2.part_a($file).expect($file);
    //             assert_eq!(result, $expected.to_string(), "file: {}", $file);
    //         }
    //     };
    // }
    //
    // file_test!(part_1_test1, "./inputs/2026/day2.test", 16);
    // file_test!(part_1_test2, "./inputs/2026/day2.test2", 11);
    // file_test!(part_1_test3, "./inputs/2026/day2.test3", 30);
    // file_test!(part_1_test4, "./inputs/2026/day2.test4", 35);

    #[test]
    fn part_1() {
        let d = Day2;
        let files: [(&str, usize); 4] = [
            ("./inputs/2026/day2.test", 16),
            ("./inputs/2026/day2.test2", 11),
            ("./inputs/2026/day2.test3", 30),
            ("./inputs/2026/day2.test4", 35),
        ];
        for (file, expected) in files {
            let result = d.part_a(file).unwrap();
            let expected = expected.to_string();
            assert_eq!(result, expected)
        }
    }
    // #[test]
    // fn part_2() {
    //     let d = Day2;
    //     let file = "./inputs/2026/day2.test";
    //     let result = d.part_b(file).unwrap();
    //     let expected = String::from("6");
    //     assert_eq!(result, expected)
    // }
}
