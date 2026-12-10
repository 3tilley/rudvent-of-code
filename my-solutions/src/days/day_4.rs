use rudvent_lib::solution::execution::{
    EmptyUserMonitor, EmptyUserParams, Example, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::sync::{Arc, Mutex};

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = Vec<Vec<char>>;
type OutputPart1 = usize;
type InputPart2 = Vec<char>;
type OutputPart2 = usize;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 16;
const EXAMPLE_2_ANS: OutputPart2 = 16;

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = EmptyUserParams;
type UserMonitor = EmptyUserMonitor;

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    input.lines().map(|s| s.chars().collect()).collect()
}

fn cheapest_instructions(inp: Vec<char>) -> usize {
    //println!("Finding: {:?}", inp);
    let mut test_string: Vec<char> = Vec::new();
    let mut test_len = 0;
    let mut cost = inp.len();
    while test_string.len() < inp.len() {
        test_len += 1;
        test_string = inp.iter().take(test_len).cloned().collect();
        //println!("{:?}", test_string);
        let mut found = false;
        for (i, c) in inp.iter().enumerate() {
            let test_char = &mut test_string[i % test_len];
            if c != &'?' {
                if test_char == &'?' {
                    *test_char = *c;
                } else if !(test_char == c) {
                    break;
                }
            }
            if i == inp.len() - 1 {
                found = true;
            }
        }
        if found {
            cost = test_string.len();
            break;
        }
    }
    //println!("Cost: {} - {:?}", cost, test_string);
    cost
}

// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    input.into_iter().map(cheapest_instructions).sum()
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input).into_iter().flatten().collect()
}

pub fn part_2(
    input: InputPart2,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart2 {
    cheapest_instructions(input)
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
