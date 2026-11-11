//! Advent of Code 2015, day 1: Not Quite Lisp.

/// # Examples
///
/// ```
/// # use day_01::compute_floor;
/// assert_eq!(compute_floor("(())"), 0);
/// assert_eq!(compute_floor(")))"), -3);
/// ```
pub fn compute_floor(input: &str) -> i32 {
    input.trim().chars().map(delta).sum()
}

/// # Examples
///
/// ```
/// # use day_01::find_basement_position;
/// assert_eq!(find_basement_position(")"), Some(1));
/// assert_eq!(find_basement_position("(("), None);
/// ```
pub fn find_basement_position(input: &str) -> Option<usize> {
    input
        .trim()
        .chars()
        .map(delta)
        .scan(0, |floor, d| {
            *floor += d;
            Some(*floor)
        })
        .position(|floor| floor < 0)
        .map(|i| i + 1)
}

fn delta(c: char) -> i32 {
    match c {
        '(' => 1,
        ')' => -1,
        other => panic!("unknown character: {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    #[should_panic(expected = "unknown character: 'x'")]
    fn delta_panics_on_unknown_character() {
        delta('x');
    }

    #[rstest]
    #[case("(())", 0)]
    #[case("()()", 0)]
    #[case("(((", 3)]
    #[case("(()(()(", 3)]
    #[case("())", -1)]
    #[case("))(", -1)]
    #[case(")))", -3)]
    #[case(")())())", -3)]
    #[case("))(((((", 3)]
    fn compute_floor_with_examples(#[case] input: &str, #[case] expected: i32) {
        let result = compute_floor(input);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(")", Some(1))]
    #[case("()())", Some(5))]
    #[case("((", None)]
    fn find_basement_position_with_examples(#[case] input: &str, #[case] expected: Option<usize>) {
        let result = find_basement_position(input);
        assert_eq!(result, expected);
    }
}
