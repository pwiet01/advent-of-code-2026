use advent_of_code::parse_ints;
use std::cmp::Reverse;
use std::collections::HashMap;

advent_of_code::solution!(1);

fn get_counted_numbers(input: &str) -> Vec<(i64, usize)> {
    let numbers = parse_ints(input);
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    counts.into_iter().collect()
}

fn multiply(items: &[(i64, usize)]) -> Option<i64> {
    items
        .iter()
        .map(|(num, _)| *num)
        .reduce(|acc, num| acc * num)
}

pub fn part_one(input: &str) -> Option<i64> {
    let mut counts_vec = get_counted_numbers(input);
    counts_vec.sort_by_key(|a| Reverse(a.1));
    multiply(&counts_vec[0..3])
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut counts_vec = get_counted_numbers(input);
    counts_vec.sort_by_key(|a| a.1);
    multiply(&counts_vec[0..3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
