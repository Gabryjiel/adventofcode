use std::collections::{HashSet, VecDeque};

use aoc2026::read_input;

fn main() {
    let input = read_input(5);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn parse_commands(input: &str) -> Vec<String> {
    input
        .split_whitespace()
        .map(|x| x.replace(['[', ']'], ""))
        .collect()
}

fn str_to_int(input: &str) -> i64 {
    match input.parse() {
        Err(err) => panic!("Parsing error: {input} {err:?}"),
        Ok(x) => x,
    }
}

fn to_octal(value: i64) -> i64 {
    let tmp = format!("{value:o}");
    str_to_int(&tmp)
}

fn replace(value: i64, cmd: &str) -> i64 {
    let tmp = format!("{value}");
    let c = cmd.split_once("->");

    match c {
        Some((a, b)) => {
            let tmp2 = tmp.replace(a, b);
            str_to_int(&tmp2)
        }
        None => panic!("Invalid args {cmd}"),
    }
}

fn process_step(value: i64, step: &str) -> i64 {
    match step {
        "oct" => to_octal(value),
        "bksp" => value / 10,
        cmd if cmd.starts_with("*") => value * str_to_int(&cmd[1..]),
        cmd if cmd.starts_with("/") => value / str_to_int(&cmd[1..]),
        cmd if cmd.contains("->") => replace(value, cmd),
        cmd if !cmd.is_empty() => value * 10 + str_to_int(cmd),
        _ => panic!("Unknown step"),
    }
}

fn task_a(input: &str) -> i64 {
    let commands = parse_commands(input);
    let mut possibilities: HashSet<i64> = HashSet::from([0]);
    let mut queue: VecDeque<(usize, i64)> = VecDeque::from([(0, 0)]);

    while !queue.is_empty() {
        let element = match queue.pop_front() {
            Some(x) => x,
            None => panic!("Unknown value in queue"),
        };

        if element.0 == 3 {
            continue;
        }

        for cmd in &commands {
            let new_element = (element.0 + 1, process_step(element.1, cmd));

            if possibilities.insert(new_element.1) {
                queue.push_back(new_element);
            }
        }
    }

    possibilities.iter().sum()
}

fn task_b(input: &str) -> i64 {
    let commands = parse_commands(input);
    let mut possibilities: HashSet<i64> = HashSet::from([0]);
    let mut queue: VecDeque<i64> = VecDeque::from([0]);

    while !queue.is_empty() {
        let element = match queue.pop_front() {
            Some(x) => x,
            None => panic!("Unknown value in queue"),
        };

        for cmd in &commands {
            let new_element = process_step(element, cmd);

            if new_element > 9999 {
                continue
            } else if possibilities.insert(new_element) {
                queue.push_back(new_element);
            }
        }
    }

    possibilities.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_example;

    #[test]
    fn task_a_example_1() {
        let input = read_example(5);
        assert_eq!(task_a(&input), 4268);
    }

    #[test]
    fn task_b_example_1() {
        let input = read_example(5);
        assert_eq!(task_b(&input), 35332647);
    }
}
