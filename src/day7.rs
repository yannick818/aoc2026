use std::collections::{HashMap, VecDeque};

type Point = (isize, isize);
type Id = String;
type Instructions = HashMap<Id, Vec<Instruction>>;
type Positions = HashMap<Id, Point>;

#[derive(Clone)]
enum Instruction {
    /// X = A + D
    Rel(Id, Point),
    /// A = X - D
    RevRel(Id, Point),
    /// X = (A + B)/2
    Between(Id, Id),
    /// A = 2X - B
    /// B = 2X - A
    /// First Arg is X
    RevBetween(Id, Id),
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
            instructions
                .entry(id.to_string())
                .or_default()
                .push(Instruction::Between(a.to_string(), b.to_string()));
            instructions
                .entry(a.to_string())
                .or_default()
                .push(Instruction::RevBetween(id.to_string(), b.to_string()));
            instructions
                .entry(b.to_string())
                .or_default()
                .push(Instruction::RevBetween(id.to_string(), a.to_string()));
        } else {
            let (point, from) = pos.split_once(" from ").unwrap();
            let (x, y) = point.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            instructions
                .entry(id.to_string())
                .or_default()
                .push(Instruction::Rel(from.to_string(), (x, y)));
            instructions
                .entry(from.to_string())
                .or_default()
                .push(Instruction::RevRel(id.to_string(), (x, y)));
        }
    }
    (instructions, positions)
}

pub fn part1(input: &str) -> Point {
    let (instructions, mut positions) = parse(input);
    find("SHOVEL", &instructions, &mut positions)
}

fn find(target: &str, instructions: &Instructions, positions: &mut Positions) -> Point {
    let find_instruction = |id: &Id| -> &[Instruction] { instructions.get(id).unwrap() };
    let target = target.to_string();
    let target_pos = find_instruction(&target);
    let mut queue = VecDeque::new();
    queue.push_back((target.clone(), target_pos));
    'q: while let Some((id, inst_list)) = queue.pop_front() {
        dbg!(queue.len(), positions.len());
        use Instruction::*;
        for inst in inst_list {
            if positions.contains_key(&target) {
                break 'q;
            }
            // already found
            if positions.contains_key(&id) {
                continue 'q;
            }
            match inst {
                Rel(from, delta) => {
                    if let Some(pos) = positions.get(from) {
                        let new_pos = (pos.0 + delta.0, pos.1 + delta.1);
                        positions.insert(id.clone(), new_pos);
                    } else {
                        // find from first
                        queue.push_back((from.clone(), find_instruction(from)));
                        queue.push_back((id.clone(), inst_list));
                    }
                }
                RevRel(x, delta) => {
                    if let Some(pos) = positions.get(x) {
                        let new_pos = (pos.0 - delta.0, pos.1 - pos.0);
                        positions.insert(id.clone(), new_pos);
                    } else {
                        queue.push_back((x.clone(), find_instruction(x)));
                        queue.push_back((id.clone(), inst_list));
                    }
                }
                Between(a, b) => {
                    let pos_a = positions.get(a);
                    let pos_b = positions.get(b);
                    if let Some(pos_a) = pos_a
                        && let Some(pos_b) = pos_b
                    {
                        let new_pos = ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2);
                        positions.insert(id.clone(), new_pos);
                    } else {
                        // find others first
                        if pos_a.is_none() {
                            queue.push_back((a.clone(), find_instruction(a)));
                        }
                        if pos_b.is_none() {
                            queue.push_back((b.clone(), find_instruction(b)));
                        }
                        queue.push_back((id.clone(), inst_list));
                    }
                }
                RevBetween(x, b) => {
                    let pos_x = positions.get(x);
                    let pos_b = positions.get(b);
                    if let Some(pos_x) = pos_x
                        && let Some(pos_b) = pos_b
                    {
                        let new_pos = ((2 * pos_x.0 - pos_b.0), (2 * pos_x.1 - pos_b.1));
                        positions.insert(id.clone(), new_pos);
                    } else {
                        // find others first
                        if pos_x.is_none() {
                            queue.push_back((x.clone(), find_instruction(x)));
                        }
                        if pos_b.is_none() {
                            queue.push_back((b.clone(), find_instruction(b)));
                        }
                        queue.push_back((id.clone(), inst_list));
                    }
                }
            }
        }
    }
    *positions.get(&target).unwrap()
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
