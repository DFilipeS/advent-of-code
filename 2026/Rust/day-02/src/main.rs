fn main() {
    let input = include_str!("../inputs/input.txt");
    println!("Part 1: {}", day_02::total_distance(input));
    println!("Part 2: {}", day_02::max_distance(input));
}
