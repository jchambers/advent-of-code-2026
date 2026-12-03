use std::collections::HashMap;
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
            "Travel distance with literal program: {}",
            Robot::literal_travel_distance(&program)
        );

        println!(
            "Travel distance with optimized program: {}",
            Robot::maximum_travel_distance(&program)
        );

        Ok(())
    } else {
        Err("Usage: day02 INPUT_FILE_PATH".into())
    }
}

struct Robot {}

impl Robot {
    pub fn literal_travel_distance(program: &[Waypoint]) -> u32 {
        let mut position = Waypoint::Red;
        let mut distance = 0u32;

        for waypoint in program {
            distance += position.distance_to(*waypoint) as u32;
            position = *waypoint
        }

        distance
    }

    pub fn maximum_travel_distance(program: &[Waypoint]) -> u32 {
        let mut instructions = HashMap::new();

        for waypoint in program {
            *instructions.entry(*waypoint).or_insert(0) += 1
        }

        let mut position = Waypoint::Red;
        let mut distance = 0u32;

        while !instructions.is_empty() {
            for offset in (0..=6).rev() {
                let optimal_waypoint = Waypoint::try_from((position as i8 + offset) % 6).unwrap();

                if let Some(count) = instructions.get(&optimal_waypoint) {
                    distance += position.distance_to(optimal_waypoint) as u32;
                    position = optimal_waypoint;

                    if *count == 1 {
                        // This was the last instruction of its kind, and we should remove it from
                        // the map
                        instructions.remove(&optimal_waypoint);
                    } else {
                        instructions.insert(optimal_waypoint, count - 1);
                    }

                    break;
                }
            }
        }

        distance
    }
}

#[repr(i8)]
#[derive(Copy, Clone, Eq, Hash, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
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

impl TryFrom<i8> for Waypoint {
    type Error = Box<dyn Error>;

    fn try_from(i: i8) -> Result<Self, Self::Error> {
        match i {
            0 => Ok(Waypoint::Red),
            1 => Ok(Waypoint::Orange),
            2 => Ok(Waypoint::Yellow),
            3 => Ok(Waypoint::Green),
            4 => Ok(Waypoint::Blue),
            5 => Ok(Waypoint::Violet),
            _ => Err(format!("Unrecognized waypoint ordinal: '{}'", i).into()),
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
    fn robot_literal_travel_distance() {
        assert_eq!(
            11,
            Robot::literal_travel_distance(&Waypoint::try_from_program("roygbv").unwrap())
        );

        assert_eq!(
            30,
            Robot::literal_travel_distance(&Waypoint::try_from_program("vbgyor").unwrap())
        );

        assert_eq!(
            35,
            Robot::literal_travel_distance(&Waypoint::try_from_program("vvvvvv").unwrap())
        );
    }

    #[test]
    fn robot_maximum_travel_distance() {
        // maximum_travel_distance
        assert_eq!(
            33,
            Robot::maximum_travel_distance(&Waypoint::try_from_program("vrvbvg").unwrap())
        );

        assert_eq!(
            55,
            Robot::maximum_travel_distance(&Waypoint::try_from_program("groovyyoyo").unwrap())
        );

        assert_eq!(
            103,
            Robot::maximum_travel_distance(
                &Waypoint::try_from_program("roygbvroygbvroygbv").unwrap()
            )
        );
    }
}
