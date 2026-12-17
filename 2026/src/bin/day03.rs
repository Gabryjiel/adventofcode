use aoc2026::{grid::Grid, read_input};

fn main() {
    let input = read_input(3);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn task_a(input: &str) -> usize {
    let grid = Grid::parse(input);
    let mut by_row: Vec<Vec<usize>> = vec![Vec::new(); grid.height()];

    for (x, y) in grid.find_all(|&c| c == '#') {
        by_row[y].push(x);
    }

    let mut count = 0;

    for (y, row) in by_row.iter().enumerate() {
        for (i, &x1) in row.iter().enumerate() {
            for &x2 in &row[i + 1..] {
                let y3 = y + (x2 - x1);
                if grid.get(x1, y3) == Some(&'#') && grid.get(x2, y3) == Some(&'#') {
                    count += 1;
                }
            }
        }
    }

    count
}

fn task_b(input: &str) -> usize {
    let grid = Grid::parse(input);
    let trees = grid.find_all(|&c| c == '#');
    let mut count = 0;

    for &(x1, y1) in &trees {
        count += trees
            .iter()
            .filter(|&&(x2, y2)| x2 > x1 && y2 >= y1)
            .filter(|&&(x2, y2)| {
                let (dx, dy) = ((x2 - x1) as isize, (y2 - y1) as isize);
                let (x2, y2) = (x2 as isize, y2 as isize);

                let (x3, y3) = (x2 - dy, y2 + dx);
                let (x4, y4) = (x3 - dx, y3 - dy);

                grid.get_signed(x3, y3) == Some(&'#') && grid.get_signed(x4, y4) == Some(&'#')
            })
            .count();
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
