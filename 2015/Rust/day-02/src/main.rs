fn main() {
    let input = include_str!("../inputs/input.txt");
    println!(
        "Part 1: {}",
        day_02::calculate_total(input, day_02::calculate_wrapping_paper_area)
    );
    println!(
        "Part 2: {}",
        day_02::calculate_total(input, day_02::calculate_ribbon)
    );
}
