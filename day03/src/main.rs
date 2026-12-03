#![feature(test)]

extern crate test;

use utils::parsing::get_grid;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

fn part_one(input: &str) -> usize {
    let grid = get_grid(input);
    let size_x = grid.len();
    let size_y = grid[0].len();

    let mut square_count = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let distance_edge_y = size_y - y - 1;
            let distance_edge_x = size_x - x - 1;
            let max_square_size = std::cmp::min(distance_edge_y, distance_edge_x);

            for size in 1..=max_square_size {
                let to_check = [
                    c,
                    grid[y][x + size],
                    grid[y + size][x],
                    grid[y + size][x + size],
                ];

                if to_check.iter().all(|&c| c == '#') {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

fn part_two(input: &str) -> usize {
    let grid = get_grid(input);
    let size_x = grid.len();
    let size_y = grid[0].len();

    let mut square_count = 0;

    for (y1, row1) in grid.iter().enumerate() {
        for (x1, _) in row1.iter().enumerate() {
            for (y2, row2) in grid.iter().enumerate().skip(y1) {
                for (x2, _) in row2.iter().enumerate().skip(x1 + 1) {
                    if y1 + x1 < y2 || x2 + y1 < x1 || y1 + x2 < y2 || x2 + y2 < x1 {
                        continue;
                    }

                    let to_check_coords = [
                        (x1, y1),
                        (x2, y2),
                        (y1 + x1 - y2, x2 + y1 - x1),
                        (y1 + x2 - y2, x2 + y2 - x1),
                    ];

                    if to_check_coords
                        .into_iter()
                        .all(|(x, y)| x < size_x && y < size_y && grid[y][x] == '#')
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 1,
            given_p1_2 => 1,
            given_p1_3 => 1,
            given_p1_4 => 1,
            given_p1_5 => 2,
            given_p1_6 => 2,
            given_p1_7 => 2,
            given_p1_8 => 2,
            given_p1_9 => 5,
            given_p1_10 => 30,
            input => 322,
        }
    );

    test_and_bench!(
        part_two {
            given_p2_1 => 1,
            given_p2_2 => 1,
            given_p2_3 => 1,
            given_p2_4 => 1,
            given_p2_5 => 6,
            given_p2_6 => 6,
            given_p2_7 => 5,
            given_p2_8 => 196,
            input => 1281,
        }
    );
}
