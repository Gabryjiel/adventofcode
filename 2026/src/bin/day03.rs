use aoc2026::read_input;

fn main() {
    let input = read_input(3);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn parse_into_trees(input: &str) -> Vec<Vec<usize>> {
    let mut trees: Vec<Vec<usize>> = Vec::new();

    for (row_index, line) in input.lines().enumerate() {
        trees.push(Vec::new());

        for (col_index, character) in line.chars().enumerate() {
            if character == '#' {
                trees[row_index].push(col_index);
            }
        }
    }

    trees
}

fn create_pairs_in_the_same_row(row: &[usize]) -> Vec<(usize, usize)> {
    let mut result = vec![];

    for i in 0..row.len() {
        for j in i + 1..row.len() {
            result.push((row[i], row[j]));
        }
    }

    result
}

fn does_exist_in_trees(trees: &[Vec<usize>], y: usize, x: usize) -> bool {
    match trees.get(y) {
        Some(row) => row.contains(&x),
        None => false,
    }
}

fn task_a(input: &str) -> usize {
    let trees = parse_into_trees(input);
    let mut count = 0;

    for row in 0..trees.len() - 1 {
        let current_row = match trees.get(row) {
            Some(x) => x,
            None => panic!("Invalid range"),
        };

        let pairs = create_pairs_in_the_same_row(current_row);

        for pair in pairs {
            let distance = pair.1 - pair.0;
            let bottom_row = row + distance;

            if does_exist_in_trees(&trees, bottom_row, pair.0)
                && does_exist_in_trees(&trees, bottom_row, pair.1)
            {
                count += 1;
            }
        }
    }

    count
}

fn create_pairs_in_right_bottom_part(
    y: &usize,
    x: &usize,
    trees: &[Vec<usize>],
) -> Vec<(usize, usize)> {
    let mut result = Vec::new();

    for row_index in *y..trees.len() - 1 {
        let row = match trees.get(row_index) {
            Some(x) => x,
            None => continue,
        };

        for column_index in *x + 1..trees.len() {
            if row.contains(&column_index) {
                result.push((row_index, column_index));
            }
        }
    }

    result
}

fn task_b(input: &str) -> usize {
    let trees = parse_into_trees(input);
    let mut count = 0;

    for y1 in 0..trees.len() - 1 {
        let current_row = match trees.get(y1) {
            Some(x) => x,
            None => panic!("Invalid tree range"),
        };

        for x1 in current_row {
            let pairs = create_pairs_in_right_bottom_part(&y1, x1, &trees);

            for (y2, x2) in pairs {
                let delta_x = match x2.checked_sub(*x1) {
                    Some(x) => x,
                    None => continue,
                };

                let delta_y = match y2.checked_sub(y1) {
                    Some(x) => x,
                    None => continue,
                };

                let y3 = y2 + delta_x;
                let x3 = match x2.checked_sub(delta_y) {
                    Some(x) => x,
                    None => continue,
                };

                let y4 = match y3.checked_sub(delta_y) {
                    Some(x) => x,
                    None => continue,
                };

                let x4 = match x3.checked_sub(delta_x) {
                    Some(x) => x,
                    None => continue,
                };

                if does_exist_in_trees(&trees, y3, x3)
                    && does_exist_in_trees(&trees, y4, x4)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_a_example_1() {
        let example1 = vec![
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];

        for map in example1 {
            assert_eq!(task_a(map), 1);
        }
    }

    #[test]
    fn task_a_example_2() {
        let example = vec![
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];

        for map in example {
            assert_eq!(task_a(map), 2);
        }
    }

    #[test]
    fn task_a_example_3() {
        let example = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert_eq!(task_a(example), 5);
    }

    #[test]
    fn task_a_example_4() {
        let example = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(task_a(example), 30);
    }

    #[test]
    fn task_b_example_1() {
        let example = vec![
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ];

        for map in example {
            assert_eq!(task_b(map), 1);
        }
    }

    #[test]
    fn task_b_example_2() {
        let example = vec![
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ];

        for map in example {
            assert_eq!(task_b(map), 6);
        }
    }

    #[test]
    fn task_b_example_3() {
        let example = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        assert_eq!(task_b(example), 5);
    }

    #[test]
    fn task_b_example_4() {
        let example = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        assert_eq!(task_b(example), 196);
    }
}
