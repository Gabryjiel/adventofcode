use aoc2026::read_input;

fn main() {
    let input = read_input(4);
    println!("Task A: {}", task_a(&input));
    println!("Task B: {}", task_b(&input));
}

fn check_pattern(pattern: &str, code: &str) -> bool {
    let mut candidate_pattern = String::from(pattern);

    let mut j = 0;
    while j < code.len() {
        let code_fragment = code
            .chars()
            .skip(j)
            .take(candidate_pattern.len())
            .collect::<String>();

        for k in 0..code_fragment.len() {
            match (
                candidate_pattern.chars().nth(k),
                code_fragment.chars().nth(k),
            ) {
                (Some('?'), Some('?')) => continue,
                (Some(_), Some('?')) => continue,
                (Some('?'), Some(x)) => {
                    let mut new_pattern = String::with_capacity(candidate_pattern.len());
                    new_pattern.push_str(&candidate_pattern[0..k]);
                    new_pattern.push(x);
                    new_pattern.push_str(&candidate_pattern[k + 1..]);
                    candidate_pattern = new_pattern;
                }
                (Some(x), Some(y)) if x == y => continue,
                (Some(_), Some(_)) => return false,
                (a, b) => panic!("Invalid state! {a:?} {b:?}"),
            }
        }

        j += candidate_pattern.len()
    }
    true
}

fn get_minimum_length_pattern(code: &str) -> usize {
    for i in 0..code.len() {
        if check_pattern(&code[0..=i], code) {
            return i + 1;
        }
    }

    code.len()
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
