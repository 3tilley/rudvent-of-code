use rudvent_lib::solution::execution::{
    EmptyUserMonitor, EmptyUserParams, Example, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::collections::BTreeMap;
use std::fmt::{Debug, Display};
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use crate::days::day_7::graph::Graph;

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = BTreeMap<Label, Instruction>;
type OutputPart1 = String;
type InputPart2 = InputPart1;
type OutputPart2 = OutputPart1;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: &str = "10185,13797";
const EXAMPLE_2_ANS: &str = "foo";

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = EmptyUserParams;
type UserMonitor = EmptyUserMonitor;

mod graph {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Debug;

    pub trait NodeId: Clone + Debug + Ord + PartialOrd + Eq + PartialEq {}
    impl<U> NodeId for U where U: Clone + Debug + Ord + PartialEq + PartialOrd + Eq {}

    #[derive(Debug, Clone)]
    pub struct Graph<NodeId> {
        pub nodes: BTreeSet<NodeId>,
        /// A link from a node to a node below it
        pub down_links: BTreeMap<NodeId, Vec<NodeId>>,
        pub up_links: BTreeMap<NodeId, Vec<NodeId>>,
        unresolved_nodes: BTreeSet<NodeId>,
    }

    impl<T: NodeId> Graph<T> {
        pub fn new() -> Self {
            Graph {
                nodes: Default::default(),
                down_links: Default::default(),
                up_links: Default::default(),
                unresolved_nodes: Default::default(),
            }
        }

        /// TODO: Consider whether this method is worth it since it requires some thought regarding
        /// uplinks
        pub fn add_node(&mut self, node: T) {
            self.unresolved_nodes.remove(&node);
            self.nodes.insert(node);
        }

        pub fn add_node_and_links(&mut self, node: T, links: impl IntoIterator<Item = T>) {
            self.nodes.insert(node.clone());
            self.unresolved_nodes.remove(&node);
            let links_vec: Vec<_> = links.into_iter().collect();
            for link in links_vec.iter() {
                if !self.nodes.contains(link) {
                    self.unresolved_nodes.insert(link.clone());
                }
                self.up_links
                    .entry(link.clone())
                    .or_default()
                    .push(node.clone());
            }
            self.down_links.insert(node, links_vec);
        }

        fn depth_map(&self) -> BTreeMap<usize, Vec<T>> {
            if !self.unresolved_nodes.is_empty() {
                println!("{:?}", self);
                panic!("Not all nodes resolved");
            }
            let mut out_map: BTreeMap<usize, Vec<T>> = BTreeMap::new();
            let mut depth = 0;
            let mut processed = BTreeSet::new();
            let mut next_nodes: Vec<_> = self
                .down_links
                .iter()
                .filter_map(|(n, links)| links.is_empty().then_some(n))
                //.map(|(n, _)| (n.clone(), self.up_links[n].clone()))
                //
                .collect();

            // TODO: Figure out what the alternatives are to this
            let dumb_empty_vec = vec![];

            while processed.len() < self.nodes.len() {
                if next_nodes.is_empty() {
                    println!("{:?}", self);
                    panic!("No nodes to start with");
                }
                let mut nodes_after: Vec<&T> = Vec::new();
                for node in next_nodes.into_iter() {
                    out_map.entry(depth).or_default().push(node.clone());
                    processed.insert(node.clone());
                    let links = self.up_links.get(node).unwrap_or(&dumb_empty_vec);
                    for link in links {
                        // We only want to process nodes in the next iteration if all of their
                        // inputs have been computed, else they get picked up too early
                        let down_links = self.down_links.get(link).unwrap_or(&dumb_empty_vec);
                        if down_links
                            .iter()
                            .all(|dl| (dl == node) | processed.contains(dl))
                        {
                            nodes_after.push(link);
                        }
                    }
                }
                next_nodes = nodes_after;
                depth += 1;
            }

            out_map
        }

        pub fn bottom_up(&self) -> impl Iterator<Item = T> {
            self.depth_map().into_iter().flat_map(|v| v.1)
        }
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
pub struct Label {
    id: usize,
}

impl FromStr for Label {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut out = 0;
        for (i, c) in s.chars().enumerate() {
            let int_rep = c as usize;
            out += (1000usize.pow(i as u32)) * int_rep;
        }
        Ok(Label { id: out })
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = String::new();
        let mut int_rem = self.id;
        while int_rem > 0 {
            let (div, mod_) = (int_rem / 1000, int_rem % 1000);
            let c = (mod_ as u8) as char;
            out.push_str(&format!("{}", c));
            int_rem = div;
        }
        write!(f, "{}", out)
    }
}

impl Debug for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Instruction {
    At(isize, isize),
    From(Label, (isize, isize)),
    Between(Label, Label),
}

struct LabelInstruction {
    label: Label,
    ins: Instruction,
}

impl FromStr for LabelInstruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (fst, snd) = s.split_once(" ").unwrap();
        let label = Label::from_str(fst).unwrap();
        if snd.contains("between") {
            let out = snd.split_once("is between ").unwrap().1;
            let (fst_, snd_) = out.split_once(" and ").unwrap();
            Ok(LabelInstruction {
                label,
                ins: Instruction::Between(fst_.parse().unwrap(), snd_.parse().unwrap()),
            })
        } else if snd.contains("at") {
            let (fst_, snd_) = snd.split_once(" at ").unwrap().1.split_once(",").unwrap();
            Ok(LabelInstruction {
                label,
                ins: Instruction::At(fst_.parse().unwrap(), snd_.parse().unwrap()),
            })
        } else {
            assert!(snd.contains("from"));
            let (fst_, snd_) = snd.split_once(" from ").unwrap();
            let (fst_c, snd_c) = fst_
                .split_whitespace()
                .last()
                .unwrap()
                .split_once(",")
                .unwrap();
            Ok(LabelInstruction {
                label,
                ins: Instruction::From(
                    snd_.parse().unwrap(),
                    (fst_c.parse().unwrap(), snd_c.parse().unwrap()),
                ),
            })
        }
    }
}

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    let mut out = BTreeMap::new();
    for line in input.lines() {
        let label_ins = LabelInstruction::from_str(line).unwrap();
        out.insert(label_ins.label, label_ins.ins);
    }
    out
}

