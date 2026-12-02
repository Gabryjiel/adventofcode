use aoc2026::read_input;

fn main() {
    let input = read_input(2);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn wheel_position(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("Unknown color: {other:?}"),
    }
}

fn step_distance(current: usize, next: usize) -> usize {
    if current < next {
        next - current
    } else {
        6 - current + next
    }
}

fn total_distance(colors: impl IntoIterator<Item = char>) -> usize {
    let mut distance: usize = 0;
    let mut current = 0;

    for character in colors {
        let next = wheel_position(character);
        distance += step_distance(current, next);
        current = next;
    }

    distance
}

fn task_a(input: &str) -> usize {
    total_distance(input.trim().chars())
}

fn sort_rank(color: char) -> usize {
    match wheel_position(color) {
        0 => 0,
        position => 6 - position,
    }
}

fn task_b(input: &str) -> usize {
    let mut colors = input.trim().chars().collect::<Vec<_>>();
    colors.sort_by_key(|&color| sort_rank(color));
    total_distance(colors)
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
