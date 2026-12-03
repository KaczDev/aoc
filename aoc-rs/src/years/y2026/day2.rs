use std::collections::HashMap;

use crate::{Solution, reader::read_lines};
use anyhow::Result;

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

fn calculate_distance(instructions: Vec<char>) -> usize {
    // circular buffer for `roygbv`
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut indexes = HashMap::new();
    indexes.insert('r', 0);
    indexes.insert('o', 1);
    indexes.insert('y', 2);
    indexes.insert('g', 3);
    indexes.insert('b', 4);
    indexes.insert('v', 5);
    let mut dist: usize = 0;
    let mut pos = 0; // start at 'r'
    for inst in instructions {
        let mut new_pos = pos;
        let cur = waypoints[pos % waypoints.len()];
        let cur_idx = indexes[&cur];
        let next_idx = indexes[&inst];
        if cur == inst {
            //same -> jump whole list
            let add = waypoints.len();
            dist += add;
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
    }
    dist
}

impl Solution for Day2 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let instructions = read_input(file_name)?;
        let dist = calculate_distance(instructions);
        Ok(format!("{}", dist))
    }

    fn part_b(&self, file_name: &str) -> Result<String> {
        let instructions = read_input(file_name)?;
        let mut counts = HashMap::new();
        // count occurances
        instructions
            .iter()
            .for_each(|c| _ = counts.entry(c).and_modify(|e| *e += 1).or_insert(1));
        // could also be done by multiplying count by 6, then gap between current char and next and
        // multiply that but I wanted to reusee a solution ;)
        //
        // create an instruction on best distance
        //build string
        let mut instructions: Vec<char> = Vec::with_capacity(instructions.len());
        "rvbgyo".chars().for_each(|c| match counts.get(&c) {
            Some(val) => {
                for _ in 0..*val {
                    instructions.push(c);
                }
            }
            None => (),
        });
        // run it through func``
        let res = calculate_distance(instructions);
        Ok(format!("{}", res))
    }
}

#[cfg(test)]
mod tests {
    pub use crate::solution::Solution;
    use crate::years::y2026::day2::Day2;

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
    #[test]
    fn part_2() {
        let d = Day2;
        let files: [(&str, usize); 4] = [
            ("./inputs/2026/day2.test5", 32),
            ("./inputs/2026/day2.test6", 33),
            ("./inputs/2026/day2.test7", 55),
            ("./inputs/2026/day2.test8", 103),
        ];
        for (file, expected) in files {
            let result = d.part_b(file).unwrap();
            let expected = expected.to_string();
            assert_eq!(result, expected)
        }
    }
}
