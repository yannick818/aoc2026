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

struct Instructions {
    instructions: Vec<Instruction>,
}

impl Instructions {
    fn parse(input: &str) -> Self {
        let instructions = input.chars().map(Instruction::from).collect();
        Self { instructions }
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
}
