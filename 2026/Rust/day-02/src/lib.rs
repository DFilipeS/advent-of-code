//! Advent of Code 2026, day 2: Fulminating Farmland

/// # Examples
///
/// ```
/// # use day_02::total_distance;
/// assert_eq!(total_distance("roygbv"), 11);
/// assert_eq!(total_distance("vbgyor"), 30);
/// assert_eq!(total_distance("vvvvvv"), 35);
/// ```
pub fn total_distance(input: &str) -> i32 {
    let mut current = 'r';
    let mut distance = 0;
    for c in input.chars() {
        if c == current {
            distance += 6;
            continue;
        }

        distance += (location_value(c) - location_value(current)).rem_euclid(6);
        current = c;
    }

    distance
}

/// # Examples
///
/// ```
/// # use day_02::max_distance;
/// assert_eq!(max_distance("rybryb"), 32);
/// assert_eq!(max_distance("vrvbvg"), 33);
/// assert_eq!(max_distance("groovyyoyo"), 55);
/// assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
/// ```
pub fn max_distance(input: &str) -> i32 {
    let mut places: Vec<char> = input.chars().collect();
    places.sort_by_key(|&c| std::cmp::Reverse(location_value(c)));
    let rearranged: String = places.iter().cloned().collect();

    total_distance(&rearranged)
}

fn location_value(c: char) -> i32 {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid location"),
    }
}
