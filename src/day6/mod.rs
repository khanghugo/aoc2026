use std::collections::{HashMap, HashSet};

use crate::{Solution, utils::text_to_lines};

const DATA: &str = include_str!("data.txt");

type Number = u32; // 4 bytes -> 11MB for the DATA
type Lookup = HashMap<Number, HashSet<Number>>;

fn parse_data(s: &str) -> Lookup {
    let lines = text_to_lines(s);

    // grid is guaranteed to be square
    let mut lookup = HashMap::<Number, HashSet<Number>>::new();

    for line in lines {
        let split_res = line.trim().split('-').collect::<Vec<&str>>();
        let (from, tos) = (split_res[0], split_res[1]);
        let tos = tos.split(',').collect::<Vec<&str>>();

        let from_num = from.parse::<Number>().expect("should parse number");
        let to_nums = tos
            .iter()
            .map(|x| x.parse::<Number>().expect("should parse number"))
            .collect::<Vec<Number>>();

        // insert entries "to" to "from"
        lookup
            .entry(from_num)
            .or_insert(HashSet::new())
            .extend(&to_nums);

        // insert entries "from" to "to"
        to_nums.iter().for_each(|&to_num| {
            lookup
                .entry(to_num)
                .or_insert(HashSet::new())
                .insert(from_num);
        });
    }

    lookup
}

fn find_middle(hm: &Lookup) -> Number {
    let dimension = hm.len().isqrt(); // should be a whole number
    let levels_to_traverse = dimension / 2;

    let (corner_val, _) = hm
        .iter()
        .find(|(_, connected)| connected.len() == 2)
        .expect("should have 1 out of 4 corner");
    let mut corner_val = *corner_val;

    // basically BFS
    let mut visited = HashSet::<Number>::new();

    for _ in 0..levels_to_traverse {
        let anchors = hm
            .get(&corner_val)
            .expect("should have")
            .iter()
            .filter(|x| !visited.contains(x)) // don't go back
            .cloned()
            .collect::<Vec<Number>>();

        // after all that filtering, should have only 2
        assert_eq!(anchors.len(), 2);

        // with filter, this anchors length is guaranteed to be 2
        let anchor1_set = hm.get(&anchors[0]).expect("should have");
        let anchor2_set = hm.get(&anchors[1]).expect("should have");

        let common = anchor1_set
            .intersection(anchor2_set) // should have 2 values
            .find(|x| **x != corner_val)
            .cloned()
            .expect("should check out");

        // don't visit again
        visited.insert(corner_val);
        visited.extend(anchors);
        // visited.extend(anchor1_set);
        // visited.extend(anchor2_set);

        corner_val = common;
    }

    corner_val
}

pub struct Part1;
type Part1Type = Number;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let hm = parse_data(DATA);
        let middle = find_middle(&hm);

        return middle as Part1Type;
    }
}

fn innard_count(level: usize, dimension: usize) -> usize {
    if level == 0 || level >= dimension * 2 - 2 {
        return 0;
    }

    if level <= dimension - 1 {
        level - 1
    } else {
        dimension * 2 - 2 - level - 1
    }
}

/*
 * 5 6 7 8 9
 * 4 5 6 7 8
 * 3 4 5 6 7
 * 2 3 4 5 6
 * 1 2 3 4 5
 */
// Get the matrix coordinate for the nth element of the xyz level starting from an arbitrary side
fn nth_to_matrix_coord(nth: usize, level: usize, dimension: usize) -> (usize, usize) {
    // first
    if level == 0 {
        return (0, 0);
    }

    // last
    if level >= level_count(dimension) - 1 {
        return (dimension - 1, dimension - 1);
    }

    // in between
    if level <= dimension - 1 {
        (level - nth, nth)
    } else {
        (dimension - 1 - nth, nth + level - dimension + 1)
    }
}

fn level_count(dimension: usize) -> usize {
    dimension * 2 - 1
}

// raw map is not deterministic
type RawMap = Vec<Vec<Number>>;

