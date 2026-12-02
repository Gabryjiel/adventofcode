use std::collections::HashMap;

use aoc2026::read_input;

fn main() {
    let input = read_input(2);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn task_a(input: &str) -> i64 {
    let mut distance: i64 = 0;
    let mut current = 0;
    let positions = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    for character in input.trim().chars() {
        let next = positions.get(&character).expect("Position should exist");

        distance += if current < *next {
            *next - current
        } else {
            5 - current + 1 + next
        };

        current = *next;
    }

    return distance;
}

fn task_b(input: &str) -> i64 {
    let mut distance: i64 = 0;
    let mut current = 0;
    let positions = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let sort_order = HashMap::from([('r', 0), ('v', 1), ('b', 2), ('g', 3), ('y', 4), ('o', 5)]);

    let mut characters = input.trim().chars().collect::<Vec<_>>();
    characters.sort_by(|a, b| {
        let a_index = sort_order.get(&a).expect("Position should exist");
        let b_index = sort_order.get(&b).expect("Position should exist");

        a_index.cmp(b_index)
    });

    for character in characters {
        let next = positions.get(&character).expect("Position should exist");

        if current < *next {
            distance += *next - current;
        } else {
            distance += 5 - current + 1 + next
        }

        current = *next;
    }

    return distance;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_a_example_1() {
        let input = "roygbv";
        let result = task_a(input);
        assert_eq!(result, 11);
    }

    #[test]
    fn task_a_example_2() {
        let input = "vbgyor";
        let result = task_a(input);
        assert_eq!(result, 30);
    }

    #[test]
    fn task_a_example_3() {
        let input = "vvvvvv";
        let result = task_a(input);
        assert_eq!(result, 35);
    }

    #[test]
    fn task_b_example_1() {
        let input = "vrvbvg";
        let result = task_b(input);
        assert_eq!(result, 33);
    }

    #[test]
    fn task_b_example_2() {
        let input = "groovyyoyo";
        let result = task_b(input);
        assert_eq!(result, 55);
    }

    #[test]
    fn task_b_example_3() {
        let input = "roygbvroygbvroygbv";
        let result = task_b(input);
        assert_eq!(result, 103);
    }
}
