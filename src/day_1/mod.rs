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

    counts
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
        let data = get_input_lines(DAY, "test-input");
        let mut data = get_common_ids(data);
        data.sort_by_key(|val| std::cmp::Reverse(val.1));
        assert!(
            data[..3]
                .iter()
                .all(|(val, _)| val == "76" || val == "57" || val == "43")
        );

        let result = process_input(data[..3].to_vec());
        assert_eq!(result, 186_276);
    }

    #[test]
    fn test_dataset_b_yields_expected_output() {
        let data = get_input_lines(DAY, "test-input");
        let mut data = get_common_ids(data);
        data.sort_by_key(|val| val.1);

        assert!(
            data[..3]
                .iter()
                .all(|(val, _)| val == "45" || val == "78" || val == "55")
        );

        let result = process_input(data[..3].to_vec());
        assert_eq!(result, 193_050);
    }

    #[test]
    fn part_1() {
        let data = get_input_lines(DAY, "puzzle-input");
        let mut data = get_common_ids(data);
        data.sort_by_key(|val| std::cmp::Reverse(val.1));

        let result = process_input(data[..3].to_vec());
        assert_eq!(result, 82_169_685);

        println!("result_a={result}");
    }

    #[test]
    fn part_2() {
        let data = get_input_lines(DAY, "puzzle-input");
        let mut data = get_common_ids(data);
        data.sort_by_key(|val| val.1);

        let result = process_input(data[..3].to_vec());
        assert_eq!(result, 201_179_790);

        println!("result_b={result}");
    }
}
