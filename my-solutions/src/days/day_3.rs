use rudvent_lib::solution::execution::{
    EmptyUserMonitor, EmptyUserParams, Example, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::sync::{Arc, Mutex};

use crate::days::utils::SparseArray;

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = SparseArray<(usize, usize), bool, (isize, isize)>;
type OutputPart1 = usize;
type InputPart2 = InputPart1;
type OutputPart2 = usize;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 5;
const EXAMPLE_2_ANS: OutputPart2 = 0;

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = EmptyUserParams;
#[allow(dead_code)]
type UserMonitor = EmptyUserMonitor;

fn parser(inp: (usize, usize, char)) -> Option<bool> {
    match inp.2 {
        '#' => Some(true),
        '.' => None,
        _ => panic!("Unrecognised char")
    }
}

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    SparseArray::from_newline_delimited(&input, parser, false).unwrap()
}

// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    //println!("{:?}", input);
    let mut squares = 0;
    for ((r, c), _) in input.enumerate_iter() {
        //println!("\nStarting location: {:?}", (r, c));
        let mut forest_size = 0isize;
        'middle: loop {
            forest_size += 1;
            let mut corners = 0;
            for new_square in [(forest_size, 0), (forest_size, forest_size), (0, forest_size)] {
                if let Some(o) = input.offset_index(&(*r, *c), &new_square) {
                    //println!("Trying: {:?}", o);
                    if !input.get_with_default(&o).unwrap_or(&false) {
                        //println!("No tree at: {:?}", o);
                        break
                    }
                } else {
                    //println!("Out of range: {:?} + {:?}", (r, c), new_square);
                    break 'middle
                }
                corners += 1;
            }

            if corners == 3 {

                //println!("Found a tree!");
                squares += 1;
            }

        }
    }
    squares
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input)
}

pub fn part_2(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    todo!("Implement part 2")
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
