use crate::Solution;
use anyhow::Result;
use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    fs,
};

type Input<T> = Vec<T>;

fn read_input(file_name: &str) -> Result<Input<usize>> {
    Ok(fs::read_to_string(file_name)?
        .lines()
        .map(|line| line.parse::<usize>().expect("Not a number!"))
        .collect())
}

pub struct Day1;

impl Solution for Day1 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let input = read_input(file_name)?;
        // stores <count,Set<ID>>
        let mut counts: HashMap<usize, HashSet<usize>> = HashMap::new();
        // stores <ID,count>
        let mut rev_counts: HashMap<usize, usize> = HashMap::new();
        input.into_iter().for_each(|id| {
            let prev_count = rev_counts.get(&id);
            if prev_count.is_some() {
                let prev_count = prev_count.unwrap();
                counts
                    .entry(*prev_count)
                    .and_modify(|ids| _ = ids.remove(&id));
                let new_count = prev_count + 1;
                counts
                    .entry(new_count)
                    .and_modify(|ids| _ = ids.insert(id))
                    .or_insert(HashSet::from([id]));
            } else {
                counts.insert(1, HashSet::from([id]));
            }
            rev_counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
        });
        let top_3_counts = rev_counts.values().sorted().rev().take(3).collect_vec();
        // println!("{:?}", top_3_counts);
        // let mut found_ids = 0;
        let mut res = 1;
        for x in top_3_counts {
            let p: Vec<usize> = counts
                .get_mut(&x)
                .expect("Shouldn't happen")
                .iter()
                .take(1)
                .map(|x| *x)
                .collect();
            let p: usize = *p.get(0).expect("Shouldn't happen!");
            counts.entry(*x).and_modify(|hs| _ = hs.remove(&p));
            // found_ids += 1;
            res *= p;
        }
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
