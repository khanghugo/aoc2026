use crate::{
    Solution,
    utils::{frequency_map, text_to_lines},
};

const DATA: &str = include_str!("data.txt");
const COLOR_COUNT: usize = 6;

pub struct Part1;
type Part1Type = u32;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let lines = text_to_lines(DATA);
        let line = lines[0];
        let total_move = moving(line);

        total_move as Part1Type
    }
}

pub struct Part2;
type Part2Type = u32;

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let lines = text_to_lines(DATA);
        let line = lines[0];
        let total = rearrange(line);

        total as Part2Type
    }
}

fn distance(prev: i32, curr: i32) -> usize {
    COLOR_COUNT - (prev - curr).rem_euclid(COLOR_COUNT as i32) as usize
}

fn moving(s: &str) -> usize {
    let (total_move, _) = s.chars().fold((0, 0), |(acc, prev), c| {
        let mapped_c = color_to_num(c);
        let move_count = distance(prev, mapped_c);

        (acc + move_count, mapped_c)
    });

    return total_move;
}

fn rearrange(s: &str) -> usize {
    let mut prev = 0;
    let mut total = 0;

    let fmap = frequency_map(&s.chars().collect::<Vec<char>>());

    for c in "rvbgyo".chars() {
        if s.contains(c) {
            let mapped_c = color_to_num(c);

            total += distance(prev, mapped_c);
            total += (fmap.get(&c).expect("should have entry") - 1) * COLOR_COUNT;

            prev = mapped_c;
        }
    }

    return total;
}

fn color_to_num(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod test_part1 {
    use crate::day2::moving;

    #[test]
    fn test1() {
        assert_eq!(moving("obbvb"), 16);
    }

    #[test]
    fn test2() {
        assert_eq!(moving("roygbv"), 11);
    }

    #[test]
    fn test3() {
        assert_eq!(moving("vbgyor"), 30);
    }

    #[test]
    fn test4() {
        assert_eq!(moving("vvvvvv"), 35);
    }
}

#[cfg(test)]
mod test_part2 {
    use crate::day2::rearrange;

    #[test]
    fn test1() {
        assert_eq!(rearrange("rybryb"), 32);
    }

    #[test]
    fn test2() {
        assert_eq!(rearrange("rrbbyy"), 32);
    }

    #[test]
    fn test3() {
        assert_eq!(rearrange("vrvbvg"), 33);
    }

    #[test]
    fn test4() {
        assert_eq!(rearrange("rvvvbg"), 33);
    }

    #[test]
    fn test5() {
        assert_eq!(rearrange("groovyyoyo"), 55);
    }

    #[test]
    fn test6() {
        assert_eq!(rearrange("roygbvroygbvroygbv"), 103);
    }
}
