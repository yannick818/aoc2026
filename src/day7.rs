use std::collections::{HashMap, VecDeque};

type Point = (isize, isize);
type Id = String;
type Instructions = HashMap<Id, Instruction>;
type Positions = HashMap<Id, Point>;

#[derive(Clone)]
enum Instruction {
    Rel(Id, Point),
    Between(Id, Id),
}

fn parse(input: &str) -> (Instructions, Positions) {
    let mut instructions = Instructions::new();
    let mut positions = Positions::new();
    for line in input.lines() {
        let (id, pos) = line.split_once(" is ").unwrap();
        if let Some(point) = pos.strip_prefix("at ") {
            let (x, y) = point.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            positions.insert(id.to_string(), (x, y));
        } else if let Some(ids) = pos.strip_prefix("between ") {
            let (a, b) = ids.split_once(" and ").unwrap();
            instructions.insert(
                id.to_string(),
                Instruction::Between(a.to_string(), b.to_string()),
            );
        } else {
            let (point, from) = pos.split_once(" from ").unwrap();
            let (x, y) = point.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            instructions.insert(id.to_string(), Instruction::Rel(from.to_string(), (x, y)));
        }
    }
    (instructions, positions)
}

pub fn part1(input: &str) -> Point {
    let (instructions, mut positions) = parse(input);
    find("SHOVEL", &instructions, &mut positions)
}

fn find(target: &str, instructions: &Instructions, positions: &mut Positions) -> Point {
    let find_instruction = |id: &Id| -> (Id, Instruction) {
        if let Some(i) = instructions.get(id) {
            return (id.clone(), i.clone());
        }
        for instruction in instructions.iter() {
            if let Instruction::Between(a, b) = instruction.1 {
                if *a == *id {
                    todo!()
                }
                return a == *id || b == *id;
            }
        }
        // TODO maybe also from instruction
        todo!()
    };
    let target_pos = instructions.get(target).unwrap();
    let mut queue = VecDeque::new();
    queue.push_back((target.to_string(), target_pos));
    while let Some((id, pos)) = queue.pop_front() {
        use Instruction::*;
        // already found
        if positions.contains_key(&id) {
            continue;
        }
        match pos {
            Rel(from, delta) => {
                if let Some(pos) = positions.get(from) {
                    let new_pos = (pos.0 + delta.0, pos.1 + delta.1);
                    positions.insert(id, new_pos);
                } else {
                    // find from first
                    queue.push_back((from.clone(), instructions.get(from).unwrap()));
                    queue.push_back((id, pos));
                }
            }
            Between(a, b) => {
                let pos_a = positions.get(a);
                let pos_b = positions.get(b);
                if let Some(pos_a) = pos_a
                    && let Some(pos_b) = pos_b
                {
                    let new_pos = ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2);
                    positions.insert(id, new_pos);
                } else {
                    // find others first
                    if pos_a.is_none() {
                        queue.push_back((a.clone(), instructions.get(a).unwrap()));
                    }
                    if pos_b.is_none() {
                        queue.push_back((b.clone(), instructions.get(b).unwrap()));
                    }
                    queue.push_back((id, pos));
                }
            }
        }
    }
    *positions.get(target).unwrap()
}

pub fn part2(input: &str) -> Point {
    let (instructions, mut positions) = parse(input);
    // X is between something
    find("X", &instructions, &mut positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(part1(input), (10185, 13797));
    }
}
