mod day1;
mod day10;
mod day11;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    let d1p1 = day1::part1(&read_file("input/day1.txt"));
    println!("Day 1 Part 1: {}", d1p1);
    let d1p2 = day1::part2(&read_file("input/day1.txt"));
    println!("Day 1 Part 2: {}", d1p2);
    let d2p1 = day2::part1(&read_file("input/day2.txt"));
    println!("Day 2 Part 1: {}", d2p1);
    let d2p2 = day2::part2(&read_file("input/day2.txt"));
    println!("Day 2 Part 2: {}", d2p2);
    let d3p1 = day3::part1(&read_file("input/day3.txt"));
    println!("Day 3 Part 1: {}", d3p1);
    let d3p2 = day3::part2(&read_file("input/day3.txt"));
    println!("Day 3 Part 2: {}", d3p2);
    let d4p1 = day4::part1(&read_file("input/day4.txt"));
    println!("Day 4 Part 1: {}", d4p1);
    let d4p2 = day4::part2(&read_file("input/day4.txt"));
    println!("Day 4 Part 2: {}", d4p2);
    let d5p1 = day5::part1(&read_file("input/day5.txt"));
    println!("Day 5 Part 1: {}", d5p1);
    let d5p2 = day5::part2(&read_file("input/day5.txt"));
    println!("Day 5 Part 2: {}", d5p2);
    let d6p1 = day6::part1(&read_file("input/day6.txt"));
    println!("Day 6 Part 1: {}", d6p1);
    // let d6p2 = day6::part2(
    //     &read_file("input/day6.txt"),
    //     (47, 30),
    //     (29, 59),
    //     (56, 35),
    //     2026,
    // );
    // println!("Day 6 Part 2: {},{}", d6p2.0, d6p2.1);
    let d7p1 = day7::part1(&read_file("input/day7.txt"));
    println!("Day 7 Part 1: {},{}", d7p1.0, d7p1.1);
    // TODO need matrix solver here
    // let d7p2 = day7::part2(&read_file("input/day7.txt"));
    // println!("Day 7 Part 2: {},{}", d7p2.0, d7p2.1);
    let d8p1 = day8::part1(&read_file("input/day8.txt"));
    println!("Day 8 Part 1: {}", d8p1);
    // let d8p2 = day8::part2(&read_file("input/day8.txt"));
    // println!("Day 8 Part 2: {}", d8p2);
    let d9p1 = day9::part1(&read_file("input/day9.txt"));
    println!("Day 9 Part 1: {}", d9p1);
    // let d9p2 = day9::part2(&read_file("input/day9.txt"));
    // println!("Day 9 Part 2: {}", d9p2);
    let d10p1 = day10::part1(&read_file("input/day10.txt"));
    println!("Day 10 Part 1: {}", d10p1);
    let d11p1 = day11::part1(&read_file("input/day11.txt"));
    println!("Day 11 Part 1: {}", d11p1);
}

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read file")
}
