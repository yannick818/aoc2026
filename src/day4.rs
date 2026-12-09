use std::fmt::Debug;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from(value: char) -> Option<Self> {
        match value {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            '?' => None,
            _ => panic!("Invalid color character"),
        }
    }
}

struct Barcode {
    list: Vec<Option<Color>>,
}

impl Barcode {
    fn parse(input: &str) -> Vec<Barcode> {
        let mut barcodes = Vec::new();
        for line in input.lines() {
            let barcode = Self {
                list: line.chars().map(Color::from).collect(),
            };
            barcodes.push(barcode);
        }
        barcodes
    }

    fn parse_one(input: &str) -> Self {
        let list = input
            .lines()
            .flat_map(str::chars)
            .map(Color::from)
            .collect();
        Self { list }
    }

    fn shortest_instruction(&self) -> usize {
        'outer: for i in 1..=self.list.len() {
            let mut instruction = vec![None; i];
            for chunk in self.list.chunks(i) {
                for (j, c) in chunk.iter().enumerate() {
                    match (&mut instruction[j], c) {
                        // everything matches
                        (_, None) => {}
                        // set instruction
                        (none @ None, Some(c)) => {
                            *none = Some(c);
                        }
                        // check if it matches
                        (Some(ins), Some(c)) => {
                            if *ins != c {
                                continue 'outer;
                            }
                        }
                    }
                }
            }
            return i;
        }
        dbg!(&self.list);
        unreachable!()
    }
}

pub fn part1(input: &str) -> usize {
    let barcodes = Barcode::parse(input);
    let mut sum = 0;
    for barcode in barcodes {
        sum += barcode.shortest_instruction();
    }
    sum
}

pub fn part2(input: &str) -> usize {
    let barcode = Barcode::parse_one(input);
    barcode.shortest_instruction()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "rgbrgbrgbr";
        assert_eq!(part1(input), 3);
        let input = "?rv";
        assert_eq!(part1(input), 2);
        let input = "o??v???y";
        assert_eq!(part1(input), 5);
        let input = "??bg?v??";
        assert_eq!(part1(input), 4);
        let input = "??b?????";
        assert_eq!(part1(input), 1);
        let input = "???";
        assert_eq!(part1(input), 1);
        let input = "?rv";
        assert_eq!(part1(input), 2);
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn test_part1_error() {
        let input = "y??vo";
        assert_eq!(part1(input), 5);
    }

    #[test]
    fn test_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(input), 16);
    }
}
