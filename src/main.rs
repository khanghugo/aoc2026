use crate::day1::{Part1, Part2};

mod day1;
mod day2;
mod utils;

fn main() {
    println!("{}", Part1::solve());
    println!("{}", Part2::solve());
}

trait Solution<T> {
    fn solve() -> T;
}
