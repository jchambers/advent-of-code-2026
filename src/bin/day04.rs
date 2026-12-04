use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let barcodes: Vec<Barcode> = BufReader::new(File::open(path)?)
            .lines()
            .map_while(Result::ok)
            .map(|line| Barcode::from_str(&line))
            .collect::<Result<_, _>>()?;

        println!(
            "Minimum instructions to print individual barcodes: {}",
            barcodes
                .iter()
                .map(|barcode| barcode.min_instructions())
                .sum::<usize>()
        );

        let single_barcode = Barcode::from_str(
            &BufReader::new(File::open(path)?)
                .lines()
                .collect::<Result<Vec<String>, _>>()?
                .join(""),
        )?;

        println!(
            "Minimum instructions to print single concatenated barcode: {}",
            single_barcode.min_instructions()
        );

        Ok(())
    } else {
        Err("Usage: day04 INPUT_FILE_PATH".into())
    }
}

struct Barcode {
    colors: Vec<Color>,
}

impl Barcode {
    pub fn min_instructions(&self) -> usize {
        // The strategy here is to hypothesize that we can find an instruction set of a given
        // length, then check to see if there are any unresolveable constraints at that length. With
        // `??bg?v??`, for example, we could start with a hypothesis that there exists a
        // single instruction that meets all of the constraints.
        //
        // ['?', '?', 'b', 'g', '?', 'v', '?', '?'] => conflicts!
        //
        // Then we'd hypothesize an instruction set of length 2, which gives us two "rails" of
        // constraints:
        //
        // ['?', 'b', '?', '?'] => no conflict! '?' could be 'b'
        // ['?', 'g', 'v', '?'] => conflicts!
        //
        // Eventually, we'd get to 4 (for this specific example):
        //
        // ['?', '?'] => no conflict! '?' could be anything
        // ['?', 'v'] => no conflict! '?' could be 'v'
        // ['b', '?'] => no conflict! '?' could be 'b'
        // ['g', '?'] => no conflict! '?' could be 'g'
        (1..self.colors.len())
            .find(|&instruction_set_length| {
                (0..instruction_set_length).all(|offset| {
                    self.colors
                        .iter()
                        .skip(offset)
                        .step_by(instruction_set_length)
                        .filter(|color| !matches!(color, Color::Illegible))
                        .collect::<HashSet<_>>()
                        .len()
                        <= 1
                })
            })
            .unwrap_or(self.colors.len())
    }
}

impl FromStr for Barcode {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors: Vec<Color> = s.chars().map(Color::try_from).collect::<Result<_, _>>()?;

        Ok(Barcode { colors })
    }
}

#[derive(Eq, Hash, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl TryFrom<char> for Color {
    type Error = Box<dyn Error>;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            '?' => Ok(Color::Illegible),
            _ => Err(format!("Unrecognized waypoint: '{}'", c).into()),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::Barcode;
    use std::str::FromStr;

    #[test]
    fn barcode_min_instructions() {
        assert_eq!(
            3,
            Barcode::from_str("rgbrgbrgbr").unwrap().min_instructions()
        );

        assert_eq!(2, Barcode::from_str("?rv").unwrap().min_instructions());
        assert_eq!(5, Barcode::from_str("o??v???y").unwrap().min_instructions());
        assert_eq!(4, Barcode::from_str("??bg?v??").unwrap().min_instructions());
        assert_eq!(1, Barcode::from_str("??b?????").unwrap().min_instructions());
        assert_eq!(1, Barcode::from_str("???").unwrap().min_instructions());

        assert_eq!(
            16,
            Barcode::from_str(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            )
            .unwrap()
            .min_instructions()
        );
    }
}
