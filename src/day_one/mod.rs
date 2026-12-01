use std::{collections::HashMap, fs::read_to_string, ops::Index, path::Path};

pub type CommonIds = (usize, usize, usize);

pub fn get_input_lines(filename: &str) -> Vec<String> {
    let filepath = Path::new("src/day_one").join(filename);
    let data = read_to_string(filepath).expect("read_to_string");
    data.lines().map(str::to_owned).collect()
}

/// input is list of each container's ID number:
/// - multiply the three IDs together
///
/// identify three (3) most common IDs in `data`
pub fn get_common_ids(data: Vec<String>) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    data.into_iter().for_each(|val| {
        if let Some(idx) = counts.iter().position(|(id, _)| id == &val) {
            counts[idx].1 += 1;
        } else {
            counts.push((val.clone(), 1));
        }
    });

    counts.sort_by_key(|val| std::cmp::Reverse(val.1));
    counts[..3].to_vec()
}

fn process_input(data: Vec<(String, usize)>) -> usize {
    data.iter()
        .map(|(x, _)| x.parse::<usize>().unwrap())
        .reduce(|acc, x| acc * x)
        .unwrap()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_dataset_a_yields_expected_output() {
        let data = get_input_lines("test_input_a");
        let top_three = get_common_ids(data);
        let result = process_input(top_three.clone());

        assert!(
            top_three
                .iter()
                .all(|(val, _)| val == "76" || val == "57" || val == "43")
        );
        assert_eq!(result, 186_276);
    }

    #[test]
    fn input_a() {
        let data = get_input_lines("input_a");
        let top_three = get_common_ids(data);
        let result = process_input(top_three.clone());

        println!("result_a={result}");
    }
}
