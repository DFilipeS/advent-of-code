//! Advent of Code 2015, day 3: Perfectly Spherical Houses in a Vacuum

use std::collections::HashSet;

use nom::{
    IResult, Parser, branch::alt, character::complete::char, combinator::value, multi::many1,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Move {
    Up,
    Down,
    Left,
    Right,
}

type Position = (i32, i32);

/// # Examples
///
/// ```
/// # use day_03::run_directions;
/// assert_eq!(run_directions(">", 1), 2);
/// assert_eq!(run_directions("^>v<", 1), 4);
/// assert_eq!(run_directions("^v^v^v^v^v", 1), 2);
/// assert_eq!(run_directions("^v", 2), 3);
/// assert_eq!(run_directions("^>v<", 2), 3);
/// assert_eq!(run_directions("^v^v^v^v^v", 2), 11);
/// ```
pub fn run_directions(input: &str, walkers: usize) -> usize {
    let (_, moves) = parse_input(input).expect("valid input");
    let mut positions = vec![(0, 0); walkers];
    let mut seen = HashSet::from([(0, 0)]);
    for (i, m) in moves.into_iter().enumerate() {
        let pos = &mut positions[i % walkers];
        *pos = m.apply(*pos);
        seen.insert(*pos);
    }
    seen.len()
}

impl Move {
    fn apply(self, (x, y): Position) -> Position {
        match self {
            Move::Up => (x, y + 1),
            Move::Down => (x, y - 1),
            Move::Left => (x - 1, y),
            Move::Right => (x + 1, y),
        }
    }
}

fn parse_input(input: &str) -> IResult<&str, Vec<Move>> {
    many1(parse_move).parse(input)
}

fn parse_move(input: &str) -> IResult<&str, Move> {
    alt((
        value(Move::Up, char('^')),
        value(Move::Down, char('v')),
        value(Move::Left, char('<')),
        value(Move::Right, char('>')),
    ))
    .parse(input)
}
