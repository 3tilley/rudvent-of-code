use rudvent_lib::solution::execution::{
    EmptyEnum, EmptyUserMonitor, Example, FooVersionUserParams, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = Vec<u64>;
type OutputPart1 = usize;
type InputPart2 = InputPart1;
type OutputPart2 = usize;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 186276;
const EXAMPLE_2_ANS: OutputPart2 = 0;

#[derive(Clone, Debug, Default, strum::Display, strum::EnumIter, clap::ValueEnum)]
pub enum Part1Styles {
    #[default]
    CountAndSort,
    SortAndQuickCount,
    CountAndQuickCount,
}

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = FooVersionUserParams<Part1Styles, EmptyEnum>;
type UserMonitor = EmptyUserMonitor;

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    let mut out = Vec::new();
    for line in input.lines() {
        out.push(line.parse().unwrap());
    }
    out
}

//fn sort_and_count(mut input: InputPart1) -> OutputPart1 {
//input.sort();
//input.iter().fold((0, 0, 0), |state, val| {})
//}
//

fn count_and_sort(input: InputPart1, most: bool) -> OutputPart1 {
    let mut map = HashMap::new();
    for inp in input.into_iter() {
        *map.entry(inp).or_insert(0i64) += 1;
    }
    let mut v = map.into_iter().collect::<Vec<_>>();
    if most {
        v.sort_by_key(|(_, v)| -v);
    } else {
        v.sort_by_key(|(_, v)| *v);
    }
    (v[0].0 * v[1].0 * v[2].0) as usize
}

fn count_and_quick_count(input: InputPart1) -> OutputPart1 {
    let mut map = HashMap::new();
    for inp in input.into_iter() {
        *map.entry(inp).or_insert(0i64) += 1;
    }
    let v = map.into_iter().collect::<Vec<_>>();
    let mut most_vec = [(0, 0); 3];

    for (k, count) in v.into_iter() {
        if count > most_vec[0].1 {
            most_vec[0] = (k, count);
            most_vec.sort_by_key(|kv| kv.1);
        }
    }
    println!("{:?}", most_vec);
    (most_vec[0].0 * most_vec[1].0 * most_vec[2].0) as usize
}

fn sort_and_quick_count(mut input: InputPart1) -> OutputPart1 {
    input.sort();
    let mut most_vec = [(0, 0); 3];
    let mut last_checked = input[0];
    let mut last_count = 1;
    for val in input.into_iter().chain([0]) {
        if last_checked == val {
            last_count += 1;
        } else {
            if last_count > most_vec[0].1 {
                most_vec[0] = (last_checked, last_count);
                most_vec.sort_unstable_by_key(|kv| kv.1);
            }
            last_checked = val;
            last_count = 1;
        }
    }
    println!("{:?}", most_vec);
    (most_vec[0].0 * most_vec[1].0 * most_vec[2].0) as usize
}

// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    match run_parameter.user_params.part_1_versions {
        Part1Styles::CountAndSort => count_and_sort(input, true),
        Part1Styles::SortAndQuickCount => sort_and_quick_count(input),
        Part1Styles::CountAndQuickCount => count_and_quick_count(input),
    }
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
    count_and_sort(input, false)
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
