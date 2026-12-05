use std::collections::HashSet;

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
    y: isize,
    x: isize,
}

impl Cord {
    fn calc_sq_edge_length(&self, c2: &Cord) -> isize {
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
        let corners = get_corners(&grid);
        let mut squares: HashSet<Vec<Cord>> = HashSet::new();
        for corner in &corners {
            for corner2 in &corners {
                if corner2 == corner || !corner.is_adjacent(corner2) {
                    continue;
                }
                let d = corner.calc_sq_edge_length(&corner2);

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
                let has_all = sq.iter().all(|c| corners.contains(c));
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
        let grid: Grid<char> = read_input(file_name)?;
        let corners = get_corners(&grid);
        let mut squares: HashSet<Vec<Cord>> = HashSet::new();
        for corner in &corners {
            for corner2 in &corners {
                if corner == corner2 {
                    continue;
                }
                //sum_x - diff_y is equal to 2x the center cord
                let sum_x = corner.x + corner2.x;
                let sum_y = corner.y + corner2.y;
                let diff_x = corner.x - corner2.x; // equals 2 * dx
                let diff_y = corner.y - corner2.y; // equals 2 * dy

                // Check if (sum_x - diff_y) and (sum_y + diff_x) are divisible by 2
                if (sum_x - diff_y) % 2 != 0 || (sum_y + diff_x) % 2 != 0 {
                    continue;
                }
                // (sum_x - diff_y) / 2 is equal to (corner.x+corner2.x)/2 - (corner.x-corner2.x)/2
                let c3 = Cord {
                    x: (sum_x - diff_y) / 2,
                    y: (sum_y + diff_x) / 2,
                };
                let c4 = Cord {
                    x: (sum_x + diff_y) / 2,
                    y: (sum_y - diff_x) / 2,
                };
                if corners.contains(&c3) && corners.contains(&c4) {
                    let mut sq = vec![*corner, *corner2, c3, c4];
                    // println!("{:?}", sq);
                    sq.sort();
                    squares.insert(sq);
                }
            }
        }
        let res = squares.len();
        Ok(format!("{}", res))
    }
}

fn get_corners(grid: &Grid<char>) -> HashSet<Cord> {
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
    corners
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
    #[test]
    fn part_2() {
        let d = Day3;
        let files: [(&str, usize); 8] = [
            ("./inputs/2026/day3.test", 1),
            ("./inputs/2026/day3.test11", 1),
            ("./inputs/2026/day3.test12", 1),
            ("./inputs/2026/day3.test13", 1),
            ("./inputs/2026/day3.test14", 6),
            ("./inputs/2026/day3.test15", 6),
            ("./inputs/2026/day3.test16", 5),
            ("./inputs/2026/day3.test17", 196),
        ];
        for (file, expected) in files {
            let result = d.part_b(file).unwrap();
            let expected = expected.to_string();
            assert_eq!(result, expected)
        }
    }
}
