//! Advent of Code 2026, day 1: Dusty Shed

use std::collections::HashMap;

/// # Examples
///
/// ```
/// # use day_01::calculate_most_common;
/// let input = include_str!("../inputs/example.txt");
/// assert_eq!(calculate_most_common(input), 186276);
/// ```
pub fn calculate_most_common(input: &str) -> i32 {
    let mut ranking: Vec<(i32, usize)> = count(input).into_iter().collect();
    ranking.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));
    ranking.into_iter().take(3).map(|(k, _)| k).product()
}

/// # Examples
///
/// ```
/// # use day_01::calculate_least_common;
/// let input = include_str!("../inputs/example.txt");
/// assert_eq!(calculate_least_common(input), 193050);
/// ```
pub fn calculate_least_common(input: &str) -> i32 {
    let mut ranking: Vec<(i32, usize)> = count(input).into_iter().collect();
    ranking.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));
    ranking.into_iter().take(3).map(|(k, _)| k).product()
}

fn count(input: &str) -> HashMap<i32, usize> {
    let mut counters = HashMap::new();
    for line in input.lines() {
        let key: i32 = line.parse().expect("not a number");
        *counters.entry(key).or_default() += 1;
    }
    counters
}
