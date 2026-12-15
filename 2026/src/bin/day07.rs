use std::collections::HashMap;

use aoc2026::{read_input, str_to_int};

fn main() {
    let input = read_input(7);
    println!("task a: {}", task_a(&input));
    println!("task b: {}", task_b(&input));
}

#[derive(Debug)]
enum LocationDescription {
    Coordinates(i32, i32),
    Delta(i32, i32, String),
    Between(String, String),
}

fn parse_input(input: &str) -> HashMap<String, LocationDescription> {
    let mut map: HashMap<String, LocationDescription> = HashMap::new();

    for line in input.lines() {
        match line {
            x if x.contains("between") => {
                let words: Vec<&str> = x.split(" ").collect();
                let name = String::from(words[0]);
                let start = String::from(words[3]);
                let end = String::from(words[5]);
                map.insert(name, LocationDescription::Between(start, end));
            }
            x if x.contains("is at") => {
                let words: Vec<&str> = x.split(" ").collect();
                let name = String::from(words[0]);
                let coords = words[3].split_once(',').expect("Invalid parsing");
                let start = str_to_int(coords.0);
                let end = str_to_int(coords.1);
                map.insert(name, LocationDescription::Coordinates(start, end));
            }
            x if x.contains("from") => {
                let words: Vec<&str> = x.split(" ").collect();
                let name = String::from(words[0]);
                let coords = words[2].split_once(',').expect("Invalid parsing");
                let relative_to = String::from(words[4]);
                let start = str_to_int(coords.0);
                let end = str_to_int(coords.1);
                map.insert(name, LocationDescription::Delta(start, end, relative_to));
            }
            _ => panic!("Unknown location description"),
        };
    }

    map
}

fn calculate_location(name: &str, map: &HashMap<String, LocationDescription>) -> (i32, i32) {
    println!("asd {name}");
    let location = map
        .get(name)
        .expect("No such location in map");

    match location {
        LocationDescription::Between(a, b) => {
            let location_a = calculate_location(a, map);
            let location_b = calculate_location(b, map);
            let x = (location_a.0 + location_b.0) / 2;
            let y = (location_a.1 + location_b.1) / 2;
            (x, y)
        }
        LocationDescription::Coordinates(x, y) => (*x, *y),
        LocationDescription::Delta(x, y, relative_to) => {
            let location_a = calculate_location(relative_to, map);
            let x = location_a.0 + x;
            let y = location_a.1 + y;
            (x, y)
        }
    }
}

fn task_a(input: &str) -> String {
    let map = parse_input(input);
    let (x, y) = calculate_location("SHOVEL", &map);
    format!("{x},{y}")
}

fn task_b(input: &str) -> String {
    let map = parse_input(input);
    let (x, y) = calculate_location("X", &map);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_example;

    #[test]
    fn task_a_example_1() {
        let input = read_example(7);
        assert_eq!(task_a(&input), "10185,13797");
    }
}
