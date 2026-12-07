mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

mod utils;

fn main() {
    // println!("{}", day1::Part1::solve());
    // println!("{}", day1::Part2::solve());

    // println!("{}", day2::Part1::solve());
    // println!("{}", day2::Part2::solve());

    // println!("{}", day3::Part1::solve());
    // println!("{}", day3::Part2::solve());

    // println!("{}", day4::Part1::solve());
    // println!("{}", day4::Part2::solve());

    // println!("{}", day5::Part1::solve());
    // println!("{}", day5::Part2::solve());

    // println!("{}", day6::Part1::solve());
    // println!("{:?}", day6::Part2::solve());

    println!("{:?}", day7::Part1::solve());
    // println!("{:?}", day6::Part2::solve());
}

trait Solution<T> {
    fn solve() -> T;
}
