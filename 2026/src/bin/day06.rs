use std::collections::{HashMap, HashSet};

use aoc2026::read_input;

fn main() {
    let input = read_input(6);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn str_to_int(input: &str) -> i32 {
    match input.parse() {
        Err(err) => panic!("Parsing error: {input} {err:?}"),
        Ok(x) => x,
    }
}

fn parse_input(input: &str) -> HashMap<i32, HashSet<i32>> {
    let mut set: HashMap<i32, HashSet<i32>> = HashMap::new();

    input
        .lines()
        .map(|line| line.split_once("-"))
        .map(|x| match x {
            Some(o) => o,
            None => panic!("Invalid input syntax"),
        })
        .map(|(id, list)| {
            (
                str_to_int(id),
                list.split(",").map(str_to_int).collect::<HashSet<_>>(),
            )
        })
        .for_each(|(id, list)| {
            for element in &list {
                match set.get_mut(element) {
                    None => {
                        set.insert(*element, HashSet::from([id]));
                    }
                    Some(x) => {
                        x.insert(id);
                    }
                }
            }

            match set.get_mut(&id) {
                Some(x) => {
                    for element in list.iter() {
                        x.insert(*element);
                    }
                }
                None => {
                    set.insert(id, list);
                }
            }
        });

    set
}

fn find_next_grid_element(
    y: usize,
    x: usize,
    grid: &[Vec<i32>],
    set: &HashMap<i32, HashSet<i32>>,
    already_placed_in_grid: &HashSet<i32>,
) -> Option<i32> {
    let mut surroundings: HashSet<i32> = HashSet::new();
    let mut should_be_surrounded_by = 0;
    let positions: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    for (dy, dx) in positions {
        let Some(ny) = y.checked_add_signed(dy) else {
            continue;
        };
        let Some(nx) = x.checked_add_signed(dx) else {
            continue;
        };

        if let Some(row) = grid.get(ny)
            && let Some(element) = row.get(nx)
        {
            should_be_surrounded_by += 1;
            if *element != 0 {
                surroundings.insert(*element);
            }
        }
    }

    let candidates = set
        .iter()
        .filter(|(id, list)| {
            !already_placed_in_grid.contains(id)
                && list.len() == should_be_surrounded_by
                && list
                    .intersection(&surroundings)
                    .collect::<HashSet<_>>()
                    .len()
                    == surroundings.len()
        })
        .collect::<Vec<_>>();

    if !candidates.is_empty() {
        Some(*candidates[0].0)
    } else {
        None
    }
}

fn task_a(input: &str) -> i32 {
    let set = parse_input(input);
    let edge_length = (set.len() as f64).sqrt() as usize;
    let mut grid = vec![vec![0; edge_length]; edge_length];
    let mut already_placed_in_grid: HashSet<i32> = HashSet::new();

    for y in 0..edge_length {
        for x in 0..edge_length {
            match find_next_grid_element(y, x, &grid, &set, &already_placed_in_grid) {
                Some(a) => {
                    already_placed_in_grid.insert(a);
                    grid[y][x] = a;
                }
                None => continue,
            }
        }
    }

    grid[edge_length / 2][edge_length / 2]
}

fn find_in_grid(id: i32, grid: &[Vec<i32>]) -> (usize, usize) {
    let edge_length = grid.len();

    for y in 0..edge_length {
        for x in 0..edge_length {
            if grid[y][x] == id {
                return (y, x);
            }
        }
    }

    panic!("Not found id {id} in grid");
}

fn rotate_grid_left(grid: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let mut new_grid = grid.to_owned();
    let edge_length = grid.len();

    for y in 0..edge_length {
        for x in 0..edge_length {
            new_grid[y][x] = grid[x][edge_length - y - 1];
        }
    }

    new_grid
}

fn flip_grid(grid: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let mut new_grid = grid.to_owned();
    let edge_length = grid.len();

    for y in 0..edge_length {
        for x in 0..edge_length {
            new_grid[y][x] = grid[edge_length - y - 1][x];
        }
    }

    new_grid
}

fn is_grid_in_correct_rotation(grid: &[Vec<i32>]) -> bool {
    let ideal1: (i32, i32) = (30, 47);
    // let ideal2: (i32, i32) = (59, 29);
    let ideal3: (i32, i32) = (35, 56);

    let d13 = (ideal1.0 - ideal3.0, ideal1.1 - ideal3.1);

    let a = find_in_grid(1, grid);
    let b = find_in_grid(3, grid);

    let d1 = (a.0 as i32) - (b.0 as i32);
    let d2 = (a.1 as i32) - (b.1 as i32);

    d1 == d13.0 && d2 == d13.1
}

fn find_corrent_rotation(grid: &[Vec<i32>]) -> Option<Vec<Vec<i32>>> {
    let mut new_grid = grid.to_owned();

    for _ in 0..4 {
        if is_grid_in_correct_rotation(&new_grid) {
            return Some(new_grid);
        }

        let flipped_grid = flip_grid(&new_grid);
        if is_grid_in_correct_rotation(&flipped_grid) {
            return Some(flipped_grid);
        }

        new_grid = rotate_grid_left(&new_grid);
    }

    None
}

fn task_b(input: &str) -> String {
    let set = parse_input(input);
    let edge_length = (set.len() as f64).sqrt() as usize;
    let mut grid = vec![vec![0; edge_length]; edge_length];
    let mut already_placed_in_grid: HashSet<i32> = HashSet::new();

    for y in 0..edge_length {
        for x in 0..edge_length {
            match find_next_grid_element(y, x, &grid, &set, &already_placed_in_grid) {
                Some(a) => {
                    already_placed_in_grid.insert(a);
                    grid[y][x] = a;
                }
                None => continue,
            }
        }
    }

    let new_grid = match find_corrent_rotation(&grid) {
        Some(x) => x,
        None => panic!("Grid not found"),
    };

    let ideal1 = (30, 47);
    let e1 = find_in_grid(1, &new_grid);

    let dy1 = ideal1.0 - e1.0;
    let dx1 = ideal1.1 - e1.1;

    let e2026 = find_in_grid(2026, &new_grid);

    format!("{},{}", e2026.1 + dx1, e2026.0 + dy1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_example;

    #[test]
    fn task_a_example_1() {
        let input = read_example(6);
        assert_eq!(task_a(&input), 6);
    }
}
