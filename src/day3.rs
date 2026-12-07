use std::collections::HashSet;

enum Tile {
    Tree,
    Ground,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Tree,
            '.' => Tile::Ground,
            _ => panic!("Invalid character for Tile"),
        }
    }
}

struct Map {
    /// `[row][column]`
    map: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
    trees: HashSet<(usize, usize)>,
}

impl Map {
    fn parse(input: &str) -> Self {
        let map: Vec<Vec<_>> = input
            .lines()
            .map(|line| line.chars().map(Tile::from).collect())
            .collect();
        let height = map.len();
        let width = map[0].len();
        let mut trees = HashSet::new();
        for (row, line) in map.iter().enumerate() {
            for (col, tile) in line.iter().enumerate() {
                if let Tile::Tree = tile {
                    trees.insert((row, col));
                }
            }
        }
        Self {
            map,
            width,
            height,
            trees,
        }
    }

    fn count_squares(&self) -> usize {
        let mut count = 0;
        for row in 0..self.width {
            for col in 0..self.height {
                // this is a potential start of a square
                if let Tile::Tree = self.map[row][col] {
                    for next_col in (col + 1)..self.width {
                        let side_length = next_col - col;
                        let next_row = row + side_length;
                        if let (Some(Tile::Tree), Some(Tile::Tree), Some(Tile::Tree)) = (
                            self.get((row, next_col)),
                            self.get((next_row, col)),
                            self.get((next_row, next_col)),
                        ) {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn count_rotated_squares(&self) -> usize {
        let mut count = 0;
        for row in 0..self.width {
            for col in 0..self.height {
                // this is a top left corner
                if let Tile::Tree = self.map[row][col] {
                    // look for top right corner
                    for top_right in self.trees.iter().filter(|(r, c)| *c > col && *r >= row) {
                        let (top_right_row, top_right_col) = *top_right;
                        let offset_col = top_right_col - col;
                        let offset_row = top_right_row - row;
                        // dbg!(offset_col, offset_row);
                        let bot_right_row = top_right_row + offset_col;
                        let Some(bot_right_col) = top_right_col.checked_sub(offset_row) else {
                            continue;
                        };
                        let Some(bot_left_row) = bot_right_row.checked_sub(offset_row) else {
                            continue;
                        };
                        let Some(bot_left_col) = bot_right_col.checked_sub(offset_col) else {
                            continue;
                        };
                        // dbg!(
                        //     (row, col),
                        //     top_right,
                        //     (bot_right_row, bot_right_col),
                        //     (bot_left_row, bot_left_col)
                        // );
                        if self.trees.contains(&(bot_right_row, bot_right_col))
                            && self.trees.contains(&(bot_left_row, bot_left_col))
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn get(&self, (row, col): (usize, usize)) -> Option<&Tile> {
        self.map.get(row).and_then(|r| r.get(col))
    }
}

pub fn part1(input: &str) -> usize {
    let map = Map::parse(input);
    map.count_squares()
}

pub fn part2(input: &str) -> usize {
    let map = Map::parse(input);
    map.count_rotated_squares()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part1(input), 1);
        let input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(part1(input), 1);
        let input = ".....
.....
.##..
.##..
.....";
        assert_eq!(part1(input), 1);
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part1(input), 1);
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(part1(input), 2);
        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(part1(input), 2);
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(part1(input), 2);
        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(part1(input), 2);
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(input), 5);
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn test_part2() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part2(input), 1);
        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(part2(input), 1);
        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(part2(input), 1);
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(part2(input), 1);
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(part2(input), 6);
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(part2(input), 6);
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(input), 5);
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(input), 196);
    }
}
