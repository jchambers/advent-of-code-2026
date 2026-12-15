use regex::regex;
use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let program = Program::try_from(BufReader::new(File::open(path)?))?;

        println!("Location ID: {}", program.exec(2026));

        println!(
            "Inputs leading to 2026: {}",
            program.find_inputs(2026).len()
        );

        Ok(())
    } else {
        Err("Usage: day11 INPUT_FILE_PATH".into())
    }
}

struct Program {
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn try_from(reader: impl BufRead) -> Result<Self, Box<dyn Error>> {
        Ok(Program {
            instructions: reader
                .lines()
                .map_while(|line| line.ok())
                .map(|line| Instruction::from_str(line.as_str()))
                .collect::<Result<_, _>>()?,
        })
    }

    pub fn exec(&self, seed: i64) -> i64 {
        self.instructions
            .iter()
            .fold(seed, |acc, instruction| instruction.apply(acc))
    }

    pub fn find_inputs(&self, output: i64) -> HashSet<i64> {
        let mut outputs: HashSet<i64> = HashSet::from_iter(vec![output]);

        for instruction in self.instructions.iter().rev() {
            let inputs: HashSet<i64> = outputs
                .iter()
                .flat_map(|&input| instruction.invert(input))
                .collect();

            outputs = inputs
        }

        outputs
    }
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn apply(&self, acc: i64) -> i64 {
        if self.condition.as_ref().map(|c| c.test(acc)).unwrap_or(true) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    pub fn invert(&self, output: i64) -> Vec<i64> {
        if self.condition.is_some() {
            [output, self.operation.invert(output)]
                .iter()
                .copied()
                .filter(|&input| self.apply(input) == output)
                .collect()
        } else {
            vec![self.operation.invert(output)]
        }
    }
}

impl FromStr for Instruction {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) =
            regex!(r"^acc = acc \+ (-?\d+)( if acc [<>] (?:-?\d+))?$").captures(s)
        {
            let n: i64 = captures[1].parse()?;

            let condition = if let Some(condition) = captures.get(2) {
                Some(Condition::from_str(condition.as_str())?)
            } else {
                None
            };

            Ok(Self {
                operation: Operation::Add(n),
                condition,
            })
        } else if let Some(captures) =
            regex!(r"^acc = (-?\d+) - acc( if acc [<>] (?:-?\d+))?$").captures(s)
        {
            let n: i64 = captures[1].parse()?;

            let condition = if let Some(condition) = captures.get(2) {
                Some(Condition::from_str(condition.as_str())?)
            } else {
                None
            };

            Ok(Self {
                operation: Operation::Subtract(n),
                condition,
            })
        } else {
            Err(format!("Could not parse instruction: {}", s).into())
        }
    }
}

enum Operation {
    Add(i64),
    Subtract(i64),
}

impl Operation {
    pub fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => n + acc,
            Operation::Subtract(n) => n - acc,
        }
    }

    // Finds the input `acc` value that would produce the given `output`
    pub fn invert(&self, output: i64) -> i64 {
        match self {
            // output = acc + n => acc = output - n
            Operation::Add(n) => output - n,

            // output = n - acc => acc = n - output
            Operation::Subtract(n) => n - output,
        }
    }
}

enum Condition {
    GreaterThan(i64),
    LessThan(i64),
}

impl Condition {
    pub fn test(&self, acc: i64) -> bool {
        match self {
            Condition::GreaterThan(n) => &acc > n,
            Condition::LessThan(n) => &acc < n,
        }
    }
}

impl FromStr for Condition {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(remainder) = s.strip_prefix(" if acc ") {
            let (operator, n) = remainder.split_at(1);

            let n: i64 = n.trim().parse()?;

            match operator {
                "<" => Ok(Condition::LessThan(n)),
                ">" => Ok(Condition::GreaterThan(n)),
                _ => Err(format!("Unrecognize operator: {}", operator).into()),
            }
        } else {
            Err(format!("Could not parse condition: {}", s).into())
        }
    }
}

#[cfg(test)]
mod test {
    use crate::Program;
    use indoc::indoc;
    use std::io::Cursor;

    const TEST_PROGRAM: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};

    #[test]
    fn exec() {
        assert_eq!(
            3545,
            Program::try_from(Cursor::new(TEST_PROGRAM.as_bytes()))
                .unwrap()
                .exec(2026)
        );
    }

    #[test]
    fn find_inputs() {
        assert_eq!(
            40,
            Program::try_from(Cursor::new(TEST_PROGRAM.as_bytes()))
                .unwrap()
                .find_inputs(2026)
                .len()
        );
    }
}
