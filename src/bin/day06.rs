use std::collections::{HashMap, HashSet};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Index;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let light_grid = LightGrid::try_from(BufReader::new(File::open(path)?))?;

        println!("Light at center of grid: {}", light_grid.center_light());

        Ok(())
    } else {
        Err("Usage: day06 INPUT_FILE_PATH".into())
    }
}

struct LightGrid {
    lights: Vec<u32>,
}

impl LightGrid {
    pub fn try_from(reader: impl BufRead) -> Result<Self, Box<dyn Error>> {
        let mut connections = HashMap::new();

        for line in reader.lines() {
            let line = line?;

            if let [start, destinations] = line.splitn(2, '-').collect::<Vec<&str>>().as_slice() {
                let start = start.parse::<u32>()?;
                let destinations: Vec<u32> = destinations
                    .split(',')
                    .map(|destination| destination.parse::<u32>())
                    .collect::<Result<_, _>>()?;

                for &destination in destinations.iter() {
                    connections
                        .entry(start)
                        .or_insert_with(|| Vec::with_capacity(4))
                        .push(destination);

                    connections
                        .entry(destination)
                        .or_insert_with(|| Vec::with_capacity(4))
                        .push(start);
                }
            }
        }

        let side_length = connections.len().isqrt();

        if side_length * side_length != connections.len() {
            return Err("Grid must be square".into());
        }

        let mut lights: Vec<u32> = vec![0; connections.len()];
        let mut placed_lights = HashSet::new();

        for y in 0..side_length {
            for x in 0..side_length {
                let grid_index = x + (y * side_length);

                let light = connections
                    .iter()
                    .filter(|(light, _)| !placed_lights.contains(*light))
                    .find(|(_, neighbors)| {
                        let mut expected_neighbors = 4;

                        if x > 0 && !neighbors.contains(&lights[grid_index - 1]) {
                            return false;
                        }

                        if x == 0 || x == side_length - 1 {
                            expected_neighbors -= 1;
                        }

                        if y > 0 && !neighbors.contains(&lights[grid_index - side_length]) {
                            return false;
                        }

                        if y == 0 || y == side_length - 1 {
                            expected_neighbors -= 1;
                        }

                        neighbors.len() == expected_neighbors
                    })
                    .map(|(light, _)| *light)
                    .ok_or(format!(
                        "Could not find light to satisfy constraints at ({}, {})",
                        x, y
                    ))?;

                lights[grid_index] = light;
                placed_lights.insert(light);
            }
        }

        Ok(LightGrid { lights })
    }

    pub fn side_length(&self) -> usize {
        self.lights.len().isqrt()
    }

    pub fn center_light(&self) -> &u32 {
        let center_index = self.side_length() / 2;

        &self[(center_index, center_index)]
    }
}

impl Index<(usize, usize)> for LightGrid {
    type Output = u32;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.lights[index.0 + (index.1 * self.side_length())]
    }
}

#[cfg(test)]
mod test {
    use crate::LightGrid;
    use indoc::indoc;
    use std::io::Cursor;

    const TEST_GRID: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn center_light() {
        assert_eq!(
            6,
            *LightGrid::try_from(Cursor::new(TEST_GRID.as_bytes()))
                .unwrap()
                .center_light()
        );
    }
}
