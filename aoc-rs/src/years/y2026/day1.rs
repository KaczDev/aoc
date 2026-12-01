use crate::{Solution, reader::read_lines};
use anyhow::Result;
use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap},
};

type Input<T> = Vec<T>;

fn read_input(file_name: &str) -> Result<Input<usize>> {
    Ok(read_lines(file_name)?
        .map_while(Result::ok)
        .map(|line| {
            line.parse()
                .expect(&format!("Couldn't parse line - '{}'", line))
        })
        .collect())
}

pub struct Day1;

#[derive(Debug, Eq, Clone)]
struct ID {
    count: usize,
    id: usize,
}

impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Ord for ID {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialOrd for ID {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Solution for Day1 {
    fn part_a(&self, file_name: &str) -> Result<String> {
        let input = read_input(file_name)?;
        let mut max_heap: BinaryHeap<ID> = BinaryHeap::new();
        // stores <ID, count>
        let mut counts: HashMap<usize, usize> = HashMap::new();
        input
            .iter()
            .for_each(|id| _ = counts.entry(*id).and_modify(|c| *c += 1).or_insert(1));
        for k in counts.keys() {
            let count = counts.get(&k).expect("never happen");
            max_heap.push(ID {
                id: *k,
                count: *count,
            });
        }
        let mut res = 1;
        for _ in 0..3 {
            let id = max_heap.pop().expect("Should at least be 3 in PQ");
            res *= id.id;
        }
        Ok(format!("{}", res))
    }

    fn part_b(&self, file_name: &str) -> Result<String> {
        let input = read_input(file_name)?;
        let mut min_heap: BinaryHeap<Reverse<ID>> = BinaryHeap::new();
        // stores <ID, count>
        let mut counts: HashMap<usize, usize> = HashMap::new();
        input
            .iter()
            .for_each(|id| _ = counts.entry(*id).and_modify(|c| *c += 1).or_insert(1));
        for k in counts.keys() {
            let count = counts.get(&k).expect("never happen");
            let id = ID {
                id: *k,
                count: *count,
            };
            min_heap.push(Reverse(id));
        }
        let mut res = 1;
        for _ in 0..3 {
            let Reverse(ID { count: _, id }) = min_heap.pop().expect("Should at least be 3 in PQ");
            res *= id;
        }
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

    #[test]
    fn part_2() {
        let d1 = Day1;
        let file = "./inputs/2026/day1.test";
        let result = d1.part_b(file).unwrap();
        let expected = String::from("193050");
        assert_eq!(result, expected)
    }
}
