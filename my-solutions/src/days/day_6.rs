use core::num;
use rudvent_lib::solution::execution::{
    EmptyUserMonitor, EmptyUserParams, Example, RunParams, RuntimeMonitor,
};
use rudvent_lib::solution::{SolutionBuilder, StructSolutionBuilder};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

// Update these types to reflect the types you want to use to solve the problems. These
// can be simple types (u64), integers, or your own types
type InputPart1 = Graph;
type OutputPart1 = usize;
type InputPart2 = InputPart1;
type OutputPart2 = String;

// These constants hold the answer for the examples, they are used to test your code
const EXAMPLE_1_ANS: OutputPart1 = 6;
const EXAMPLE_2_ANS: &str = "12,22";

// This currently only the information about whether the run is an example or not. It may be augmented
type UserParams = EmptyUserParams;
type UserMonitor = EmptyUserMonitor;

pub struct Graph {
    pub links: BTreeMap<usize, Vec<usize>>,
}

// This function is called to prepare the input for part 1
pub fn prepare(input: String) -> InputPart1 {
    let mut links = BTreeMap::new();
    for line in input.lines() {
        let (f, s) = line.split_once("-").unwrap();
        let start = f.parse().unwrap();
        for end_str in s.split(",") {
            let end = end_str.parse().unwrap();
            links.entry(start).or_insert(Vec::new()).push(end);
            links.entry(end).or_insert(Vec::new()).push(start);
        }
    }

    Graph { links }
}

fn edge_distances(input: &InputPart1) -> BTreeMap<usize, i32> {
    let mut edge_distances = BTreeMap::new();
    for (node, links) in &input.links {
        assert!(links.len() <= 4);
        if links.len() <= 3 {
            edge_distances.insert(*node, 0);
        }
    }
    while edge_distances.len() < input.links.len() {
        let mut new_edges = BTreeMap::new();
        for (n, d) in &edge_distances {
            for link in &input.links[n] {
                if !edge_distances.contains_key(link) {
                    new_edges.insert(*link, d + 1);
                }
            }
        }
        edge_distances.append(&mut new_edges);
    }
    edge_distances
}

// Implement your solution for part 1 here
pub fn part_1(
    input: InputPart1,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart1 {
    let edges = edge_distances(&input);
    *edges.iter().max_by_key(|kv| kv.1).unwrap().0
}

#[derive(Debug, Copy, Clone)]
enum Fill {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Copy, Clone)]
struct PointState {
    dir: Fill,
    has_turned: bool,
    last_node: (usize, (i32, i32)),
}

impl PointState {
    fn default_down(last_node: (usize, (i32, i32))) -> Self {
        PointState {
            dir: Fill::Down,
            has_turned: false,
            last_node,
        }
    }

    fn default_right(last_node: (usize, (i32, i32))) -> Self {
        PointState {
            dir: Fill::Right,
            has_turned: false,
            last_node,
        }
    }
}

fn next_point(
    graph: &Graph,
    coords: &Coords,
    edge_distance: &BTreeMap<usize, i32>,
    state: PointState,
) -> Option<PointState> {
    let last_links = &graph.links[&state.last_node.0];
    let last_level = edge_distance[&state.last_node.0];
    let link_levels: Vec<(usize, i32)> = last_links
        .iter()
        .map(|link| (*link, edge_distance[link]))
        .collect();
    let num_diffs = link_levels
        .iter()
        .map(|(_, k)| k)
        .collect::<BTreeSet<_>>()
        .len();
    let is_corner = {
        if link_levels.len() == 2 {
            true
        } else if link_levels.len() == 3 {
            false
        } else {
            // Corners have neighbours the same height and the levels below. This should
            // disambiguate the centre but it might need checking
            num_diffs == 2
        }
    };
    let mut turn = false;
    let mut dir = &state.dir;
    if is_corner {
        // If we've already done one turn, we don't need to do another
        if state.has_turned {
            return None;
        }
        turn = true;
        dir = match state.dir {
            Fill::Right => &Fill::Down,
            Fill::Left => todo!(),
            Fill::Up => todo!(),
            Fill::Down => &Fill::Right,
        };
    }

    let next: Vec<&(usize, i32)> = link_levels
        .iter()
        .filter(|(node, level)| level == &last_level && !coords.contains_key(node))
        .collect();
    //println!("{:?}", next);
    if next.is_empty() {
        return None;
    } else if next.len() > 1 {
        panic!("Shouldn't have found more than one neighbour at the same level");
    }
    let next_node = next[0].0;
    match dir {
        Fill::Right => {
            let n = (next_node, (state.last_node.1.0, state.last_node.1.1 + 1));
            Some(PointState {
                last_node: n,
                has_turned: turn | state.has_turned,
                dir: *dir,
            })
        }
        Fill::Left => todo!(),
        Fill::Up => todo!(),
        Fill::Down => {
            let n = (next_node, (state.last_node.1.0 + 1, state.last_node.1.1));
            Some(PointState {
                last_node: n,
                has_turned: turn | state.has_turned,
                dir: *dir,
            })
        }
    }
}

