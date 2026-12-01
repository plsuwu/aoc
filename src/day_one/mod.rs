#![allow(unused_imports, dead_code)]

fn get_common_ids(data: Vec<String>) -> Vec<(String, usize)> {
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
    use crate::utils::*;

    const DAY: &str = "day_one";

    #[test]
    fn test_dataset_a_yields_expected_output() {
        let data = get_input_lines(DAY, "test_input_a");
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
        let data = get_input_lines(DAY, "input_a");
        let top_three = get_common_ids(data);
        let result = process_input(top_three.clone());

        assert_eq!(result, 82_169_685);
        println!("result_a={result}");
    }
}
