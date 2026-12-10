// TODO: Check these solutions with HashSet for interest
use rudvent_lib::solution::execution::{
    EmptyUserMonitor, EmptyUserParams, Example, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::collections::BTreeSet;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = Vec<Button>;
type OutputPart1 = usize;
type InputPart2 = InputPart1;
type OutputPart2 = usize;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 4268;
const EXAMPLE_2_ANS: OutputPart2 = 35332647;

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = EmptyUserParams;
type UserMonitor = EmptyUserMonitor;

enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(String, String),
    Oct,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.chars().nth(0).unwrap() != '[' || s.chars().nth(s.len() - 1).unwrap() != ']' {
            return Err("No opening and closes braces".to_string());
        }
        let s2 = &s[1..s.len() - 1];
        if s2 == "bksp" {
            return Ok(Button::Backspace);
        }
        if s2 == "oct" {
            return Ok(Button::Oct);
        }
        if s2.chars().nth(0).unwrap() == '/' {
            return Ok(Button::Divide(s2[1..].parse().unwrap()));
        }
        if s2.chars().nth(0).unwrap() == '*' {
            return Ok(Button::Multiply(s2[1..].parse().unwrap()));
        }
        if s2.contains("->") {
            let (r, w) = s2.split_once("->").unwrap();
            return Ok(Button::Replace(r.to_string(), w.to_string()));
        } else {
            Ok(Button::Append(s2.parse().unwrap()))
        }
    }
}

fn update(value: usize, button: &Button) -> usize {
    match button {
        Button::Append(a) => value * 10 + *a as usize,
        Button::Multiply(m) => value * *m as usize,
        Button::Divide(d) => value.div_euclid(*d as usize),
        Button::Replace(r, w) => value.to_string().replace(r, w).parse().unwrap(),
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Backspace => value.div_euclid(10),
    }
}

fn update_capped(value: usize, button: &Button) -> Option<usize> {
    let val = update(value, button);
    if val > 9999 { None } else { Some(val) }
}
// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    input
        .trim()
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    let mut outputs = vec![BTreeSet::from_iter([0usize]); 1];
    for i in 0..3 {
        let mut next_out = BTreeSet::new();
        for b in &input {
            for start_value in outputs[i].iter() {
                next_out.insert(update(*start_value, b));
            }
        }
        outputs.push(next_out);
    }
    println!("{:?}", outputs);
    outputs
        .into_iter()
        .flat_map(|s| s.into_iter())
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .sum()
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input)
}

pub fn part_2(
    input: InputPart2,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart2 {
    let mut total_set = BTreeSet::new();
    let mut outputs = vec![BTreeSet::from_iter([0usize]); 1];
    let mut i = 0;

    loop {
        let mut next_out = BTreeSet::new();
        for b in &input {
            for start_value in outputs[i].iter() {
                if let Some(v) = update_capped(*start_value, b) {
                    next_out.insert(v);
                }
            }
        }
        let len_before = total_set.len();
        for n in next_out.iter() {
            total_set.insert(*n);
        }
        let len_after = total_set.len();
        if len_after == len_before {
            break;
        } else {
            outputs.push(next_out);
        }
        i += 1;
    }
    total_set.iter().sum()
}

// ----- There is no need to change anything below this line -----
// The below code creates a solution that is generic over several types. These types might change
// between different days, for example integers on some and strings on others. They are type-aliased
// above to make it easier to change them all at once
pub fn make_sol() -> Box<dyn SolutionBuilder> {
    let sol = StructSolutionBuilder::new(
        prepare,
        part_1,
        prepare_2,
        part_2,
        Example::Value(EXAMPLE_1_ANS),
        Example::Value(EXAMPLE_2_ANS),
    );
    Box::new(sol)
}
