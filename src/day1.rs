use std::collections::HashMap;

type Value = usize;
type Count = usize;

struct List {
    pub values: HashMap<Value, Count>,
}

impl List {
    fn parse(input: &str) -> Self {
        let mut values = HashMap::new();
        for line in input.lines() {
            let value = line.parse::<Value>().unwrap();
            *values.entry(value).or_insert(0) += 1;
        }
        Self { values }
    }
}

pub fn part1(input: &str) -> usize {
    let list = List::parse(input);
    let mut vec = list.values.iter().collect::<Vec<_>>();
    let mut mult = 1;
    vec.sort_by_key(|(_v, c)| *c);
    for (v, _c) in vec.iter().rev().take(3) {
        mult *= *v;
    }
    mult
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part1(input), 186276);
    }
}
