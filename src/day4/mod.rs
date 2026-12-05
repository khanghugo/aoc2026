use crate::{Solution, utils::text_to_lines};

const DATA: &str = include_str!("data.txt");

pub struct Part1;
type Part1Type = u32;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let lines = text_to_lines(DATA);

        let total = lines.iter().fold(0, |acc, e| acc + fold_barcode(e));

        return total as Part1Type;
    }
}

pub struct Part2;
type Part2Type = u32;

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let lines = text_to_lines(DATA);
        let long_code = lines.concat();
        let total = fold_barcode(&long_code);

        return total as Part2Type;
    }
}

// no need for question marks at the start and end
fn trim_wildcard(s: &str) -> &str {
    s.trim_matches('?')
}

fn construct_instruction(instruction: &str, barcode: &str) -> Option<String> {
    let mut result_instruction = String::from(instruction).chars().collect::<Vec<char>>();

    let is_valid = (0..result_instruction.len())
        .cycle()
        .zip(barcode.chars())
        .all(|(instruction_code_idx, p2)| {
            // same character no need to check
            if result_instruction[instruction_code_idx] == p2 {
                return true;
            }

            // if p2 is wildcard, can just move forward
            if p2 == '?' {
                return true;
            }

            // if current instruction is still wildcard, make it clear by assigning p2 char
            // can still move forward ofc
            if result_instruction[instruction_code_idx] == '?' {
                result_instruction[instruction_code_idx] = p2;
                return true;
            }

            // otherwise, don't pass
            return false;
        });

    if is_valid {
        Some(result_instruction.iter().collect())
    } else {
        None
    }
}

fn fold_barcode(barcode: &str) -> usize {
    let barcode_trimmed = trim_wildcard(barcode);

    for instruction_len in 1..=(barcode_trimmed.len()) {
        // this can just be &str
        let instruction = &barcode_trimmed[0..instruction_len];
        let Some(real_instruction) = construct_instruction(instruction, barcode_trimmed) else {
            continue;
        };

        return real_instruction.len();
    }

    // unreachable unless barcode is a single character or repeats of "?????"
    return 1;
}

#[cfg(test)]
mod test_p1 {
    use crate::day4::fold_barcode;

    #[test]
    fn test1() {
        assert_eq!(fold_barcode("rgbrgbrgbr"), 3);
    }

    #[test]
    fn test2() {
        assert_eq!(fold_barcode("?rv"), 2);
    }

    #[test]
    fn test3() {
        assert_eq!(fold_barcode("o??v???y"), 5);
    }

    #[test]
    fn test4() {
        assert_eq!(fold_barcode("??bg?v??"), 4);
    }

    #[test]
    fn test5() {
        assert_eq!(fold_barcode("??b?????"), 1);
    }

    #[test]
    fn test6() {
        assert_eq!(fold_barcode("???"), 1);
    }
}

#[cfg(test)]
mod test_p2 {
    use crate::day4::fold_barcode;

    #[test]
    fn test1() {
        assert_eq!(
            fold_barcode("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }
}
