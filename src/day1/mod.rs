use std::collections::HashMap;
use std::hash::Hash;

use crate::Solution;
use crate::utils::text_to_lines;

const DATA: &str = include_str!("data.txt");

fn frequency_vector<T>(v: &[T]) -> Vec<(T, usize)>
where
    T: Eq + Hash + Clone,
{
    let mut hm = HashMap::<T, usize>::new();

    v.iter().for_each(|x| {
        *hm.entry(x.clone()).or_insert(0) += 1;
    });

    let mut hm_to_vec: Vec<_> = hm.into_iter().map(|(k, v)| (k, v)).collect();
    hm_to_vec.sort_by(|(_, c1), (_, c2)| c1.cmp(c2));

    return hm_to_vec;
}

pub struct Part1;
type Part1Type = u32;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let lines = text_to_lines(DATA);
        let lines_numbered = lines
            .into_iter()
            .map(|x| x.parse::<Part1Type>())
            .collect::<Result<Vec<Part1Type>, _>>();

        let Ok(lines_numbered) = lines_numbered else {
            panic!("Failed to read text file")
        };

        let fv = frequency_vector(&lines_numbered);

        let answer = fv.iter().rev().take(3).fold(1, |acc, (v, _)| acc * v);

        return answer;
    }
}

pub struct Part2;
type Part2Type = u32;

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let lines = text_to_lines(DATA);
        let lines_numbered = lines
            .into_iter()
            .map(|x| x.parse::<Part2Type>())
            .collect::<Result<Vec<Part2Type>, _>>();

        let Ok(lines_numbered) = lines_numbered else {
            panic!("Failed to read text file")
        };

        let fv = frequency_vector(&lines_numbered);

        let answer = fv.iter().take(3).fold(1, |acc, (v, _)| acc * v);

        return answer;
    }
}
