use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Read;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let program = {
            let mut program = String::new();
            File::open(path)?.read_to_string(&mut program)?;

            Waypoint::try_from_program(&program)?
        };

        println!(
            "Travel distance: {}",
            Robot::calculate_travel_distance(&program)
        );

        Ok(())
    } else {
        Err("Usage: day02 INPUT_FILE_PATH".into())
    }
}

struct Robot {}

impl Robot {
    pub fn calculate_travel_distance(program: &[Waypoint]) -> u32 {
        let mut position = Waypoint::Red;
        let mut distance = 0u32;

        for waypoint in program {
            distance += position.distance_to(*waypoint) as u32;
            position = *waypoint
        }

        distance
    }
}

#[repr(i8)]
#[derive(Copy, Clone, Eq, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = Box<dyn Error>;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(format!("Unrecognized waypoint: '{}'", c).into()),
        }
    }
}

impl Waypoint {
    pub fn try_from_program(program: &str) -> Result<Vec<Waypoint>, Box<dyn Error>> {
        program
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(Waypoint::try_from)
            .collect()
    }

    pub fn distance_to(&self, other: Waypoint) -> u8 {
        if *self == other {
            6
        } else {
            (other as i8 - *self as i8).rem_euclid(6) as u8
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Robot, Waypoint};

    #[test]
    fn waypoint_distance_to() {
        assert_eq!(6, Waypoint::Red.distance_to(Waypoint::Red));
        assert_eq!(1, Waypoint::Red.distance_to(Waypoint::Orange));
        assert_eq!(2, Waypoint::Red.distance_to(Waypoint::Yellow));
        assert_eq!(3, Waypoint::Red.distance_to(Waypoint::Green));
        assert_eq!(4, Waypoint::Red.distance_to(Waypoint::Blue));
        assert_eq!(5, Waypoint::Red.distance_to(Waypoint::Violet));

        assert_eq!(1, Waypoint::Violet.distance_to(Waypoint::Red));
        assert_eq!(2, Waypoint::Violet.distance_to(Waypoint::Orange));
        assert_eq!(3, Waypoint::Violet.distance_to(Waypoint::Yellow));
        assert_eq!(4, Waypoint::Violet.distance_to(Waypoint::Green));
        assert_eq!(5, Waypoint::Violet.distance_to(Waypoint::Blue));
        assert_eq!(6, Waypoint::Violet.distance_to(Waypoint::Violet));
    }

    #[test]
    fn robot_calculate_travel_distance() {
        assert_eq!(
            11,
            Robot::calculate_travel_distance(&Waypoint::try_from_program("roygbv").unwrap())
        );
        assert_eq!(
            30,
            Robot::calculate_travel_distance(&Waypoint::try_from_program("vbgyor").unwrap())
        );
        assert_eq!(
            35,
            Robot::calculate_travel_distance(&Waypoint::try_from_program("vvvvvv").unwrap())
        );
    }
}
