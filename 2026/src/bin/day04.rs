use aoc2026::read_input;

fn main() {
    let input = read_input(4);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn matches_period(pattern: &[u8], code: &[u8]) -> bool {
    if pattern.is_empty() {
        return code.is_empty();
    }

    let mut pattern = pattern.to_vec();

    for chunk in code.chunks(pattern.len()) {
        for (&observed, slot) in chunk.iter().zip(&mut pattern) {
            if observed == b'?' {
                continue;
            }
            if *slot == b'?' {
                *slot = observed;
            } else if *slot != observed {
                return false;
            }
        }
    }

    true
}

fn get_minimum_length_pattern(code: &str) -> usize {
    let bytes = code.as_bytes();

    (1..=bytes.len())
        .find(|&period| matches_period(&bytes[..period], bytes))
        .unwrap_or(bytes.len())
}

fn task_a(input: &str) -> usize {
    input
        .lines()
        .map(|line| get_minimum_length_pattern(line))
        .sum()
}

fn task_b(input: &str) -> usize {
    get_minimum_length_pattern(&input.replace('\n', ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_example;

    #[test]
    fn task_a_example_1() {
        let input = read_example(4);
        assert_eq!(task_a(&input), 16);
    }

    #[test]
    fn task_b_example_1() {
        let input = "rro???g?g\n?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(task_b(&input), 16);
    }
}
