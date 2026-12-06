#![feature(test)]

extern crate test;

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use utils::parsing::parse_lines;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!(
        "part two solution: {},{}",
        part_two_solution.0, part_two_solution.1
    );
}

struct NumberedID(usize, usize);

impl PartialEq for NumberedID {
    fn eq(&self, other: &Self) -> bool {
        self.1 == other.1
    }
}

impl Eq for NumberedID {}

impl PartialOrd for NumberedID {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for NumberedID {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.1.cmp(&other.1)
    }
}

fn parse_line(input: &str) -> (usize, Vec<usize>) {
    let mut sections = input.split("-");
    let id = sections.next().unwrap().parse().unwrap();
    let connections = sections
        .next()
        .unwrap()
        .split(",")
        .map(|s| s.parse().unwrap())
        .collect();

    (id, connections)
}

fn get_connections(input: &str) -> Vec<Vec<usize>> {
    let lines: Vec<String> = parse_lines(input);

    let mut connections = Vec::new();

    for line in lines {
        let parse_result = parse_line(line.as_str());

        for other in parse_result.1.iter() {
            while connections.len() <= *other.max(&parse_result.0) {
                connections.push(vec![]);
            }

            if !connections[*other].contains(&parse_result.0) {
                connections[*other].push(parse_result.0);
            }
        }

        connections[parse_result.0].extend(parse_result.1);
    }

    connections
}

fn part_one(input: &str) -> usize {
    let connections = get_connections(input);

    // find a corner or edge
    let (corner_id, _) = connections
        .iter()
        .enumerate()
        .find(|(_, v)| v.len() == 2 || v.len() == 3)
        .unwrap();

    let mut distances = vec![0usize; connections.len()];

    // structure to prioritize edges closer to the edge
    let mut queue: BinaryHeap<Reverse<NumberedID>> = BinaryHeap::new();

    distances[corner_id] = 1;
    queue.push(Reverse(NumberedID(corner_id, 1)));

    while let Some(Reverse(NumberedID(id, distance))) = queue.pop() {
        let connected = &connections[id];

        for c in connected {
            if distances[*c] == 0 {
                distances[*c] = if connections[*c].len() < 4 {
                    1
                } else {
                    distance + 1
                };

                queue.push(Reverse(NumberedID(*c, distances[*c])));
            }
        }
    }

    distances
        .iter()
        .enumerate()
        .max_by(|x, y| x.1.cmp(y.1))
        .unwrap()
        .0
}

// needed because the test case has different targets than the actual input
#[allow(clippy::type_complexity)]
fn get_targets(
    connections: &[Vec<usize>],
) -> ((usize, usize), (usize, usize), (usize, usize), usize) {
    if connections.len() < 20 {
        // test case
        ((11, 20), (10, 22), (12, 20), 7)
    } else {
        // input
        ((47, 30), (29, 59), (56, 35), 2026)
    }
}

fn part_two(input: &str) -> (usize, usize) {
    let connections = get_connections(input);

    // find a corner
    let (corner_id, _) = connections
        .iter()
        .enumerate()
        .find(|(_, v)| v.len() == 2)
        .unwrap();

    let mut coordinates: Vec<Option<(usize, usize)>> = vec![None; connections.len()];
    coordinates[corner_id] = Some((0, 0));

    let mut working = connections[corner_id][0];
    coordinates[working] = Some((1, 0));

    let mut working_row = Vec::new();
    working_row.push(corner_id);
    working_row.push(working);

    // fill bottom row
    while connections[working].len() == 3 {
        let next = *connections[working]
            .iter()
            .find(|&&c| connections[c].len() < 4 && coordinates[c].is_none())
            .unwrap();
        coordinates[next] = Some((coordinates[working].unwrap().0 + 1, 0));
        working = next;
        working_row.push(working);
    }

    let grid_size = working_row.len();

    // fill rest of rows
    loop {
        let mut new_row = Vec::new();

        for id in working_row.iter() {
            let coord = coordinates[*id].unwrap();
            let next = *connections[*id]
                .iter()
                .find(|&&c| coordinates[c].is_none())
                .unwrap();

            new_row.push(next);
            coordinates[next] = Some((coord.0, coord.1 + 1));
        }

        working_row = new_row;

        if connections[working_row[0]].len() == 2 {
            break;
        }
    }

    let (reference1, reference2, reference3, final_id) = get_targets(&connections);

    type Transformation = fn(Vec<Option<(usize, usize)>>, usize) -> Vec<Option<(usize, usize)>>;

    let f: Transformation = flip_grid;
    let r: Transformation = rotate_grid;

    // https://proofwiki.org/wiki/Definition:Symmetry_Group_of_Square
    let d4 = vec![
        vec![],
        vec![f],
        vec![r],
        vec![r, f],
        vec![r, r],
        vec![r, r, f],
        vec![r, r, r],
        vec![r, r, r, f],
    ];

    for symmetry in d4 {
        let mut grid = coordinates.clone();
        for function in symmetry {
            grid = function(grid, grid_size);
        }

        if let Some(c) = transform_grid(grid, reference1, reference2, reference3, final_id) {
            return c;
        }
    }

    panic!("No match found")
}

// Computes the transformation to align reference1
// if everything lines up after the transformation, return the coordinates of the target id
fn transform_grid(
    grid: Vec<Option<(usize, usize)>>,
    reference1_pos: (usize, usize),
    reference2_pos: (usize, usize),
    reference3_pos: (usize, usize),
    target_id: usize,
) -> Option<(usize, usize)> {
    let a1 = grid[1].unwrap();

    let translate =
        |(x, y): (usize, usize)| (x + reference1_pos.0 - a1.0, y + reference1_pos.1 - a1.1);

    if translate(grid[2].unwrap()) != reference2_pos {
        return None;
    }

    if translate(grid[3].unwrap()) != reference3_pos {
        return None;
    }

    Some(translate(grid[target_id].unwrap()))
}

// counter clockwise
fn rotate_grid(grid: Vec<Option<(usize, usize)>>, grid_size: usize) -> Vec<Option<(usize, usize)>> {
    let mut output = Vec::with_capacity(grid.len());
    for e in grid {
        if let Some((x, y)) = e {
            output.push(Some((grid_size - 1 - y, x)));
        } else {
            output.push(None);
        }
    }

    output
}

fn flip_grid(grid: Vec<Option<(usize, usize)>>, grid_size: usize) -> Vec<Option<(usize, usize)>> {
    let mut output = Vec::with_capacity(grid.len());
    for e in grid {
        if let Some((x, y)) = e {
            output.push(Some((grid_size - x - 1, y)));
        } else {
            output.push(None);
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 6,
            input => 849,
        }
    );

    test_and_bench!(
        part_two {
            given_p1_1 => (12, 22),
            input => (35, 39),
        }
    );
}
