use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let parameters = Parameters::try_from(BufReader::new(File::open(path)?))?;
        let generator = PasswordGenerator::from_str(&parameters.seed)?;

        println!(
            "Password: {}",
            generator.password(parameters.start, parameters.length)
        );

        println!(
            "Password with offset: {}",
            generator.password(parameters.start + 100_000_000_000_000, parameters.length)
        );

        Ok(())
    } else {
        Err("Usage: day08 INPUT_FILE_PATH".into())
    }
}

struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    pub fn try_from(reader: impl BufRead) -> Result<Self, Box<dyn Error>> {
        let mut seed = None;
        let mut start = None;
        let mut length = None;

        for line in reader.lines().map_while(Result::ok) {
            if line.starts_with("Seed: ") {
                seed = line.strip_prefix("Seed: ").map(|seed| seed.to_string());
            } else if line.starts_with("Password start: ") {
                start = Some(
                    line.strip_prefix("Password start: ")
                        .unwrap()
                        .parse::<usize>()?,
                );
            } else if line.starts_with("Password length: ") {
                length = Some(
                    line.strip_prefix("Password length: ")
                        .unwrap()
                        .parse::<usize>()?,
                );
            }
        }

        if let Some(seed) = seed
            && let Some(start) = start
            && let Some(length) = length
        {
            Ok(Parameters {
                seed,
                start,
                length,
            })
        } else {
            Err("Could not read all required components".into())
        }
    }
}

struct PasswordGenerator {
    seed: Vec<char>,
}

impl PasswordGenerator {
    pub fn password(&self, start: usize, len: usize) -> String {
        (start - 1..start + len - 1)
            .map(|i| self.char_at(i))
            .collect()
    }

    fn char_at(&self, index: usize) -> char {
        if index < self.seed.len() {
            self.seed[index]
        } else {
            // See notes/day08.md!
            let offset = index - self.seed.len();

            let generation = (((8 * offset) + 1).isqrt() - 1) / 2;
            let generation_start = generation * (generation + 1) / 2;
            let generation_offset = offset - generation_start;

            let source_window_start = generation;
            let source_window_end = source_window_start + generation;

            self.char_at(source_window_end - generation_offset)
        }
    }
}

impl FromStr for PasswordGenerator {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err("Seed must not be empty".into())
        } else {
            Ok(Self {
                seed: s.chars().collect(),
            })
        }
    }
}

#[cfg(test)]
mod test {
    use crate::PasswordGenerator;
    use std::str::FromStr;

    #[test]
    fn test() {
        let generator = PasswordGenerator::from_str("abcde").unwrap();

        assert_eq!("dceacbed", generator.password(60, 8));
    }
}
