use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::ops::Index;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let forest = {
            let mut forest_map = String::new();
            File::open(path)?.read_to_string(&mut forest_map)?;

            Forest::from_str(forest_map.as_str())?
        };

        println!("Tree squares: {}", forest.squares());
        println!("Rotated tree squares: {}", forest.squares_rotated());

        Ok(())
    } else {
        Err("Usage: day03 INPUT_FILE_PATH".into())
    }
}

struct Forest {
    width: usize,
    tiles: Vec<Tile>,
}

impl Forest {
    pub fn height(&self) -> usize {
        self.tiles.len() / self.width
    }

    pub fn position(&self, index: usize) -> (usize, usize) {
        (index % self.width, index / self.height())
    }

    pub fn squares(&self) -> usize {
        let mut squares = 0;

        self.tree_coordinates().for_each(|(x, y)| {
            for s in 1..(self.width - x).min(self.height() - y) {
                if matches!(self[(x + s, y)], Tile::Tree)
                    && matches!(self[(x, y + s)], Tile::Tree)
                    && matches!(self[(x + s, y + s)], Tile::Tree)
                {
                    squares += 1;
                }
            }
        });

        squares
    }

    pub fn squares_rotated(&self) -> usize {
        let mut squares = 0;

        self.tree_coordinates().for_each(|top_left| {
            // Find all of the trees at or below the same y-coordinate and strictly to the right
            // of this tree as candidates for the "top right" corner of the square. Trees in any
            // other quadrant would be another corner of the square, and we avoid them to avoid
            // double-counting.
            self.tree_coordinates()
                .filter(|top_right| top_right.0 > top_left.0 && top_right.1 >= top_left.1)
                .for_each(|top_right| {
                    // We have the "top left" and "top right" corners of a potential square and
                    // need to identify the "bottom right" and "bottom left" corners. We know
                    // the change in coordinates to get from top left to bottom right, and we
                    // can rotate that "vector" to find the other candidate coordinates.
                    let delta = (top_right.0 - top_left.0, top_right.1 - top_left.1);
                    let delta_rotated = (-(delta.1 as isize), delta.0 as isize);

                    if let Some(bottom_right) = self.checked_add_delta(top_right, delta_rotated)
                        && matches!(self[bottom_right], Tile::Tree)
                        && let Some(bottom_left) = self.checked_add_delta(top_left, delta_rotated)
                        && matches!(self[bottom_left], Tile::Tree)
                    {
                        squares += 1;
                    }
                });
        });

        squares
    }

    fn checked_add_delta(
        &self,
        origin: (usize, usize),
        delta: (isize, isize),
    ) -> Option<(usize, usize)> {
        if let Some(x) = origin.0.checked_add_signed(delta.0)
            && x < self.width
            && let Some(y) = origin.1.checked_add_signed(delta.1)
            && y < self.height()
        {
            Some((x, y))
        } else {
            None
        }
    }

    fn tree_coordinates(&self) -> impl Iterator<Item = (usize, usize)> {
        self.tiles.iter().enumerate().filter_map(|(index, tile)| {
            if matches!(tile, Tile::Tree) {
                Some(self.position(index))
            } else {
                None
            }
        })
    }
}

impl Index<(usize, usize)> for Forest {
    type Output = Tile;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let (x, y) = index;

        if x >= self.width || y >= self.height() {
            panic!("Index out of bounds");
        }

        &self.tiles[x + (y * self.height())]
    }
}

impl FromStr for Forest {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s
            .lines()
            .next()
            .ok_or("Forest string must have at least one line")?
            .len();

        let tiles: Vec<Tile> = s
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(Tile::try_from)
            .collect::<Result<_, _>>()?;

        if tiles.len().is_multiple_of(width) {
            Ok(Forest { width, tiles })
        } else {
            Err("Forest map must be rectangular".into())
        }
    }
}

enum Tile {
    Dirt,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = Box<dyn Error>;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Dirt),
            '#' => Ok(Tile::Tree),
            _ => Err(format!("Unrecognized tile: '{}'", c).into()),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::Forest;
    use indoc::indoc;
    use std::str::FromStr;

    #[test]
    fn forest_squares() {
        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            .#..#
            .....
            .....
            .#..#
            .....
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            .....
            .....
            .##..
            .##..
            .....
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            2,
            Forest::from_str(indoc! {"
            #..#
            .##.
            .##.
            #..#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            2,
            Forest::from_str(indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            2,
            Forest::from_str(indoc! {"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            2,
            Forest::from_str(indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            5,
            Forest::from_str(indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "})
            .unwrap()
            .squares()
        );

        assert_eq!(
            30,
            Forest::from_str(indoc! {"
            #####
            #####
            #####
            #####
            #####
        "})
            .unwrap()
            .squares()
        );
    }

    #[test]
    fn forest_squares_rotated() {
        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            .#...
            ....#
            .....
            #....
            ...#.
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            ..#..
            .....
            #...#
            .....
            ..#..
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            1,
            Forest::from_str(indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            6,
            Forest::from_str(indoc! {"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            6,
            Forest::from_str(indoc! {"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            5,
            Forest::from_str(indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "})
            .unwrap()
            .squares_rotated()
        );

        assert_eq!(
            196,
            Forest::from_str(indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "})
            .unwrap()
            .squares_rotated()
        );
    }
}
