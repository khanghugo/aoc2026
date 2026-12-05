use crate::{Solution, utils::text_to_lines};

const DATA: &str = include_str!("data.txt");

pub struct Part1;
type Part1Type = u32;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let lines = text_to_lines(DATA);

        let lines_chars = text_to_chars(lines);
        let square_count = count_square(lines_chars);

        square_count as Part1Type
    }
}

fn line_to_chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

type CharLine = Vec<char>;
type CharLines = Vec<CharLine>;

fn text_to_chars(s: Vec<&str>) -> CharLines {
    s.into_iter()
        .map(|s|
        // make sure to trim to remove newline
        line_to_chars(s.trim()))
        .collect()
}

type Quad = [(usize, usize); 4];

// up right -> up left -> down left -> down right
fn square_vertices_from_top_right(x: usize, y: usize, length: usize) -> Quad {
    quad_vertices_from_point(x, y, length, 0).expect("square should be inbound")
}

fn verify_position_exists(char_lines: &CharLines, pos: (usize, usize)) -> bool {
    char_lines
        .get(pos.1)
        .and_then(|line| line.get(pos.0))
        .is_some_and(|&x| x == '#')
}

fn verify_quad(char_lines: &CharLines, quad: &Quad) -> bool {
    quad.iter().all(|&x| verify_position_exists(char_lines, x))
}

fn count_square(lines: CharLines) -> usize {
    let mut square_count = 0;

    for (line_idx, line) in lines.iter().enumerate() {
        let char_count = line.len();

        for left_idx in 0..char_count {
            if line[left_idx] == '#' {
                for right_idx in (left_idx + 1)..char_count {
                    if line[right_idx] == '#' {
                        let segment_length = right_idx - left_idx;

                        let square =
                            square_vertices_from_top_right(right_idx, line_idx, segment_length);

                        // sub 1 because length != indexable
                        if verify_quad(&lines, &square) {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    square_count
}

pub struct Part2;
type Part2Type = u32;

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let lines = text_to_lines(DATA);

        let lines_chars = text_to_chars(lines);
        let square_count = count_quad(lines_chars);

        square_count as Part2Type
    }
}

fn count_quad(lines: CharLines) -> usize {
    let mut quad_count = 0;
    let line_count = lines.len();

    for left_y in 0..line_count {
        let char_count = lines[left_y].len();

        for left_x in 0..char_count {
            if lines[left_y][left_x] == '#' {
                let char_count = lines[left_y].len();

                // should start iterate from where the left vertex is left off
                // the reason is the symmetrical nature of this
                // if A -> C forms a quad, it is the same for C to A.
                // But A -> C is swept cleanly so no need to sweeps from B -> A and then C -> A again
                // can sweep the same line just fine because of square
                for right_y in left_y..char_count {
                    for right_x in 0..char_count {
                        // trying to find the upper right, so upper right so be to the right of upper left
                        if right_x <= left_x {
                            continue;
                        }

                        if lines[right_y][right_x] == '#' {
                            let x_diff = right_x - left_x;
                            let y_diff = right_y as isize - left_y as isize;

                            let Some(quad) =
                                quad_vertices_from_point(right_x, right_y, x_diff, y_diff)
                            else {
                                continue;
                            };

                            if verify_quad(&lines, &quad) {
                                quad_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    quad_count
}

fn quad_vertices_from_point(x: usize, y: usize, x_diff: usize, y_diff: isize) -> Option<Quad> {
    let top_right = (x, y);
    let top_left = (x.checked_sub(x_diff)?, y.checked_sub_signed(y_diff)?);
    let bottom_left = (
        x.checked_sub(x_diff)
            .and_then(|x| x.checked_sub_signed(y_diff))?,
        y.checked_sub_signed(y_diff)? + x_diff,
    );
    let bottom_right = (x.checked_sub_signed(y_diff)?, y + x_diff);

    // [
    //     (x, y),
    //     (x - x_diff, y - y_diff),
    //     (x - x_diff - y_diff, y - y_diff + x_diff), // top left move to the other point
    //     (x - y_diff, y + x_diff),
    // ]

    return Some([top_right, top_left, bottom_left, bottom_right]);
}

#[cfg(test)]
mod test_p1 {
    use crate::{
        day3::{count_square, text_to_chars},
        utils::text_to_lines,
    };

    fn run_f(s: &str) -> usize {
        let lines = text_to_lines(s);
        let lines_chars = text_to_chars(lines);
        let square_count = count_square(lines_chars);

        square_count
    }

    #[test]
    fn test1() {
        let s = "\
#...#
.....
.....
.....
#...#";

        assert_eq!(run_f(s), 1);
    }

    #[test]
    fn test2() {
        let s = "\
            .....
            .....
            .##..
            .##..
            .....";

        assert_eq!(run_f(s), 1);
    }

    #[test]
    fn test3() {
        let s = "\
            .#..#
            .....
            .....
            .#..#
            .....";

        assert_eq!(run_f(s), 1);
    }

    #[test]
    fn test4() {
        let s = "\
            #..#
            .##.
            .##.
            #..#";

        assert_eq!(run_f(s), 2);
    }

    #[test]
    fn test5() {
        let s = "\
            #...#
            .....
            ..#.#
            .....
            #.#.#";

        assert_eq!(run_f(s), 2);
    }

    #[test]
    fn test6() {
        let s = "\
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#";

        assert_eq!(run_f(s), 2);
    }

    #[test]
    fn test7() {
        let s = "\
            #.#.#
            .....
            #.#.#
            .....
            #.#.#";

        assert_eq!(run_f(s), 5);
    }

    #[test]
    fn test8() {
        let s = "\
            #####
            #####
            #####
            #####
            #####";

        assert_eq!(run_f(s), 30);
    }
}

#[cfg(test)]
mod test_p2 {
    use crate::{
        day3::{count_quad, text_to_chars},
        utils::text_to_lines,
    };

    fn run_f(s: &str) -> usize {
        let lines = text_to_lines(s);
        let lines_chars = text_to_chars(lines);
        let quad_count = count_quad(lines_chars);

        quad_count
    }

    #[test]
    fn test1() {
        let s = "\
            #...#
            .....
            .....
            .....
            #...#";

        assert_eq!(run_f(s), 1);
    }

    #[test]
    fn test2() {
        let s = "\
            .#...
            ....#
            .....
            #....
            ...#.";

        assert_eq!(run_f(s), 1);
    }

    #[test]
    fn test3() {
        let s = "\
            ..#..
            .....
            #...#
            .....
            ..#..";

        assert_eq!(run_f(s), 1);
    }
    #[test]
    fn test4() {
        let s = "\
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";

        assert_eq!(run_f(s), 6);
    }

    #[test]
    fn test5() {
        let s = "\
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..";

        assert_eq!(run_f(s), 6);
    }

    #[test]
    fn test6() {
        let s = "\
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#";

        assert_eq!(run_f(s), 5);
    }

    #[test]
    fn test7() {
        let s = "\
            #######
            #######
            #######
            #######
            #######
            #######
            #######";

        assert_eq!(run_f(s), 196);
    }
}