// layout connection into a matrix
// this matrix does not have a deterministic orientation
// the goal is to correlate canonical position of one ID to another
fn build_raw_map(hm: &Lookup) -> RawMap {
    let dimension = hm.len().isqrt(); // should be a whole number

    let (corner_val, corner_set) = hm
        .iter()
        .find(|(_, connected)| connected.len() == 2)
        .expect("should have 1 out of 4 corner");
    let corner_val = *corner_val;
    let corner_vec = corner_set.into_iter().cloned().collect::<Vec<_>>();

    // Add diagonally
    // Add N+1 values to N layer, starting at layer 0
    /*
     * 5
     * 4 5
     * 3 4 5
     * 2 3 4 5
     * 1 2 3 4 5
     */

    let mut visited = HashSet::<Number>::new();
    // frontier can be sorted along the way smartly
    // the result is that adding innard is much easier
    // without iterating through the whole vector to find an element that is next to another
    let mut frontier = corner_vec; // start with layer 1 because layer 0 is added manually
    let mut raw_map: RawMap = vec![vec![0; dimension]; dimension];

    // layer 0 can be added manually
    raw_map[0][0] = corner_val;
    visited.insert(corner_val);

    // at every loop, add current value in the frontier, which is already sorter
    // the goal of the loop is to build the next frontier
    for level in 1..(dimension * 2 - 1) {
        let mut next_frontier = vec![];

        // add current frontier to map
        for (idx, id) in frontier.iter().enumerate() {
            let (x, y) = nth_to_matrix_coord(idx, level, dimension);

            raw_map[y][x] = *id;
        }

        // then visit
        for i in &frontier {
            visited.insert(*i);
        }

        let next_frontier_sets = frontier
            .iter()
            .map(|x| (*x, hm.get(&x).expect("should have")))
            .collect::<Vec<(Number, &HashSet<_>)>>();

        // we are adding for the next level so need to +1 here
        for i in 0..innard_count(level + 1, dimension) {
            let s1 = next_frontier_sets[i].1;
            let s2 = next_frontier_sets[i + 1].1;

            let intersection = s1
                .intersection(s2)
                .filter(|x| !visited.contains(x))
                .nth(0)
                .cloned()
                .expect("should just work");

            visited.insert(intersection);
            next_frontier.push(intersection);
        }

        // now add the corner for the next frontier
        let corner_first = frontier[0];
        let corner_last = frontier.last().cloned().expect("should have");

        // add conditionally because last layer does not have innards
        if let Some(frontier_next_corner_first) = hm
            .get(&corner_first)
            .unwrap()
            .iter()
            .find(|x| !visited.contains(x))
        {
            next_frontier.insert(0, *frontier_next_corner_first);
        }
        if let Some(frontier_next_corner_last) = hm
            .get(&corner_last)
            .unwrap()
            .iter()
            .find(|x| !visited.contains(x))
        {
            next_frontier.push(*frontier_next_corner_last);
        }

        frontier = next_frontier;
    }

    raw_map
}

pub struct Part2;
type Part2Type = (usize, usize);

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let hm = parse_data(DATA);
        let id = 2026;

        let p1 = (47, 30);
        let p2 = (29, 59);
        let p3 = (56, 35);

        let coord = point_position(id, &hm, p1, p2, p3);

        return coord;
    }
}

#[derive(Debug, Clone, Copy)]
struct Circle {
    center: Point,
    radius: f32,
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

impl From<(usize, usize)> for Point {
    fn from(value: (usize, usize)) -> Self {
        Point {
            x: value.0 as f32,
            y: value.1 as f32,
        }
    }
}

enum CircleIntersectionResult {
    One(Point),
    Two((Point, Point)),
    None,
    Infinite,
}

fn circle_intersection(c1: Circle, c2: Circle) -> CircleIntersectionResult {
    let dx = c2.center.x - c1.center.x;
    let dy = c2.center.y - c1.center.y;

    let circle_distance = dx.hypot(dy);

    // 2 circles far apart
    if circle_distance > c1.radius + c2.radius {
        return CircleIntersectionResult::None;
    }

    // one inside another
    if circle_distance < (c1.radius - c2.radius).abs() {
        return CircleIntersectionResult::None;
    }

    if circle_distance <= f32::EPSILON {
        // same circle
        if c1.radius - c2.radius <= f32::EPSILON {
            return CircleIntersectionResult::Infinite;
        }

        return CircleIntersectionResult::None;
    }

    let radius_projection_c1 =
        (c1.radius.powi(2) - c2.radius.powi(2) + circle_distance.powi(2)) / (2. * circle_distance);

    let height = (c1.radius.powi(2) - radius_projection_c1.powi(2)).sqrt();

    let new_x = c1.center.x + radius_projection_c1 * dx / circle_distance;
    let new_y = c1.center.y + radius_projection_c1 * dy / circle_distance;

    if height <= f32::EPSILON {
        return CircleIntersectionResult::One(Point { x: new_x, y: new_y });
    }

    let dh_x = height * dy / circle_distance;
    let dh_y = height * -dx / circle_distance;

    CircleIntersectionResult::Two((
        Point {
            x: new_x + dh_x,
            y: new_y + dh_y,
        },
        Point {
            x: new_x - dh_x,
            y: new_y - dh_y,
        },
    ))
}

fn is_point_on_circle(p: Point, c: Circle) -> bool {
    let result = ((p.x - c.center.x).hypot(p.y - c.center.y).powi(2) - c.radius.powi(2)).abs();

    result <= 0.01
}

fn find_point_in_raw_map(raw_map: &RawMap, id: Number) -> Option<(usize, usize)> {
    raw_map.iter().enumerate().find_map(|(line_idx, line)| {
        if let Some(x) = line.iter().position(|&x| x == id) {
            Some((x, line_idx))
        } else {
            None
        }
    })
}

fn usize_hypot((x0, y0): (usize, usize), (x1, y1): (usize, usize)) -> f32 {
    (x0 as f32 - x1 as f32).hypot(y0 as f32 - y1 as f32)
}

// from a raw map, call out 3 first IDs
// then from given ID, draw 3 different circles from 3 first IDs
// to the given ID
// with correct math, can deduce the position of the given ID
fn point_position<T>(id: Number, hm: &Lookup, p1: T, p2: T, p3: T) -> (usize, usize)
where
    T: Into<Point>,
{
    let raw_map = build_raw_map(hm);

    let id_pos = find_point_in_raw_map(&raw_map, id).unwrap();
    let id1_pos = find_point_in_raw_map(&raw_map, 1).unwrap();
    let id2_pos = find_point_in_raw_map(&raw_map, 2).unwrap();
    let id3_pos = find_point_in_raw_map(&raw_map, 3).unwrap();

    let c1 = Circle {
        center: p1.into(),
        radius: usize_hypot(id_pos, id1_pos),
    };

    let c2 = Circle {
        center: p2.into(),
        radius: usize_hypot(id_pos, id2_pos),
    };

    let c3 = Circle {
        center: p3.into(),
        radius: usize_hypot(id_pos, id3_pos),
    };

    let intersections = match circle_intersection(c1, c2) {
        CircleIntersectionResult::One(point) => vec![point],
        CircleIntersectionResult::Two((p1, p2)) => vec![p1, p2],
        _ => unreachable!("Should have one or 2 points"),
    };

    let id_real_coordinate = intersections
        .into_iter()
        .find(|x| is_point_on_circle(*x, c3))
        .expect("should have one point on the circle");

    (id_real_coordinate.x as usize, id_real_coordinate.y as usize)
}

#[cfg(test)]
mod test {
    use crate::day6::{DATA, build_raw_map, nth_to_matrix_coord, parse_data};

