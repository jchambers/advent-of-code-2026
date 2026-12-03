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

        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(index, tile)| {
                if matches!(tile, Tile::Tree) {
                    Some(self.position(index))
                } else {
                    None
                }
            })
            .for_each(|(x, y)| {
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
}
