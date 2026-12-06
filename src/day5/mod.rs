// [9] [bksp] [oct] [1->9] [4] [/3] [*7] [*9] [0->7]

use std::{collections::HashSet, sync::LazyLock};

use crate::{Solution, utils::text_to_lines};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Num(Number),
    Swap { from: Number, to: Number },
    Mul(Number),
    Div(Number),
    Bksp,
    Oct,
}

type Number = usize;

trait ButtonPress {
    fn press(self, button: Button) -> Self;
}

impl ButtonPress for Number {
    fn press(self, button: Button) -> Self {
        match button {
            Button::Num(x) => self * 10 + x,
            Button::Bksp => self / 10,
            Button::Oct => to_octal(self),
            Button::Swap { from, to } => swap_number(self, from, to),
            Button::Mul(x) => self * x,
            Button::Div(x) => self / x,
        }
    }
}

fn swap_number(n: Number, from: Number, to: Number) -> Number {
    let s = n.to_string();

    s.replace(&from.to_string(), &to.to_string())
        .parse::<Number>()
        .expect("should just work")
}

fn to_octal(mut n: Number) -> Number {
    let mut res = 0;
    let mut count = 0;

    while n > 0 {
        let x = n % 8;
        let x = x * (10 as usize).pow(count); // use it as base 10
        res += x;

        n >>= 3;
        count += 1;
    }

    return res;
}

static DATA_BUTTONS: LazyLock<Vec<Button>> = LazyLock::new(|| {
    const DATA: &str = include_str!("data.txt");
    let lines = text_to_lines(DATA);
    let l0 = lines[0];

    let (_, buttons) = line_to_buttons(l0).expect("should read just fine");

    buttons
});

use nom::{
    IResult as _IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{space0, u32},
    combinator::{all_consuming, map},
    multi::many0,
    sequence::{delimited, preceded, separated_pair, terminated},
};

type IResult<'a, T> = _IResult<&'a str, T>;

fn line_to_buttons(i: &str) -> IResult<'_, Vec<Button>> {
    all_consuming(many0(terminated(parse_block, space0))).parse(i)
}

fn parse_block(i: &str) -> IResult<'_, Button> {
    delimited(tag("["), parse_button, tag("]")).parse(i)
}

// does not include brackets [ ]
fn parse_button(i: &str) -> IResult<'_, Button> {
    alt((
        map(tag("bksp"), |_| Button::Bksp),
        map(tag("oct"), |_| Button::Oct),
        map(separated_pair(u32, tag("->"), u32), |(from, to)| {
            Button::Swap {
                from: from as Number,
                to: to as Number,
            }
        }),
        map(preceded(tag("*"), u32), |x| Button::Mul(x as Number)),
        map(preceded(tag("/"), u32), |x| Button::Div(x as Number)),
        map(u32, |res| Button::Num(res as Number)),
    ))
    .parse(i)
}

pub struct Part1;
type Part1Type = Number;

impl Solution<Part1Type> for Part1 {
    fn solve() -> Part1Type {
        let res = press_n_buttons(&DATA_BUTTONS, 3);

        res as Part1Type
    }
}

pub struct Part2;
type Part2Type = Number;

impl Solution<Part2Type> for Part2 {
    fn solve() -> Part2Type {
        let res = press_inifinitely(&DATA_BUTTONS);

        res as Part2Type
    }
}

fn _press_n_button(
    button_list: &[Button],
    current_combo: Number,
    result: &mut HashSet<Number>, // exclusive
    left: usize,
) {
    if left == 0 {
        return;
    }

    for button in button_list {
        let current_combo = current_combo.press(*button);

        // no need for early exit
        // if result.contains(&current_combo) {
        //     continue;
        // }

        result.insert(current_combo);

        _press_n_button(button_list, current_combo, result, left - 1);
    }
}

fn press_n_buttons(button_list: &[Button], level: usize) -> Number {
    let mut result = HashSet::<Number>::new();

    _press_n_button(button_list, 0, &mut result, level);

    return result.iter().sum();
}

fn _press_infinitely(
    button_list: &[Button],
    current_combo: Number,
    result: &mut HashSet<Number>, // exclusive
) {
    for button in button_list {
        // all subsequent combos use same current "progress"
        let current_combo = current_combo.press(*button);

        if current_combo > 9999 {
            continue;
        }

        if result.contains(&current_combo) {
            continue;
        }

        result.insert(current_combo);

        _press_infinitely(button_list, current_combo, result);
    }
}

fn press_inifinitely(button_list: &[Button]) -> Number {
    let mut result = HashSet::<Number>::new();

    _press_infinitely(button_list, 0, &mut result);

    return result.iter().sum();
}

#[cfg(test)]
mod test {
    use crate::day5::{Button, line_to_buttons, to_octal};

    #[test]
    fn test_octal() {
        assert_eq!(to_octal(123), 173);
    }

    #[test]
    fn test_octal2() {
        assert_eq!(to_octal(12345), 30071);
    }

    #[test]
    fn deserializer() {
        let i = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let (_, buttons) = line_to_buttons(i).unwrap();

        let buttons_gt = vec![
            Button::Num(9),
            Button::Mul(9),
            Button::Div(2),
            Button::Swap { from: 1, to: 9 },
            Button::Oct,
            Button::Bksp,
        ];

        assert_eq!(buttons_gt, buttons);
    }
}

#[cfg(test)]
mod test_p1 {
    use crate::day5::{line_to_buttons, press_n_buttons};

    #[test]
    fn test1() {
        let i = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let (_, buttons) = line_to_buttons(i).unwrap();

        assert_eq!(press_n_buttons(&buttons, 3), 4268);
    }
}

#[cfg(test)]
mod test_p2 {
    use crate::day5::{Button, press_inifinitely};

    #[test]
    fn test1() {
        let buttons = &[
            Button::Num(9),
            Button::Mul(9),
            Button::Div(2),
            Button::Swap { from: 1, to: 9 },
            Button::Oct,
            Button::Bksp,
        ];

        assert_eq!(press_inifinitely(buttons), 35332647);
    }
}
