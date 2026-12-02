use std::fmt::Debug;

#[derive(Clone, Copy)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Instruction {
    fn index(self) -> usize {
        self as usize
    }

    fn sort_key(self) -> usize {
        match self {
            Instruction::Red => 0,
            Instruction::Violet => 1,
            Instruction::Blue => 2,
            Instruction::Green => 3,
            Instruction::Yellow => 4,
            Instruction::Orange => 5,
        }
    }
}

impl From<char> for Instruction {
    fn from(c: char) -> Self {
        match c {
            'r' => Instruction::Red,
            'o' => Instruction::Orange,
            'y' => Instruction::Yellow,
            'g' => Instruction::Green,
            'b' => Instruction::Blue,
            'v' => Instruction::Violet,
            _ => panic!("Invalid instruction character"),
        }
    }
}

impl Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Instruction::Red => "r",
            Instruction::Orange => "o",
            Instruction::Yellow => "y",
            Instruction::Green => "g",
            Instruction::Blue => "b",
            Instruction::Violet => "v",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug)]
struct Instructions {
    instructions: Vec<Instruction>,
}

impl Instructions {
    fn parse(input: &str) -> Self {
        let instructions = input.chars().map(Instruction::from).collect();
        Self { instructions }
    }

    fn sort(&mut self) {
        self.instructions.sort_by_key(|instr| instr.sort_key());
    }
}

struct Path {
    position: Instruction,
}

impl Path {
    fn new() -> Self {
        Self {
            position: Instruction::Red,
        }
    }

    fn walk(&mut self, instruction: Instruction) -> usize {
        let start = self.position.index() as isize;
        let end = instruction.index() as isize;
        self.position = instruction;
        match end - start {
            0 => 6,
            n if n > 0 => n as usize,
            n => (n + 6) as usize,
        }
    }
}

pub fn part1(input: &str) -> usize {
    let instructions = Instructions::parse(input);
    let mut path = Path::new();
    let mut sum = 0;
    for instruction in instructions.instructions {
        sum += path.walk(instruction);
    }
    sum
}

pub fn part2(input: &str) -> usize {
    let mut instructions = Instructions::parse(input);
    instructions.sort();
    let mut path = Path::new();
    let mut sum = 0;
    for instruction in instructions.instructions {
        sum += path.walk(instruction);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
