mod day1;
mod day2;
mod utils;

fn main() {
    // println!("{}", day1::Part1::solve());
    // println!("{}", day1::Part2::solve());

    println!("{}", day2::Part1::solve());
    println!("{}", day2::Part2::solve());
}

trait Solution<T> {
    fn solve() -> T;
}
