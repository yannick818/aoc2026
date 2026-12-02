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

    fn multiply(&self, top: bool) -> usize {
        let mut vec = self.values.iter().collect::<Vec<_>>();
        let mut mult = 1;
        vec.sort_by_key(|(_v, c)| *c);
        let iter: Vec<_> = if top {
            vec.iter().rev().take(3).collect()
        } else {
            vec.iter().take(3).collect()
        };
        for (v, _c) in iter {
            mult *= *v;
        }
        mult
    }
}

pub fn part1(input: &str) -> usize {
    List::parse(input).multiply(true)
}

pub fn part2(input: &str) -> usize {
    List::parse(input).multiply(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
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

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 193050);
    }
}
