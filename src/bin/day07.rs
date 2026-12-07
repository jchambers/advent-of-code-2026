use regex::regex;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let instructions = Instructions::try_from(BufReader::new(File::open(path)?))?;

        println!(
            "Shovel coordinates: {:?}",
            instructions
                .resolve_coordinates("SHOVEL")
                .ok_or("Shovel not found")?
        );

        Ok(())
    } else {
        Err("Usage: day07 INPUT_FILE_PATH".into())
    }
}

struct Instructions {
    instructions: HashMap<String, Instruction>,
}

impl Instructions {
    pub fn try_from(reader: impl BufRead) -> Result<Self, Box<dyn Error>> {
        let mut instructions = HashMap::new();

        for line in reader.lines() {
            let instruction = line.map(|line| Instruction::from_str(&line))??;
            instructions.insert(instruction.location().to_string(), instruction);
        }

        Ok(Instructions { instructions })
    }

    pub fn resolve_coordinates(&self, location: &str) -> Option<(i32, i32)> {
        self.instructions
            .get(location)
            .and_then(|instruction| match instruction {
                Instruction::Literal(_, x, y) => Some((*x, *y)),

                Instruction::Relative(_, reference, delta_x, delta_y) => self
                    .resolve_coordinates(reference)
                    .map(|(x, y)| (x + delta_x, y + delta_y)),

                Instruction::Between(_, a, b) => self
                    .resolve_coordinates(a)
                    .zip(self.resolve_coordinates(b))
                    .map(|(a, b)| ((a.0 + b.0) / 2, (a.1 + b.1) / 2)),
            })
    }
}

enum Instruction {
    Literal(String, i32, i32),
    Relative(String, String, i32, i32),
    Between(String, String, String),
}

impl Instruction {
    pub fn location(&self) -> &str {
        match self {
            Instruction::Literal(location, _, _) => location,
            Instruction::Relative(location, _, _, _) => location,
            Instruction::Between(location, _, _) => location,
        }
    }
}

impl FromStr for Instruction {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = regex!(r"^([A-Z]+) is at (\d+),(\d+)$").captures(s) {
            Ok(Instruction::Literal(
                captures[1].to_string(),
                captures[2].parse()?,
                captures[3].parse()?,
            ))
        } else if let Some(captures) =
            regex!(r"^([A-Z]+) is ([+\-]\d+),([+\-]\d+) from ([A-Z]+)$").captures(s)
        {
            Ok(Instruction::Relative(
                captures[1].to_string(),
                captures[4].to_string(),
                captures[2].parse()?,
                captures[3].parse()?,
            ))
        } else if let Some(captures) =
            regex!(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").captures(s)
        {
            Ok(Instruction::Between(
                captures[1].to_string(),
                captures[2].to_string(),
                captures[3].to_string(),
            ))
        } else {
            Err(format!("Could not parse instruction: {}", s).into())
        }
    }
}

#[cfg(test)]
mod test {
    use crate::Instructions;
    use indoc::indoc;
    use std::io::Cursor;

    const TEST_INSTRUCTIONS: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn instructions_resolve_coordinates() {
        assert_eq!(
            (10185, 13797),
            Instructions::try_from(Cursor::new(TEST_INSTRUCTIONS.as_bytes()))
                .unwrap()
                .resolve_coordinates("SHOVEL")
                .unwrap()
        );
    }
}
