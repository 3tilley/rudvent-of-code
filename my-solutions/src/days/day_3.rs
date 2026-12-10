use rudvent_lib::solution::execution::{
    EmptyEnum, EmptyUserMonitor, EmptyUserParams, Example, FooVersionUserParams, RunParams,
    RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::collections::BTreeMap;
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
const EXAMPLE_2_ANS: OutputPart2 = 5;

#[derive(Clone, Debug, Default, strum::Display, strum::EnumIter, clap::ValueEnum)]
pub enum Part2Approach {
    #[default]
    DistanceAndDot,
    JustDot,
}

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = FooVersionUserParams<EmptyEnum, Part2Approach>;
#[allow(dead_code)]
type UserMonitor = EmptyUserMonitor;

fn parser(inp: (usize, usize, char)) -> Option<bool> {
    match inp.2 {
        '#' => Some(true),
        '.' => None,
        _ => panic!("Unrecognised char"),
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
            for new_square in [
                (forest_size, 0),
                (forest_size, forest_size),
                (0, forest_size),
            ] {
                if let Some(o) = input.offset_index(&(*r, *c), &new_square) {
                    //println!("Trying: {:?}", o);
                    if !input.get_with_default(&o).unwrap_or(&false) {
                        //println!("No tree at: {:?}", o);
                        break;
                    }
                } else {
                    //println!("Out of range: {:?} + {:?}", (r, c), new_square);
                    break 'middle;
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

fn diff(lhs: usize, rhs: usize) -> usize {
    if lhs > rhs { lhs - rhs } else { rhs - lhs }
}

pub fn part_2(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    match _run_parameter.user_params.part_2_versions {
        Part2Approach::DistanceAndDot => distance_and_dot(input, _run_parameter, _monitor),
        Part2Approach::JustDot => just_dot(input, _run_parameter, _monitor),
    }
}

pub fn just_dot(
    mut input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart2 {
    let mut squares = 0;
    while let Some(((r, c), _)) = input.pop() {
        let mut others = Vec::new();
        for ((other_r, other_c), _) in input.enumerate_iter() {
            others.push((
                r as isize - *other_r as isize,
                c as isize - *other_c as isize,
            ));
        }
        for (i, (r1, c1)) in others.iter().enumerate() {
            for (r2, c2) in others[i + 1..].iter() {
                if (r1 * r2 + c1 * c2) == 0 && (r1.pow(2) + c1.pow(2) == r2.pow(2) + c2.pow(2)) {
                    // Found two vectors with a dot product of zero, so now we check if the
                    // opposite corner exists
                    let opposite_offset = (r1 + r2, c1 + c2);
                    let opposite_r = r as isize + opposite_offset.0;
                    let opposite_c = c as isize + opposite_offset.1;
                    if opposite_r >= 0 && opposite_c >= 0 {
                        if *input
                            .get_with_default(&(opposite_r as usize, opposite_c as usize))
                            .unwrap_or(&false)
                        {
                            squares += 1;
                        }
                    }
                    //if let Some(opposite_offset) = r.checked_sub
                }
            }
        }
    }

    squares
}

// TODO: Work out if this is possible entirely in usize, e.g. with the dot products
pub fn distance_and_dot(
    mut input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    let mut squares = 0;
    while let Some(((r, c), _)) = input.pop() {
        let mut distance_map = BTreeMap::new();
        for ((other_r, other_c), _) in input.enumerate_iter() {
            let d = diff(r, *other_r).pow(2) + diff(c, *other_c).pow(2);
            distance_map.entry(d).or_insert(Vec::new()).push((
                r as isize - *other_r as isize,
                c as isize - *other_c as isize,
            ));
        }
        for (d, diff_vec) in distance_map.iter() {
            if diff_vec.len() >= 2 {
                for (i, (r1, c1)) in diff_vec.iter().enumerate() {
                    for (r2, c2) in diff_vec[i..].iter() {
                        if (r1 * r2 + c1 * c2) == 0 {
                            // All of these are in d**2
                            let opposite_point = 2 * d;
                            if let Some(opp_vec) = distance_map.get(&opposite_point) {
                                for o in opp_vec {
                                    if o == &(r1 + r2, c1 + c2) {
                                        squares += 1;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    squares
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
