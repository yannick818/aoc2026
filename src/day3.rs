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
}

impl Map {
    fn parse(input: &str) -> Self {
        let map: Vec<Vec<_>> = input
            .lines()
            .map(|line| line.chars().map(Tile::from).collect())
            .collect();
        let height = map.len();
        let width = map[0].len();
        Self { map, width, height }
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

    fn get(&self, (row, col): (usize, usize)) -> Option<&Tile> {
        self.map.get(row).and_then(|r| r.get(col))
    }
}

pub fn part1(input: &str) -> usize {
    let map = Map::parse(input);
    map.count_squares()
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
}
