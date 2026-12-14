struct Parameter {
    seed: String,
    start: usize,
    len: usize,
}

impl Parameter {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let seed = lines[0].split_whitespace().nth(1).unwrap();
        let start = lines[1].split_whitespace().nth(2).unwrap();
        let len = lines[2].split_whitespace().nth(2).unwrap();
        Self {
            seed: seed.to_string(),
            start: start.parse().unwrap(),
            len: len.parse().unwrap(),
        }
    }
}

pub fn part1(input: &str) -> String {
    let parameter = Parameter::parse(input);
    let mut seed = parameter.seed.clone();
    for n in 1usize.. {
        if seed.len() > parameter.start + parameter.len {
            break;
        }
        let new: String = seed.chars().skip(n - 1).take(n).collect();
        let rev: String = new.chars().rev().collect();
        seed.push_str(&rev);
    }
    seed.chars()
        .skip(parameter.start - 1)
        .take(parameter.len)
        .collect()
}

pub fn part2(input: &str) -> String {
    let mut parameter = Parameter::parse(input);
    parameter.start += 100000000000000;
    let mut seed = parameter.seed.clone();
    seed.reserve(parameter.start);
    for n in 1usize.. {
        dbg!(n, seed.len());
        if seed.len() > parameter.start + parameter.len {
            break;
        }
        let new: String = seed.chars().skip(n - 1).take(n).collect();
        let rev: String = new.chars().rev().collect();
        seed.push_str(&rev);
    }
    seed.chars()
        .skip(parameter.start - 1)
        .take(parameter.len)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), "edebcaac");
    }
}
