struct Operation {
    op: Box<dyn Fn(isize) -> isize>,
    cond: Option<Box<dyn Fn(isize) -> bool>>,
}

impl Operation {
    fn parse(input: &str) -> Vec<Self> {
        let mut operations = Vec::new();
        for line in input.lines() {
            let line = line.strip_prefix("acc = ").unwrap();
            let mut split = line.split(" if ");
            let op = split.next().unwrap();
            let mut op = op.split_whitespace();
            let lhs = op.next().unwrap().parse::<isize>().ok();
            let plus = op.next().unwrap().contains('+');
            let rhs = op.next().unwrap().parse::<isize>().ok();
            let op = move |acc| -> isize {
                match (lhs, rhs) {
                    (Some(lhs), None) => {
                        if plus {
                            lhs + acc
                        } else {
                            lhs - acc
                        }
                    }
                    (None, Some(rhs)) => {
                        if plus {
                            acc + rhs
                        } else {
                            acc - rhs
                        }
                    }
                    _ => panic!(),
                }
            };
            let cond: Option<Box<dyn Fn(isize) -> bool>> = if let Some(cond) = split.next() {
                let cond = cond.strip_prefix("acc ").unwrap();
                let bigger = cond.contains('>');
                let value: isize = cond.split_whitespace().nth(1).unwrap().parse().unwrap();
                let cond =
                    move |acc: isize| -> bool { if bigger { acc > value } else { acc < value } };
                Some(Box::new(cond))
            } else {
                None
            };
            operations.push(Self {
                op: Box::new(op),
                cond,
            });
        }
        operations
    }

    fn apply(&self, acc: isize) -> isize {
        if let Some(cond) = &self.cond
            && !cond(acc)
        {
            return acc;
        }
        (self.op)(acc)
    }
}

pub fn part1(input: &str) -> isize {
    let operations = Operation::parse(input);
    let mut acc = 2026;
    for op in operations {
        acc = op.apply(acc);
    }
    acc
}

pub fn part2(input: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 40);
    }
}
