mod day1;

fn main() {
    let d1p1 = day1::part1(&read_file("input/day1.txt"));
    println!("Day 1 Part 1: {}", d1p1);
    let d1p2 = day1::part2(&read_file("input/day1.txt"));
    println!("Day 1 Part 2: {}", d1p2);
}

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read file")
}
