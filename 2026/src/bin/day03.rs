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

fn create_pairs(row: &Vec<usize>) -> Vec<(usize, usize)> {
    let mut result = vec![];

    for i in 0..row.len() {
        for j in i + 1..row.len() {
            result.push((row[i], row[j]));
        }
    }

    result
}

fn does_exist_in_trees(trees: &Vec<Vec<usize>>, y: usize, x: usize) -> bool {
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

        let pairs = create_pairs(current_row);

        for pair in pairs {
            let distance = pair.1 - pair.0;
            let bottom_row = row + distance;

            if does_exist_in_trees(&trees, row, pair.0)
                && does_exist_in_trees(&trees, row, pair.1)
                && does_exist_in_trees(&trees, bottom_row, pair.0)
                && does_exist_in_trees(&trees, bottom_row, pair.1)
            {
                count += 1
            }
        }
    }

    count
}

fn task_b(input: &str) -> usize {
    let trees = parse_into_trees(input);
    let mut count = 0;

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
        let example = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(task_b(example), 196);
    }
}
