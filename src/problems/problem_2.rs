use std::collections::HashSet;

pub fn solve(input: String) {
    let ranges = input
        .split(',')
        .map(str::trim)
        .map(|s| {
            let numbers = s
                .split('-')
                .map(|range| range.parse::<u64>().unwrap())
                .collect::<Vec<_>>();
            (numbers[0], numbers[1])
        })
        .collect::<Vec<_>>();
    println!("ranges: {:?}", ranges);

    let mut invalid_ids = HashSet::new();
    let mut invalid_ids_method_two = HashSet::new();
    for (range_start, range_end) in ranges {
        'number: for i in range_start..=range_end {
            let str = i.to_string();
            let string_length = str.len();
            let pattern_length = string_length / 2;
            let pattern = &str[..pattern_length];
            if &str[pattern_length..] == pattern {
                invalid_ids.insert(i);
                // println!(
                //     "found invalid id {}, with pattern {}, in range ({}-{})",
                //     str, pattern, range_start, range_end
                // );
            }

            // for part two, consider patterns repeating more than twice (therefore can be of any
            // length)
            for pattern_length in (1..=(string_length / 2)).rev() {
                if !string_length.is_multiple_of(pattern_length) {
                    continue;
                }
                let pattern = &str[0..pattern_length];
                let mut all_true = true;
                for j in 1..(string_length / pattern_length) {
                    if &str[pattern_length * j..pattern_length * (j + 1)] != pattern {
                        all_true = false;
                    }
                }
                if all_true {
                    // println!(
                    //     "2: found invalid id {}, with pattern {}, in range ({}-{})",
                    //     str, pattern, range_start, range_end
                    // );
                    invalid_ids_method_two.insert(i);
                    continue 'number;
                }
            }
        }
    }
    let invalid_sum: u64 = invalid_ids.iter().sum();
    println!("Part 1 solution {}", invalid_sum);

    let invalid_sum_two: u64 = invalid_ids.union(&invalid_ids_method_two).sum();
    println!("Part 2 solution {}", invalid_sum_two);
}
