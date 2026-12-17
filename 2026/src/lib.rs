pub mod grid;

pub fn read_input(day: u8) -> String {
    let path = format!("{}/inputs/day{:02}.txt", env!("CARGO_MANIFEST_DIR"), day);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn read_example(day: u8) -> String {
    let path = format!(
        "{}/inputs/day{:02}_example.txt",
        env!("CARGO_MANIFEST_DIR"),
        day
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn str_to_int(input: &str) -> i32 {
    match input.parse() {
        Err(err) => panic!("Parsing error: {input} {err:?}"),
        Ok(x) => x,
    }
}