#[derive(Default, Debug)]
struct Coords {
    nodes: BTreeMap<usize, (i32, i32)>,
    coords: BTreeMap<(i32, i32), usize>,
}

impl Coords {
    fn contains_key(&self, node: &usize) -> bool {
        self.nodes.contains_key(node)
    }

    fn insert(&mut self, node: usize, coords: (i32, i32)) {
        if let Some(res) = self.nodes.get(&node) {
            if res == &coords {
                panic!(
                    "Trying to insert: {}->{:?} which already exists",
                    node, coords
                );
            } else {
                panic!(
                    "Trying to insert: {} ->{:?} which is under {:?}",
                    node, coords, res
                );
            }
        }

        if let Some(res) = self.coords.get(&coords) {
            if res == &node {
                panic!(
                    "Trying to insert: {}->{:?} which already exists",
                    node, coords
                );
            } else {
                panic!(
                    "Trying to insert: {} ->{:?} which is under {:?}",
                    node, coords, res
                );
            }
        }
        self.nodes.insert(node, coords);
        self.coords.insert(coords, node);
    }

    fn get_coords(&self, node: &usize) -> Option<&(i32, i32)> {
        self.nodes.get(node)
    }

    fn get_node(&self, coords: &(i32, i32)) -> Option<&usize> {
        self.coords.get(coords)
    }

    fn len(&self) -> usize {
        self.nodes.len()
    }
}

/// Get the only unmapped neighbour to the node, panics if there is not exactly one
fn get_single_unmapped(graph: &Graph, coords: &Coords, node_coords: (i32, i32)) -> usize {
    // This is really ugly. It should be replaced by maintaining a bijective coord mapping
    let node_id = coords.get_node(&node_coords).unwrap();
    let links = &graph.links[node_id];
    let unmapped: Vec<&usize> = links.iter().filter(|n| !coords.contains_key(n)).collect();
    if unmapped.len() != 1 {
        panic!("Should have only found one node");
    } else {
        *unmapped[0]
    }
}

// If the puzzle requires a different input for part 2, this function can be updated
pub fn prepare_2(input: String) -> InputPart2 {
    prepare(input)
}

fn make_coords(input: &InputPart1, edge_distance: BTreeMap<usize, i32>) -> Coords {
    let mut coords = Coords::default();
    let start = input
        .links
        .iter()
        .find(|(node, links)| links.len() == 2)
        .unwrap();
    coords.insert(*start.0, (0, 0));
    let mut down = PointState::default_down((start.1[0], (1, 0)));
    let mut right = PointState::default_right((start.1[1], (0, 1)));
    coords.insert(down.last_node.0, down.last_node.1);
    coords.insert(right.last_node.0, right.last_node.1);
    while let Some(new_node) = next_point(input, &coords, &edge_distance, down) {
        //println!("Inserting down {:?}", new_node.last_node);
        down = new_node;
        coords.insert(new_node.last_node.0, new_node.last_node.1);
    }
    while let Some(new_node) = next_point(input, &coords, &edge_distance, right) {
        //println!("Inserting right {:?}", new_node.last_node);
        right = new_node;
        coords.insert(new_node.last_node.0, new_node.last_node.1);
    }
    let mut i = 1;
    while coords.len() < input.links.len() {
        let start = get_single_unmapped(input, &coords, (i, i - 1));
        // This should be the corner of the next layer
        coords.insert(start, (i, i));
        // Check whether we've just put the middle value in
        if coords.len() == input.links.len() {
            break;
        }
        let down_coord = (i + 1, i);
        let right_coord = (i, i + 1);
        let start_down = get_single_unmapped(input, &coords, (i + 1, i - 1));
        let start_right = get_single_unmapped(input, &coords, (i - 1, i + 1));
        coords.insert(start_down, down_coord);
        coords.insert(start_right, right_coord);
        let mut down = PointState::default_down((start_down, down_coord));
        let mut right = PointState::default_right((start_right, right_coord));
        while let Some(new_node) = next_point(input, &coords, &edge_distance, down) {
            //println!("Inserting down {:?}", new_node.last_node);
            down = new_node;
            coords.insert(new_node.last_node.0, new_node.last_node.1);
        }
        while let Some(new_node) = next_point(input, &coords, &edge_distance, right) {
            //println!("Inserting right {:?}", new_node.last_node);
            right = new_node;
            coords.insert(new_node.last_node.0, new_node.last_node.1);
        }
        i += 1;
    }

    coords
}

