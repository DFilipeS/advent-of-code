fn main() {
    let input = include_str!("../inputs/input.txt");
    println!("Part 1: {}", day_03::run_directions(input, 1));
    println!("Part 2: {}", day_03::run_directions(input, 2));
}
