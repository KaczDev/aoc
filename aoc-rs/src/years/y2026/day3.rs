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

// impl Ord for Cord {
//     fn cmp(&self, other: &Self) -> std::cmp::Ordering {
//         self.x.cmp(&other.x).then(self.y.cmp(&other.y))
//     }
// }

impl Cord {
    fn calc_sq_distance(&self, c2: &Cord) -> isize {
        if self.x == c2.x {
            return self.y.abs_diff(c2.y) as isize;
        }
        self.x.abs_diff(c2.x) as isize
    }
}

pub struct Day3;

impl Solution for Day3 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let grid: Grid<char> = read_input(file_name)?;
        //what if I stored
        // all squares and X and Y axis
        // then iterate over input
        // when I meet '#' I check I get the set of other '#'
        // I check whether those are on the same straight position
        // count as square
        // store a sqaure corner cords in a set to avoid duplicates
        let mut corners: HashSet<Cord> = HashSet::new();
        // let mut x_axis_corners: HashMap<usize, HashSet<Cord>> = HashMap::new();
        // let mut y_axis_corners: HashMap<usize, HashSet<Cord>> = HashMap::new();
        for r in 0..grid[0].len() {
            for c in 0..grid[r].len() {
                let ch = grid::get_element(&grid, (r, c));
                if *ch == '#' {
                    let cord = Cord {
                        x: c as isize,
                        y: r as isize,
                    };

                    corners.insert(cord);
                    // x_axis_corners
                    //     .entry(x)
                    //     .and_modify(|s| _ = s.insert(cord))
                    //     .or_insert(vec![cord].into_iter().collect());
                    // y_axis_corners
                    //     .entry(x)
                    //     .and_modify(|s| _ = s.insert(cord))
                    //     .or_insert(vec![cord].into_iter().collect());
                }
            }
        }
        // println!("corners {:?}", corners);
        // println!("x {:?}", x_axis_corners);
        // println!("y {:?}", y_axis_corners);
        let mut squares: HashSet<Vec<Cord>> = HashSet::new();
        for corner in &corners {
            for corner2 in &corners {
                if corner2 == corner {
                    continue;
                }
                //only adjacent corners
                if corner.x != corner2.x && corner.y != corner2.y {
                    continue;
                }
                let d = corner.calc_sq_distance(&corner2);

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
                // println!("dist: {}", d);
                // println!(
                //     "{:?} - {:?} - {:?} - {:?} -  {:?}",
                //     corner, corner2, c2, c3, c4
                // );
                //dedup
                let sq = HashSet::from([*corner, *corner2, c2, c3, c4]);
                let has_all = sq.iter().all(|c| corners.contains(c));
                let mut sq: Vec<Cord> = sq.iter().copied().collect();
                if has_all && sq.len() == 4 {
                    sq.sort();
                    squares.insert(sq);
                }
            }
        }
        // for sq in &squares {
        //     println!("{:?}", sq);
        // }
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
