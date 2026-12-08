use rudvent_lib::solution::execution::{
    EmptyEnum, EmptyUserMonitor, Example, FooVersionUserParams, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::sync::{Arc, Mutex};
// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = Vec<char>;
type OutputPart1 = usize;
type InputPart2 = InputPart1;
type OutputPart2 = usize;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 11;
const EXAMPLE_2_ANS: OutputPart2 = 33;

#[derive(Clone, Debug, Default, strum::Display, strum::EnumIter, clap::ValueEnum)]
pub enum Part2Approach {
    #[default]
    SortFirst,
    BruteForce,
}

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = FooVersionUserParams<EmptyEnum, Part2Approach>;
#[allow(dead_code)]
type UserMonitor = EmptyUserMonitor;

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    input.trim().chars().collect()
}

fn to_index(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unrecognised char"),
    }
}

fn calc_part_1(input: InputPart1) -> OutputPart1 {
    let mut current = 0u8;
    let mut moved = 0usize;
    for c in input {
        let next_index = to_index(c);
        if next_index > current {
            moved += (next_index - current) as usize;
        } else {
            moved += (6 + next_index - current) as usize;
        }
        current = next_index;
    }
    moved
}
// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    calc_part_1(input)
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input)
}

pub fn brute_force_2(input: InputPart1) -> OutputPart1 {
    let mut ins_arr = [0; 6];
    let total_moves = input.len();
    for c in input {
        let index = to_index(c);
        *ins_arr.get_mut(index as usize).unwrap() += 1;
    }
    let mut current = 0u8;
    let mut moved = 0usize;
    for _ in 0..total_moves {
        let next_index: u8 = {
            let mut out = 7u8;
            for i in (1u8..=6).rev() {
                let next_desired = (i + current) % 6;
                if ins_arr[next_desired as usize] > 0usize {
                    out = next_desired;
                    break;
                }
            }
            if out == 7u8 {
                println!("{:?}", ins_arr);
                panic!("Sentinal value found");
            }
            out
        };
        *ins_arr.get_mut(next_index as usize).unwrap() -= 1;
        if next_index > current {
            moved += (next_index - current) as usize;
        } else {
            moved += (6 + next_index - current) as usize;
        }
        current = next_index;
    }
    moved
}

fn sort_first_2(mut input: InputPart2) -> OutputPart2 {
    input.sort_by_key(|c| -(to_index(*c) as isize + 5) % 6);
    calc_part_1(input)
}

pub fn part_2(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    match _run_parameter.user_params.part_2_versions {
        Part2Approach::SortFirst => sort_first_2(input),
        Part2Approach::BruteForce => brute_force_2(input),
    }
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
