// The division button [/A] always FLOORS the result of division

// My case is
// [bksp] remove the rightmost value
// [9] append 9
// [oct] return octal representation
// [*6] multiply by 6
// [8] append 8
// [*7] multiply by 7
// [1->9] replace all 1s with 9s
// [0->5] replace all 0s with 5s

use itertools::Itertools;
use std::collections::HashSet;

// the task is to sum all the numbers that can be reached with at most three button presses
trait MicrowaveButton {
    fn operate(&self, input: i64) -> i64;
}

struct MultiplyButton {
    multiply_value: i64,
}
impl MicrowaveButton for MultiplyButton {
    fn operate(&self, input: i64) -> i64 {
        self.multiply_value * input
    }
}

struct ReplaceButton {
    value_to_replace: i64,
    replacing_value: i64,
}
impl MicrowaveButton for ReplaceButton {
    fn operate(&self, input: i64) -> i64 {
        input
            .to_string()
            .replace(
                &self.value_to_replace.to_string(),
                &self.replacing_value.to_string(),
            )
            .parse::<i64>()
            .unwrap()
    }
}

struct OctButton {}
impl MicrowaveButton for OctButton {
    fn operate(&self, input: i64) -> i64 {
        if input == 0 {
            return 0;
        }

        let mut num = input;
        let mut octal = String::new();

        while num > 0 {
            let remainder = num % 8;
            octal.push_str(&remainder.to_string());
            num /= 8;
        }
        octal
            .chars()
            .rev()
            .collect::<String>()
            .parse::<i64>()
            .unwrap()
    }
}

struct AppendButton {
    append_value: i64,
}
impl MicrowaveButton for AppendButton {
    fn operate(&self, input: i64) -> i64 {
        input * 10 + self.append_value
    }
}

struct RemoveRightMostButton {}
impl MicrowaveButton for RemoveRightMostButton {
    fn operate(&self, input: i64) -> i64 {
        if input < 10 {
            return 0;
        }
        let input_string = input.to_string();
        input_string[0..input_string.len() - 1]
            .parse::<i64>()
            .unwrap()
    }
}

struct DivideButton {
    divide_value: i64,
}
impl MicrowaveButton for DivideButton {
    fn operate(&self, input: i64) -> i64 {
        input / self.divide_value
    }
}

enum Buttons {
    RemoveRightMostButton,
    AppendButton(i64),
    OctButton,
    MultiplyButton(i64),
    ReplaceButton { old: i64, new: i64 },
    DivideButton(i64),
}

impl MicrowaveButton for Buttons {
    fn operate(&self, input: i64) -> i64 {
        match self {
            Buttons::RemoveRightMostButton => RemoveRightMostButton {}.operate(input),
            Buttons::AppendButton(value) => AppendButton {
                append_value: *value,
            }
            .operate(input),
            Buttons::OctButton => OctButton {}.operate(input),
            Buttons::MultiplyButton(value) => MultiplyButton {
                multiply_value: *value,
            }
            .operate(input),
            Buttons::ReplaceButton { old, new } => ReplaceButton {
                value_to_replace: *old,
                replacing_value: *new,
            }
            .operate(input),
            Buttons::DivideButton(value) => DivideButton {
                divide_value: *value,
            }
            .operate(input),
        }
    }
}

pub fn solve() {
    let buttons: Vec<Buttons> = vec![
        Buttons::RemoveRightMostButton,
        Buttons::AppendButton(9),
        Buttons::AppendButton(8),
        Buttons::OctButton,
        Buttons::MultiplyButton(6),
        Buttons::MultiplyButton(7),
        Buttons::DivideButton(2),
        Buttons::ReplaceButton { old: 1, new: 9 },
        Buttons::ReplaceButton { old: 0, new: 5 },
    ];

    let button_permutations: Vec<Vec<&Buttons>> = (1..=3)
        .flat_map(|len| {
            std::iter::repeat(buttons.iter())
                .take(len)
                .multi_cartesian_product()
        })
        .collect();

    let mut results: HashSet<i64> = HashSet::new();

    // Gotta account for no buttons pressed :3
    results.insert(0);

    for perms in button_permutations {
        let mut microwave_number = 0;

        for button in perms {
            microwave_number = button.operate(microwave_number);
        }

        results.insert(microwave_number);
    }

    let total: i64 = results.iter().sum();
    println!("{}", total);
}

pub fn solve2() {
    let buttons: Vec<Buttons> = vec![
        Buttons::RemoveRightMostButton,
        Buttons::AppendButton(9),
        Buttons::AppendButton(8),
        Buttons::OctButton,
        Buttons::MultiplyButton(6),
        Buttons::MultiplyButton(7),
        Buttons::DivideButton(2),
        Buttons::ReplaceButton { old: 1, new: 9 },
        Buttons::ReplaceButton { old: 0, new: 5 },
    ];

    let mut results: HashSet<i64> = HashSet::new();
    // For this solution, I have a queue of numbers to be operated on
    // each are considered in turn
    let mut queue = vec![0];

    while let Some(initial) = queue.pop() {
        if initial > 9999 {
            continue;
        }

        // the insert operation returns false is the value already exists,
        // thus we can avoid recomputing branches
        if !results.insert(initial) {
            continue;
        }

        for button in &buttons {
            queue.push(button.operate(initial));
        }
    }

    let total: i64 = results.iter().sum();
    println!("{}", total);
}
