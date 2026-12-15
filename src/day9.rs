use std::fmt::{Debug, Write};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    TopRight,
    TopLeft,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        use Tile::*;
        match value {
            '#' => Obstruction,
            '.' => Damaged,
            '|' => Vertical,
            '-' => Horizontal,
            'F' => BelowRight,
            'J' => TopLeft,
            'L' => TopRight,
            '7' => BelowLeft,
            _ => panic!(),
        }
    }
}

impl Tile {
    fn time(&self) -> usize {
        use Tile::*;
        match self {
            Obstruction => 0,
            Damaged => 0,
            Vertical => 2,
            Horizontal => 3,
            BelowRight => 5,
            BelowLeft => 7,
            TopRight => 11,
            TopLeft => 13,
        }
    }
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Tile::*;
        let c = match self {
            Obstruction => '#',
            Damaged => '.',
            Vertical => '|',
            Horizontal => '-',
            BelowRight => 'F',
            TopLeft => 'J',
            TopRight => 'L',
            BelowLeft => '7',
        };
        f.write_char(c)
    }
}

type Position = (usize, usize);

struct Grid {
    rows: Vec<Vec<Tile>>,
}

impl Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows.iter() {
            for tile in row {
                tile.fmt(f)?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

impl Grid {
    fn parse(input: &str) -> Self {
        let mut rows = Vec::new();
        for line in input.lines() {
            rows.push(line.chars().map(Tile::from).collect());
        }
        Self { rows }
    }

    fn at(&self, pos: Position) -> Tile {
        self.rows[pos.0][pos.1]
    }

    fn at_mut(&mut self, pos: Position) -> &mut Tile {
        &mut self.rows[pos.0][pos.1]
    }

    fn time(&self) -> usize {
        let mut sum = 0;
        for (r, row) in self.rows.iter().enumerate() {
            for (c, tile) in row.iter().enumerate() {
                let factor = 1 + r + c * 1000;
                sum += tile.time() * factor;
            }
        }
        sum
    }

    fn fill_obvious(&mut self) {
        let grid = self;
        let rows = grid.rows.len();
        let cols = grid.rows[0].len();
        use Connection::*;
        use Tile::*;
        loop {
            let mut changed = false;
            for row in 0..rows {
                for col in 0..cols {
                    let this = grid.at((row, col));
                    if this != Damaged {
                        continue;
                    }
                    let top = if row == 0 {
                        Blocked
                    } else {
                        let top_pos = grid.at((row - 1, col));
                        match top_pos {
                            Obstruction | Horizontal | TopLeft | TopRight => Blocked,
                            Damaged => Unknown,
                            Vertical | BelowLeft | BelowRight => Free,
                        }
                    };
                    let left = if col == 0 {
                        Blocked
                    } else {
                        let left_pos = grid.at((row, col - 1));
                        match left_pos {
                            Damaged => Unknown,
                            Obstruction | Vertical | TopLeft | BelowLeft => Blocked,
                            Horizontal | TopRight | BelowRight => Free,
                        }
                    };
                    let bottom = if row == rows - 1 {
                        Blocked
                    } else {
                        let bottom_pos = grid.at((row + 1, col));
                        match bottom_pos {
                            Damaged => Unknown,
                            Obstruction | Horizontal | BelowLeft | BelowRight => Blocked,
                            Vertical | TopLeft | TopRight => Free,
                        }
                    };
                    let right = if col == cols - 1 {
                        Blocked
                    } else {
                        let right_pos = grid.at((row, col + 1));
                        match right_pos {
                            Damaged => Unknown,
                            Obstruction | Vertical | TopRight | BelowRight => Blocked,
                            Horizontal | TopLeft | BelowLeft => Free,
                        }
                    };
                    //dbg!((row, col));
                    //dbg!(top, left, bottom, right);
                    let new = match (top, left, bottom, right) {
                        (Blocked, Blocked, _, _) => BelowRight,
                        (Blocked, _, Blocked, _) => Horizontal,
                        (Blocked, _, _, Blocked) => BelowLeft,
                        (_, Blocked, Blocked, _) => TopRight,
                        (_, Blocked, _, Blocked) => Vertical,
                        (_, _, Blocked, Blocked) => TopLeft,
                        (Free, Free, _, _) => TopLeft,
                        (Free, _, Free, _) => Vertical,
                        (Free, _, _, Free) => TopRight,
                        (_, Free, Free, _) => BelowLeft,
                        (_, Free, _, Free) => Horizontal,
                        (_, _, Free, Free) => BelowRight,
                        _ => Damaged,
                    };
                    if new == Damaged {
                        continue;
                    }
                    *grid.at_mut((row, col)) = new;
                    // TODO maybe update surroundings only to reduce time
                    changed = true;
                }
            }
            //println!("{:#?}", grid);
            if !changed {
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Connection {
    Blocked,
    Unknown,
    Free,
}

pub fn part1(input: &str) -> usize {
    let mut grid = Grid::parse(input);
    grid.fill_obvious();
    //println!("{:#?}", grid);
    grid.time()
}

pub fn part2(input: &str) -> usize {
    let mut grid = Grid::parse(input);
    grid.fill_obvious();
    todo!();
    println!("{:#?}", grid);
    grid.time()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const INPUT2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1() {
        let input = "F-7
|#|
L-J";
        assert_eq!(part1(input), 50104);
        assert_eq!(part1(INPUT1), 290521);
        assert_eq!(part1(INPUT2), 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT1), 662985);
        assert_eq!(part2(INPUT2), 2663193);
    }
}
