use crate::Solution;
use crate::utils::{frequency_vector, text_to_lines};

const DATA: &str = include_str!("data.txt");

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
