fn main() {
    let input = include_str!("../inputs/input.txt");
    println!("Part 1: {}", day_01::compute_floor(input));
    println!("Part 2: {:?}", day_01::find_basement_position(input));
}
