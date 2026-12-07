use std::collections::{HashMap, HashSet};

use nom::{
    IResult as _IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, i32, multispace0},
    combinator::{all_consuming, map},
    multi::many0,
    sequence::{delimited, preceded, separated_pair},
};

use crate::Solution;

type Number = i32;
type Location = String;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Sequence {
    Position {
        x: Number,
        y: Number,
    },
    Offset {
        x: Number,
        y: Number,
        from: Location,
    },
    Between {
        from: Location,
        to: Location,
    },
    AntiBetween {
        close: Location,
        far: Location,
    },
}

// a location might have multiple sequences
type Lookup = HashMap<Location, Vec<Sequence>>;
type IResult<'a, T> = _IResult<&'a str, T>;

fn parse_sequence(i: &str) -> IResult<'_, Sequence> {
    alt((
        map(
            preceded(tag("at "), separated_pair(i32, tag(","), i32)),
            |(x, y)| Sequence::Position { x, y },
        ),
        map(
            preceded(
                tag("between "),
                separated_pair(alpha1, tag(" and "), alpha1),
            ),
            |(x, y): (&str, &str)| Sequence::Between {
                from: x.to_owned(),
                to: y.to_owned(),
            },
        ),
        map(
            separated_pair(separated_pair(i32, tag(","), i32), tag(" from "), alpha1),
            |((x, y), from): (_, &str)| Sequence::Offset {
                x,
                y,
                from: from.to_owned(),
            },
        ),
    ))
    .parse(i)
}

fn parse_line(i: &str) -> IResult<'_, (Location, Sequence)> {
    map(
        separated_pair(
            alpha1,
            (multispace0, tag("is"), multispace0),
            parse_sequence,
        ),
        |(location, sequence)| (location.to_owned(), sequence),
    )
    .parse(i)
}

fn parse_input(i: &str) -> IResult<'_, Lookup> {
    let mut res = Lookup::new();

    let (i, v) =
        all_consuming(many0(delimited(multispace0, parse_line, multispace0))).parse(i.trim())?;

    for (location, sequence) in v {
        res.entry(location).or_insert(vec![]).push(sequence);
    }

    Ok((i, res))
}

type Position = (Number, Number);

fn get_location_position(hm: &Lookup, location: &Location) -> Option<Position> {
    let mut visited = HashSet::new();

    _get_location_position(hm, location, &mut visited)
}

fn _get_location_position<'a>(
    hm: &'a Lookup,
    location: &'a Location,
    visited: &mut HashSet<&'a Location>,
) -> Option<Position> {
    println!("location {}", location);

    if !visited.insert(location) {
        return None;
    }

    let sequences = hm
        .get(location)
        .expect("location should exist inside lookup");

    let mut res = None;

    for sequence in sequences {
        let result = match sequence {
            // easy branch, just return
            Sequence::Position { x, y } => {
                let pos = (*x, *y);
                // println!("{} is {:?}", location, pos);

                Some(pos)
            }
            // not so easy branches, will do recursion
            Sequence::Offset { x, y, from } => {
                let Some((location_x, location_y)) = _get_location_position(hm, from, visited)
                else {
                    continue;
                };

                let pos = (location_x + x, location_y + y);
                // println!("{} is {:?}", location, pos);

                Some(pos)
            }
            Sequence::Between { from, to } => {
                let Some((x0, y0)) = _get_location_position(hm, from, visited) else {
                    continue;
                };
                let Some((x1, y1)) = _get_location_position(hm, to, visited) else {
                    continue;
                };

                let pos = ((x0 + x1) / 2, (y0 + y1) / 2);
                // println!("{} is {:?}", location, pos);

                Some(pos)
            }
            Sequence::AntiBetween { close, far } => {
                let Some((x0, y0)) = _get_location_position(hm, close, visited) else {
                    continue;
                };
                let Some((x1, y1)) = _get_location_position(hm, far, visited) else {
                    continue;
                };

                let pos = (x0 * 2 - x1, y0 * 2 - y1);
                // println!("{} is {:?}", location, pos);

                Some(pos)
            }
        };

        // good
        if let Some(result) = result {
            res = Some(result);
            break;
        }
    }

    // visited everything, can't do no more
    // backtrack
    visited.remove(location);

    return res;
}

const DATA: &str = include_str!("data.txt");
const SHOVEL: &str = "SHOVEL";

pub struct Part1;
type Part1Type = Position;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let hm = parse_input(&DATA)
            .expect("should parse DATA.txt just fine")
            .1;

        let shovel_owned = SHOVEL.to_owned();

        get_location_position(&hm, &shovel_owned).expect("should have result")
    }
}

