//! Advent of Code 2015, day 2: I Was Told There Would Be No Math

use nom::{
    IResult, Parser,
    character::complete::{char, digit1, line_ending},
    combinator::map_res,
    multi::separated_list1,
};

/// # Examples
///
/// ```
/// # use day_02::calculate_total;
/// # use day_02::calculate_wrapping_paper_area;
/// # use day_02::calculate_ribbon;
/// assert_eq!(calculate_total("2x3x4\n1x1x10", calculate_wrapping_paper_area), 101);
/// assert_eq!(calculate_total("2x3x4\n1x1x10", calculate_ribbon), 48);
/// ```
pub fn calculate_total<F>(input: &str, f: F) -> usize
where
    F: Fn((usize, usize, usize)) -> usize,
{
    let (_, items) = parse_input(input).unwrap();
    items.into_iter().map(f).sum()
}

/// # Examples
///
/// ```
/// # use day_02::calculate_wrapping_paper_area;
/// assert_eq!(calculate_wrapping_paper_area((2, 3, 4)), 58);
/// assert_eq!(calculate_wrapping_paper_area((1, 1, 10)), 43);
/// ```
pub fn calculate_wrapping_paper_area((length, width, height): (usize, usize, usize)) -> usize {
    let side_1 = length * width;
    let side_2 = width * height;
    let side_3 = height * length;
    let slack = side_1.min(side_2).min(side_3);

    2 * side_1 + 2 * side_2 + 2 * side_3 + slack
}

/// # Examples
///
/// ```
/// # use day_02::calculate_ribbon;
/// assert_eq!(calculate_ribbon((2, 3, 4)), 34);
/// assert_eq!(calculate_ribbon((1, 1, 10)), 14);
/// ```
pub fn calculate_ribbon((length, width, height): (usize, usize, usize)) -> usize {
    let side_1 = 2 * length + 2 * width;
    let side_2 = 2 * width + 2 * height;
    let side_3 = 2 * height + 2 * length;
    let ribbon = side_1.min(side_2).min(side_3);

    ribbon + length * width * height
}

fn parse_input(input: &str) -> IResult<&str, Vec<(usize, usize, usize)>> {
    separated_list1(line_ending, dimensions).parse(input)
}

fn dimensions(input: &str) -> IResult<&str, (usize, usize, usize)> {
    (number, char('x'), number, char('x'), number)
        .map(|(l, _, w, _, h)| (l, w, h))
        .parse(input)
}

fn number(input: &str) -> IResult<&str, usize> {
    map_res(digit1, |s: &str| s.parse::<usize>()).parse(input)
}
