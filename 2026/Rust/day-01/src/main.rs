fn main() {
    let input = include_str!("../inputs/input.txt");
    println!("Part 1: {}", day_01::calculate_most_common(input));
    println!("Part 2: {}", day_01::calculate_least_common(input));
}
