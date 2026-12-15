use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy)]
enum Tile {
    Crystal,
    Path,
}

type Position = (usize, usize);

#[derive(Clone, Copy)]
enum Instruction {
    Up,
    Left,
    Down,
    Right,
}

type Map = Vec<Vec<Tile>>;

struct Region {
    robots: Vec<Position>,
    shelters: HashSet<Position>,
    map: Map,
}

impl Region {
    fn parse(input: &str) -> Vec<Self> {
        let mut regions = Vec::new();
        for map_str in input.split("\n\n") {
            let mut robots = Vec::new();
            let mut shelters = HashSet::new();
            let mut map = Vec::new();
            for (r, row_str) in map_str.lines().enumerate() {
                let mut row = Vec::new();
                for (c, tile) in row_str.chars().enumerate() {
                    match tile {
                        '#' => row.push(Tile::Crystal),
                        '.' => row.push(Tile::Path),
                        '@' => {
                            row.push(Tile::Path);
                            robots.push((r, c));
                        }
                        'S' => {
                            row.push(Tile::Path);
                            shelters.insert((r, c));
                        }
                        _ => panic!(),
                    }
                }
                map.push(row);
            }
            regions.push(Self {
                robots,
                shelters,
                map,
            });
        }
        regions
    }

    fn instructions(self) -> Vec<Vec<Instruction>> {
        let mut all_instructions = Vec::new();
        for robot in self.robots {
            let (_, instructions) = Self::shortest_path(&self.map, robot, &self.shelters).unwrap();
            // TODO could remove found shelter
            all_instructions.push(instructions);
        }
        all_instructions
    }

    fn shortest_path(
        map: &Map,
        start: Position,
        shelters: &HashSet<Position>,
    ) -> Option<(Position, Vec<Instruction>)> {
        let mut queue = VecDeque::from([start]);
        let mut parents: HashMap<Position, (Position, Instruction)> = HashMap::new();
        while let Some(pos) = queue.pop_front() {
            if shelters.contains(&pos) {
                return Some((pos, Self::rebuild_path(parents, start, pos)));
            }
            for dir in [
                Instruction::Up,
                Instruction::Left,
                Instruction::Down,
                Instruction::Right,
            ] {
                let Some(next) = Self::step(map, pos, dir) else {
                    continue;
                };
                if next == start
                    || parents.contains_key(&next)
                    || matches!(map[next.0][next.1], Tile::Crystal)
                {
                    continue;
                }
                parents.insert(next, (pos, dir));
                queue.push_back(next);
            }
        }
        None
    }

    fn rebuild_path(
        mut parents: HashMap<Position, (Position, Instruction)>,
        start: Position,
        end: Position,
    ) -> Vec<Instruction> {
        let mut path = Vec::new();
        let mut current = end;
        while current != start {
            let (prev, dir) = parents.remove(&current).unwrap();
            path.push(dir);
            current = prev;
        }
        path.reverse();
        path
    }

    fn step(map: &Map, (row, col): Position, dir: Instruction) -> Option<Position> {
        let next = match dir {
            Instruction::Up => (row.checked_sub(1)?, col),
            Instruction::Down => (row + 1, col),
            Instruction::Left => (row, col.checked_sub(1)?),
            Instruction::Right => (row, col + 1),
        };
        map.get(next.0)?.get(next.1).map(|_| next)
    }
}

pub fn part1(input: &str) -> usize {
    let maps = Region::parse(input);
    let mut mult = 1;
    for map in maps {
        let mut sum = 0;
        for instruction in map.instructions() {
            sum += instruction.len();
        }
        mult *= sum;
    }
    mult
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(part1(input), 48384);
    }
}
