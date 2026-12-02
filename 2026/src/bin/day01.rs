use std::collections::HashMap;
use aoc2026::read_input;

fn main() {
    let input = read_input(1);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn task_a(input: &str) -> i64 {
    let mut hashmap: HashMap<&str, usize> = HashMap::new();

    for id in input.lines() {
        hashmap
            .entry(id)
            .and_modify(|entry| *entry += 1)
            .or_insert(1);
    }

    let mut collected_hash_map = hashmap.iter().collect::<Vec<_>>();
    collected_hash_map.sort_by(|a, b| b.1.cmp(a.1).then_with(|| b.0.cmp(a.0)));

    collected_hash_map
        .iter()
        .take(3)
        .map(|x| x.0.parse::<i64>().expect("Should been integer string"))
        .product()
}

fn task_b(input: &str) -> i64 {
    let mut hashmap: HashMap<&str, usize> = HashMap::new();

    for id in input.lines() {
        hashmap
            .entry(id)
            .and_modify(|entry| *entry += 1)
            .or_insert(1);
    }

    let mut collected_hash_map = hashmap.iter().collect::<Vec<_>>();
    collected_hash_map.sort_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)));

    collected_hash_map
        .iter()
        .take(3)
        .map(|x| x.0.parse::<i64>().expect("Should be integer string"))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_example;

    #[test]
    fn task_a_example() {
        let input = read_example(1);
        let result = task_a(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn task_b_example() {
        let input = read_example(1);
        let result = task_b(&input);
        assert_eq!(result, 193050);
    }
}