fn build_symmetry(mut hm: Lookup) -> Lookup {
    let mut new_entries: Vec<(Location, Sequence)> = vec![];

    hm.iter().for_each(|(location, sequences)| {
        for sequence in sequences {
            match sequence {
                // position, no symmetry
                Sequence::Position { .. } => (),
                Sequence::Offset { x, y, from } => {
                    let new_sequence = Sequence::Offset {
                        x: -*x,
                        y: -*y,
                        from: location.to_owned(),
                    };
                    let new_entry = (from.to_owned(), new_sequence);

                    new_entries.push(new_entry);
                }

                Sequence::Between { from, to } => {
                    // new made up concept, anti between
                    // if X is between A and B and X and A is known
                    // then we can find B
                    // B is antibetween
                    let new_entry1 = (
                        from.into(),
                        Sequence::AntiBetween {
                            close: location.into(),
                            far: to.into(),
                        },
                    );

                    let new_entry2 = (
                        to.into(),
                        Sequence::AntiBetween {
                            close: location.into(),
                            far: from.into(),
                        },
                    );

                    new_entries.push(new_entry1);
                    new_entries.push(new_entry2);
                }
                // Antibetween is made here so no need to build symmetry
                Sequence::AntiBetween { .. } => (),
            }
        }
    });

    for (location, sequence) in new_entries {
        hm.entry(location).or_insert(vec![]).push(sequence);
    }

    hm
}

#[cfg(test)]
mod test {
    use crate::day7::{Lookup, Sequence, parse_input};

    #[test]
    fn test_parse() {
        let i = "\
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";

        let hm = parse_input(i).unwrap().1;

        let gt = Lookup::from([
            (
                "A".to_owned(),
                vec![Sequence::Position { x: 10606, y: 13707 }],
            ),
            (
                "B".to_owned(),
                vec![Sequence::Offset {
                    x: 17,
                    y: -161,
                    from: "A".into(),
                }],
            ),
            (
                "C".into(),
                vec![Sequence::Offset {
                    x: -91,
                    y: 60,
                    from: "D".into(),
                }],
            ),
            (
                "E".to_owned(),
                vec![Sequence::Position { x: 10379, y: 13888 }],
            ),
            (
                "G".into(),
                vec![Sequence::Offset {
                    x: 0,
                    y: 0,
                    from: "H".into(),
                }],
            ),
            (
                "SHOVEL".to_owned(),
                vec![Sequence::Between {
                    from: "F".into(),
                    to: "C".into(),
                }],
            ),
            (
                "F".to_owned(),
                vec![Sequence::Position { x: 9960, y: 13817 }],
            ),
            (
                "D".to_owned(),
                vec![Sequence::Between {
                    from: "E".into(),
                    to: "B".into(),
                }],
            ),
        ]);

        assert_eq!(hm, gt);
    }
}

#[cfg(test)]
mod test_p1 {
    use crate::day7::{SHOVEL, get_location_position, parse_input};

    #[test]
    fn test() {
        let i = "\
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";

        let hm = parse_input(i).unwrap().1;
        let shovel_owned = SHOVEL.to_owned();

        assert_eq!(
            get_location_position(&hm, &shovel_owned).unwrap(),
            (10185, 13797)
        );
    }
}

#[cfg(test)]
mod test_p2 {
    use crate::day7::{DATA, build_symmetry, get_location_position, parse_input};

    #[test]
    #[ignore = "just here to print"]
    fn test_debug() {
        let hm = parse_input(DATA).unwrap().1;
        let hm = build_symmetry(hm);

        assert!(hm.contains_key("WBJ".into()));
        println!("WBJ Sequence {:?}", hm.get("WBJ".into()));
        println!("D Sequence {:?}", hm.get("D".into()));
        println!("JH Sequence {:?}", hm.get("JH".into()));
        println!("FMRK Sequence {:?}", hm.get("FMRK".into()));
        println!("GKF Sequence {:?}", hm.get("GKF".into()));

        let location = String::from("X");
        let pos = get_location_position(&hm, &location);
        println!("Final position{:?}", pos);

        // assert_eq!(get_location_position(&hm, &shovel_owned), (10185, 13797));
    }

    #[test]
    fn test1() {
        let i = "\
            A is at 0,0
            A is between SHOVEL and X
            SHOVEL is 10,10 from X
            ";
        let hm = parse_input(i).unwrap().1;
        let hm = build_symmetry(hm);

        assert_eq!(
            get_location_position(&hm, &"X".to_owned()).unwrap(),
            (-5, -5)
        );
    }
}
