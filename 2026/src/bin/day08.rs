fn main() {
    println!("task a: {}", task_a("krtmwjgn", 1268, 16));
    println!("task b: {}", task_a("krtmwjgn", 100000000000000 + 1268, 16));
}

fn task_a(seed: &str, pass_start: usize, pass_length: usize) -> String {
    let mut step = 1;
    let mut helper = String::from(seed);

    while helper.len() < pass_start + pass_length {
        let this_step: String = helper[step - 1..step + step - 1].chars().rev().collect();
        let mut new_helper = helper.clone();
        new_helper.push_str(&this_step);
        helper = new_helper;
        step += 1;
    }

    helper[pass_start - 1..pass_start + pass_length - 1].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_a_example_1() {
        assert_eq!(task_a("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn task_b_example_1() {
        assert_eq!(task_a("abcde", 100000000000000 + 60, 8), "edebcaac");
    }
}
