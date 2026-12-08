#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const ALL: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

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
        Self::find_shortest(Vec::new(), self.list.as_ref())
    }

    fn find_shortest(instructions: Vec<Color>, remaining: &[Option<Color>]) -> usize {
        let next_color = || {
            let first = remaining.first().unwrap();
            match *first {
                Some(c) => {
                    let mut instructions = instructions.clone();
                    instructions.push(c);
                    Self::find_shortest(instructions.clone(), &remaining[1..])
                }
                None => {
                    let mut min = usize::MAX;
                    let mut color = None;
                    for c in Color::ALL {
                        let mut instructions = instructions.clone();
                        instructions.push(c);
                        let new = Self::find_shortest(instructions, &remaining[1..]);
                        if new < min {
                            min = new;
                            color = Some(c);
                        }
                    }
                    let mut instructions = instructions.clone();
                    instructions.push(color.unwrap());
                    Self::find_shortest(instructions, &remaining[1..])
                }
            }
        };
        if instructions.is_empty() {
            return next_color();
        }
        if remaining.is_empty() {
            return instructions.len();
        }
        if Self::is_pattern(&instructions, remaining) {
            return instructions.len();
        }
        next_color()
    }

    fn is_pattern(instructions: &[Color], remaining: &[Option<Color>]) -> bool {
        let len = instructions.len();
        for chunk in remaining.chunks(len) {
            for (i, c) in instructions.iter().zip(chunk) {
                if let Some(other) = c
                    && other != i
                {
                    return false;
                }
            }
        }
        true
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