fn matrix_mult(a: [[i32; 3]; 3], b: [[i32; 3]; 3]) -> [[i32; 3]; 3] {
    let mut out = [[0; 3], [0; 3], [0; 3]];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                out[i][j] += a[i][k] * b[k][j]
            }
        }
    }
    out
}

fn transform_vec(a: [[i32; 3]; 3], v: [i32; 3]) -> [i32; 3] {
    let mut out = [0; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i] += a[i][j] * v[j];
        }
    }
    out
}

pub fn part_2(
    input: InputPart2,
    _run_parameter: &RunParams<UserParams>,
    _monitor: Arc<Mutex<RuntimeMonitor<EmptyUserMonitor>>>,
) -> OutputPart2 {
    let (test_id, constraints) = {
        if _run_parameter.is_example {
            let cons = BTreeMap::from_iter([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
            (7usize, cons)
        } else {
            let cons = BTreeMap::from_iter([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
            (2026usize, cons)
        }
    };
    let edges = edge_distances(&input);
    let coords = make_coords(&input, edges);
    // We're going to treat these as matrices. MX = Y. X is "our" space, and Y is the transformed space
    // so we need to calculate the transform M = Y X_inv. The hardest bit is X_inv which we'll get
    // from our points
    //      | x1 x2 x3 |
    // X =  | y1 y2 y3 |
    //      | 1  1  1  |
    let x_cons = constraints
        .keys()
        .map(|n| *coords.get_coords(n).unwrap())
        .collect::<Vec<_>>();

    let ((x1, y1), (x2, y2), (x3, y3)) = (x_cons[0], x_cons[1], x_cons[2]);
    let x = [[x1, x2, x3], [y1, y2, y3], [1, 1, 1]];
    // Calculate the determinant
    let d = x1 * (y2 - y3) + x2 * (y3 - y1) + x3 * (y1 - y2);
    assert!(d != 0, "Points are all colinear");
    let x_adj = [
        [y2 - y3, x3 - x2, x2 * y3 - x3 * y2],
        [y3 - y1, x1 - x3, x3 * y1 - x1 * y3],
        [y1 - y2, x2 - x1, x1 * y2 - x2 * y1],
    ];
    // Make a result matrix y out of the transformed coordinate
    //      | u1 u2 u3 |
    // Y =  | v1 v2 v3 |
    //      | 1  1  1  |
    let y_cons = constraints.values().collect::<Vec<_>>();
    let ((u1, v1), (u2, v2), (u3, v3)) = (*y_cons[0], *y_cons[1], *y_cons[2]);
    let y = [[u1, u2, u3], [v1, v2, v3], [1, 1, 1]];
    // x_inv is the 1/d X_adj but we'll save that step for after in case it doesn't divide
    let m_prime = matrix_mult(y, x_adj);
    // Test it with the first constraints
    let trans = transform_vec(m_prime, [x1, y1, 1]);
    println!("{m_prime:?}");
    let expected = [u1, v1, 1];
    assert!(trans == [u1 * d, v1 * d, d]);

    let x_test_id = coords.get_coords(&test_id).unwrap();
    let trans_test_id = transform_vec(m_prime, [x_test_id.0, x_test_id.1, 1]);
    //assert!(transform_vec(k, v))

    let result = (trans_test_id[0] / d, trans_test_id[1] / d);
    format!("{},{}", result.0, result.1)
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
        Example::Value(EXAMPLE_2_ANS.to_string()),
    );
    Box::new(sol)
}
