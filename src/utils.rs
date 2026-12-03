use std::fs::read_to_string;
use std::path::Path;

pub const TEST_INPUT_FILENAME: &str = "test-input";
pub const REAL_INPUT_FILENAME: &str = "puzzle-input";

pub fn to_vec_string(ls: &str) -> Vec<String> {
    ls.lines().map(str::to_owned).collect()
}

pub fn get_input_lines(day: &str, filename: &str) -> Vec<String> {
    let filepath = Path::new("src").join(day).join("input").join(filename);
    let data = read_to_string(filepath).expect("read_to_string");
    to_vec_string(&data)
}
