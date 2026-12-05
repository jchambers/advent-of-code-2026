use std::collections::{HashSet, VecDeque};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if let Some(path) = args.get(1) {
        let fancy_microwave = {
            let mut buttons = String::new();
            File::open(path)?.read_to_string(&mut buttons)?;

            FancyMicrowave::from_str(buttons.as_str())?
        };

        println!(
            "Sum of reachable numbers with up to three button presses: {}",
            fancy_microwave.reachable_numbers(3).iter().sum::<u32>()
        );

        println!(
            "Sum of reachable numbers with any number of button presses: {}",
            fancy_microwave.all_reachable_numbers(4).iter().sum::<u32>()
        );

        Ok(())
    } else {
        Err("Usage: day05 INPUT_FILE_PATH".into())
    }
}

struct FancyMicrowave {
    buttons: Vec<Button>,
}

impl FancyMicrowave {
    pub fn reachable_numbers(&self, max_button_presses: usize) -> HashSet<u32> {
        let mut reachable_numbers = HashSet::new();

        let mut exploration_queue = VecDeque::new();
        exploration_queue.push_front((0, 0));

        while let Some((value, presses)) = exploration_queue.pop_front() {
            if reachable_numbers.insert(value) && presses < max_button_presses {
                // We've discovered a new reachable number and we still have buttons to press! PUSH
                // ALL THE BUTTONS.
                exploration_queue.extend(
                    self.buttons
                        .iter()
                        .map(|button| (button.apply(value), presses + 1)),
                );
            }
        }

        reachable_numbers
    }

    pub fn all_reachable_numbers(&self, max_length: u32) -> HashSet<u32> {
        let mut reachable_numbers = HashSet::new();

        let mut exploration_queue = VecDeque::new();
        exploration_queue.push_front(0);

        let max_value = 10u32.pow(max_length);

        while let Some(value) = exploration_queue.pop_front() {
            if reachable_numbers.insert(value) {
                // We've discovered a new reachable number; add anything less than max_length digits
                // to the exploration queue
                exploration_queue.extend(
                    self.buttons
                        .iter()
                        .map(|button| button.apply(value))
                        .filter(|&v| v < max_value),
                );
            }
        }

        reachable_numbers
    }
}

impl FromStr for FancyMicrowave {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons: Vec<Button> = s
            .trim()
            .split(' ')
            .map(Button::from_str)
            .collect::<Result<_, _>>()?;

        Ok(FancyMicrowave { buttons })
    }
}

enum Button {
    Digit(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    pub fn apply(&self, value: u32) -> u32 {
        match self {
            Button::Digit(d) => (value * 10) + *d as u32,
            Button::Multiply(d) => value * *d as u32,
            Button::Divide(d) => value / *d as u32,
            Button::Replace(original, replacement) => Button::digits(value, 10)
                .iter()
                .map(|d| if d == original { replacement } else { d })
                .fold(0, |v, d| (v * 10) + *d as u32),

            Button::Octal => Button::digits(value, 8)
                .iter()
                .fold(0, |v, d| (v * 10) + *d as u32),

            Button::Backspace => value / 10,
        }
    }

    fn digits(value: u32, radix: u8) -> Vec<u8> {
        if value == 0 {
            vec![0]
        } else {
            let decimal_length = (value.ilog(radix as u32) + 1) as usize;
            let mut digits = vec![0; decimal_length];
            let mut value = value;

            for i in (0..decimal_length).rev() {
                digits[i] = (value % radix as u32) as u8;
                value /= radix as u32;
            }

            digits
        }
    }
}

impl FromStr for Button {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.starts_with('[') || !s.ends_with(']') {
            return Err("Button string must be enclosed by square braces".into());
        }

        match &s[1..s.len() - 1].chars().collect::<Vec<char>>().as_slice() {
            [digit @ '0'..='9'] => Ok(Button::Digit(digit.to_digit(10).unwrap() as u8)),
            ['*', digit @ '0'..='9'] => Ok(Button::Multiply(digit.to_digit(10).unwrap() as u8)),
            ['/', digit @ '0'..='9'] => Ok(Button::Divide(digit.to_digit(10).unwrap() as u8)),
            [a @ '0'..='9', '-', '>', b @ '0'..='9'] => Ok(Button::Replace(
                a.to_digit(10).unwrap() as u8,
                b.to_digit(10).unwrap() as u8,
            )),
            ['o', 'c', 't'] => Ok(Button::Octal),
            ['b', 'k', 's', 'p'] => Ok(Button::Backspace),
            _ => Err("Unrecognized button".into()),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Button, FancyMicrowave};
    use std::str::FromStr;

    const TEST_BUTTONS: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn fancy_microwave_reachable_numbers() {
        let fancy_microwave = FancyMicrowave::from_str(TEST_BUTTONS).unwrap();

        assert_eq!(
            4268,
            fancy_microwave.reachable_numbers(3).iter().sum::<u32>()
        );
    }

    #[test]
    fn fancy_microwave_all_reachable_numbers() {
        let fancy_microwave = FancyMicrowave::from_str(TEST_BUTTONS).unwrap();

        assert_eq!(
            35332647,
            fancy_microwave.all_reachable_numbers(4).iter().sum::<u32>()
        );
    }

    #[test]
    fn button_apply() {
        assert_eq!(3, Button::Digit(3).apply(0));
        assert_eq!(33, Button::Digit(3).apply(3));

        assert_eq!(0, Button::Multiply(11).apply(0));
        assert_eq!(1353, Button::Multiply(11).apply(123));

        assert_eq!(16, Button::Divide(7).apply(118));
        assert_eq!(2, Button::Divide(7).apply(16));

        assert_eq!(8088, Button::Replace(1, 8).apply(1011));
        assert_eq!(8, Button::Replace(0, 8).apply(0));

        assert_eq!(173, Button::Octal.apply(123));
        assert_eq!(255, Button::Octal.apply(173));

        assert_eq!(2, Button::Backspace.apply(26));
        assert_eq!(0, Button::Backspace.apply(2));
        assert_eq!(0, Button::Backspace.apply(0));
    }
}
