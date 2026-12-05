use std::collections::{HashMap, HashSet};

use crate::{
    Solution,
    grid::{self, Grid},
    reader::read_lines,
};
use anyhow::Result;

type Input<T> = Grid<T>;

fn read_input(file_name: &str) -> Result<Input<char>> {
    Ok(read_lines(file_name)?
        .map_while(Result::ok)
        .map(|line| line.chars().collect())
        .collect())
}

#[derive(Ord, PartialOrd, Eq, Hash, PartialEq, Debug, Clone, Copy)]
struct Cord {
    x: isize,
    y: isize,
}

impl Cord {
    fn calc_corner_distance(&self, c2: &Cord) -> isize {
        if self.x == c2.x {
            return self.y.abs_diff(c2.y) as isize;
        }
        self.x.abs_diff(c2.x) as isize
    }
    fn is_adjacent(&self, c2: &Cord) -> bool {
        self.x != c2.x && self.y != c2.y
    }
}

pub struct Day3;

impl Solution for Day3 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let grid: Grid<char> = read_input(file_name)?;
        // store all corners
        // go corner by corner that's adjacent
        // calc distance (edge length)
        // calculate other 2 corners
        // check if they are actually in the corners store, thats a square
        let mut corners: HashSet<Cord> = HashSet::new();
        for r in 0..grid[0].len() {
            for c in 0..grid[r].len() {
                let ch = grid::get_element(&grid, (r, c));
                if *ch == '#' {
                    let cord = Cord {
                        x: c as isize,
                        y: r as isize,
                    };
                    corners.insert(cord);
                }
            }
        }
        let mut squares: HashSet<Vec<Cord>> = HashSet::new();
        for corner in &corners {
            for corner2 in &corners {
                if corner2 == corner || !corner.is_adjacent(corner2) {
                    continue;
                }
                let d = corner.calc_corner_distance(&corner2);

                //calculate all 3 other corners and check if they're in set.
                //one will be a duplicate (the corner2)
                let c2 = Cord {
                    x: corner.x + d,
                    y: corner.y,
                };
                let c3 = Cord {
                    x: corner.x,
                    y: corner.y + d,
                };
                let c4 = Cord {
                    x: corner.x + d,
                    y: corner.y + d,
                };
                //dedup
                let sq = HashSet::from([*corner, *corner2, c2, c3, c4]);
                let has_all = sq
                    .iter()
                    .all(|c| corners.contains(c));
                if has_all && sq.len() == 4 {
                    let sq: Vec<Cord> = sq.iter().copied().collect();
                    squares.insert(sq);
                }
            }
        }
        let res = squares.len();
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
    use crate::years::y2026::day3::Day3;

    #[test]
    fn part_1() {
        let d = Day3;
        let files: [(&str, usize); 10] = [
            ("./inputs/2026/day3.test", 1),
            ("./inputs/2026/day3.test2", 1),
            ("./inputs/2026/day3.test3", 1),
            ("./inputs/2026/day3.test4", 1),
            ("./inputs/2026/day3.test5", 2),
            ("./inputs/2026/day3.test6", 2),
            ("./inputs/2026/day3.test7", 2),
            ("./inputs/2026/day3.test8", 2),
            ("./inputs/2026/day3.test9", 5),
            ("./inputs/2026/day3.test10", 30),
        ];
        for (file, expected) in files {
            let result = d.part_a(file).unwrap();
            let expected = expected.to_string();
            assert_eq!(result, expected)
        }
    }
    // #[test]
    // fn part_2() {
    //     let d = Day3;
    //     let files: [(&str, usize); 4] = [
    //         ("./inputs/2026/day3.test5", 32),
    //         ("./inputs/2026/day3.test6", 33),
    //         ("./inputs/2026/day3.test7", 55),
    //         ("./inputs/2026/day3.test8", 103),
    //     ];
    //     for (file, expected) in files {
    //         let result = d.part_b(file).unwrap();
    //         let expected = expected.to_string();
    //         assert_eq!(result, expected)
    //     }
    // }
}
