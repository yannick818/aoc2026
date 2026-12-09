use std::collections::{HashMap, HashSet};

type Number = u8;

#[derive(Clone, Copy)]
enum Button {
    Add(char),
    Mult(Number),
    Div(Number),
    Replace { from: char, to: char },
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let inner = value.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        match inner {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            mult if mult.starts_with('*') => {
                let num = mult.strip_prefix('*').unwrap().parse().unwrap();
                Self::Mult(num)
            }
            div if div.starts_with('/') => {
                let num = div.strip_prefix('/').unwrap().parse().unwrap();
                Self::Div(num)
            }
            replace if replace.contains("->") => {
                let (from, to) = replace.split_once("->").unwrap();
                let from = from.parse().unwrap();
                let to = to.parse().unwrap();
                Self::Replace { from, to }
            }
            add => {
                let num = add.parse().unwrap();
                Self::Add(num)
            }
        }
    }
}

impl Button {
    fn parse_all(input: &str) -> Vec<Self> {
        input.split_whitespace().map(Button::from).collect()
    }
}

#[derive(Default)]
struct Microwave {
    number: usize,
}

impl Microwave {
    fn new(number: usize) -> Self {
        Self { number }
    }

    fn press(&mut self, button: Button) {
        use Button::*;
        let old = self.number;
        match button {
            Add(add) => {
                let mut str = self.number.to_string();
                str.push(add);
                self.number = str.parse().unwrap();
            }
            Mult(mult) => self.number *= mult as usize,
            Div(div) => self.number /= div as usize,
            Oct => {
                self.number = format!("{:o}", self.number).parse().unwrap();
            }
            Bksp => {
                let mut str = self.number.to_string();
                str.pop();
                self.number = str.parse().unwrap_or_default()
            }
            Replace { from, to } => {
                let str = self.number.to_string();
                let str = str.replace(from, &to.to_string());
                self.number = str.parse().unwrap();
            }
        }
        if self.number > 9999 {
            self.number = old;
        }
    }
}

pub fn part1(input: &str) -> usize {
    let mut results = HashSet::new();
    let buttons = Button::parse_all(input);
    let len = buttons.len() as isize;
    for i in -1..len {
        for j in -1..len {
            for k in -1..len {
                let mut microwave = Microwave::default();
                let mut press_button_at = |pos: isize| {
                    if !pos.is_negative() {
                        microwave.press(buttons[pos as usize]);
                    }
                };
                press_button_at(i);
                press_button_at(j);
                press_button_at(k);
                results.insert(microwave.number);
            }
        }
    }
    // dbg!(&results);
    results.iter().sum()
}

pub fn part2(input: &str) -> usize {
    let buttons = Button::parse_all(input);
    let mut results = HashMap::new();
    results.insert(0usize, false);
    while let Some(number) = results
        .iter()
        .find(|(_, walked)| !*walked)
        .map(|(number, _)| *number)
    {
        for button in buttons.iter() {
            let mut microwave = Microwave::new(number);
            microwave.press(*button);
            results.entry(microwave.number).or_insert(false);
        }
        *results.get_mut(&number).unwrap() = true;
    }
    results.keys().sum()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input), 35332647);
    }
}