// Implement your solution for part 1 here
pub fn coords_for_label(input: InputPart1, find_label: Label) -> (isize, isize) {
    let mut graph = Graph::<Label>::new();

    let mut current = vec![(find_label, input[&find_label])];
    let mut vals = BTreeMap::new();

    loop {
        let mut next_add = Vec::new();
        let mut all_at = true;
        for (label, ins) in current {
            match ins {
                Instruction::At(x, y) => {
                    vals.insert(label, (x, y));
                    graph.add_node_and_links(label, []);
                }
                Instruction::From(from_label, _) => {
                    next_add.push((from_label, input[&from_label]));
                    all_at = false;
                    graph.add_node_and_links(label, [from_label]);
                }
                Instruction::Between(label1, label2) => {
                    next_add.push((label1, input[&label1]));
                    next_add.push((label2, input[&label2]));
                    all_at = false;
                    graph.add_node_and_links(label, [label1, label2]);
                }
            }
        }
        if all_at {
            break;
        }
        current = next_add;
    }
    for label in graph.bottom_up() {
        match input[&label] {
            Instruction::At(_, _) => (),
            Instruction::From(from_label, dist) => {
                let start = vals[&from_label];
                let res = (start.0 + dist.0, start.1 + dist.1);
                vals.insert(label, res);
            }
            Instruction::Between(label1, label2) => {
                let c1 = vals[&label1];
                let c2 = vals[&label2];
                let res = ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2);
                vals.insert(label, res);
            }
        }
    }
    vals[&find_label]
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input)
}

pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    let shovel = coords_for_label(input, Label::from_str("SHOVEL").unwrap());
    format!("{},{}", shovel.0, shovel.1)
}
pub fn part_2(
    input: InputPart2,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart2 {
    let dpkr = coords_for_label(input, Label::from_str("DPKR").unwrap());
    let x = (dpkr.0 - 323, dpkr.1 + 99);
    format!("{},{}", x.0, x.1)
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
        Example::Value(EXAMPLE_1_ANS.to_string()),
        Example::Value(EXAMPLE_2_ANS.to_string()),
    );
    Box::new(sol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shovel() {
        let label = Label::from_str("SHOVEL").unwrap();
        let ts = label.to_string();
        assert!(ts == "SHOVEL")
    }

    #[test]
    fn test_label() {
        let label = Label::from_str("BC").unwrap();
        let ts = label.to_string();
        assert!(ts == "BC")
    }
}