    #[test]
    #[ignore = "just to debug"]
    fn parse_print_example() {
        let i = "\
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let hm = parse_data(i);

        println!("{:?}", hm);
    }

    #[test]
    #[ignore = "just to debug"]
    fn parse_print_data() {
        let hm = parse_data(DATA);
        println!("dimension {}", hm.len());

        let res = hm
            .iter()
            .filter(|(_, connected)| connected.len() == 2)
            .collect::<Vec<_>>();

        println!("{:?}", res);
    }

    #[test]
    #[ignore = "just to debug"]
    fn print_raw_map() {
        let i = "\
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let hm = parse_data(i);

        let raw_map = build_raw_map(&hm);

        println!("{:?}", raw_map);
    }

    #[test]
    fn test_map_sub() {
        /*
         * 5 6 7 8 9
         * 4 5 6 7 8
         * 3 4 5 6 7
         * 2 3 4 5 6
         * 1 2 3 4 5
         */

        assert_eq!(nth_to_matrix_coord(1, 1, 5), (0, 1));
        assert_eq!(nth_to_matrix_coord(0, 4, 5), (4, 0));
        assert_eq!(nth_to_matrix_coord(4, 4, 5), (0, 4));
        assert_eq!(nth_to_matrix_coord(2, 4, 5), (2, 2));

        assert_eq!(nth_to_matrix_coord(0, 5, 5), (4, 1));
        assert_eq!(nth_to_matrix_coord(1, 5, 5), (3, 2));
        assert_eq!(nth_to_matrix_coord(3, 5, 5), (1, 4));

        assert_eq!(nth_to_matrix_coord(0, 7, 5), (4, 3));
        assert_eq!(nth_to_matrix_coord(1, 7, 5), (3, 4));

        assert_eq!(nth_to_matrix_coord(0, 8, 5), (4, 4));
        assert_eq!(nth_to_matrix_coord(0, 0, 5), (0, 0));
    }
}

#[cfg(test)]
mod test_p1 {
    use crate::day6::{find_middle, parse_data};

    #[test]
    fn test_example() {
        let data = "
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let hm = parse_data(data);

        assert_eq!(find_middle(&hm), 6);
    }
}

#[cfg(test)]
mod test_p2 {
    use crate::day6::{parse_data, point_position};

    #[test]
    fn test() {
        let data = "
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let hm = parse_data(data);
        let id = 7;

        let p1 = (11, 20);
        let p2 = (10, 22);
        let p3 = (12, 20);

        let coord = point_position(id, &hm, p1, p2, p3);

        assert_eq!(coord, (12, 22));
    }
}
