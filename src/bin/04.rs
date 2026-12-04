use anyhow::{Result, anyhow};
use std::collections::HashSet;

advent_of_code::solution!(4);

struct Barcode {
    values: Vec<char>,
    unique_values: HashSet<char>,
}

impl From<&str> for Barcode {
    fn from(input: &str) -> Self {
        let values = input.chars().collect();
        let mut unique_values = HashSet::from_iter(input.chars());
        unique_values.remove(&'?');

        Self {
            values,
            unique_values,
        }
    }
}

struct BarcodeSolution {
    instructions: Vec<char>,
}

impl From<Barcode> for BarcodeSolution {
    fn from(barcode: Barcode) -> Self {
        if barcode.unique_values.is_empty() {
            return Self {
                instructions: vec!['r'],
            };
        }

        for i in barcode.unique_values.len()..barcode.values.len() {
            if let Ok(solution) = BarcodeSolution::try_find_solution_with_length(&barcode, i) {
                return solution;
            }
        }

        Self {
            instructions: barcode.values,
        }
    }
}

impl BarcodeSolution {
    fn try_find_solution_with_length(barcode: &Barcode, length: usize) -> Result<Self> {
        let mut instructions = vec!['?'; length];

        for (i, &barcode_char) in barcode
            .values
            .iter()
            .enumerate()
            .filter(|(_, barcode_char)| **barcode_char != '?')
        {
            let index = i % instructions.len();

            if instructions[index] == '?' {
                instructions[index] = barcode_char;
            } else if instructions[index] != barcode_char {
                return Err(anyhow!("Not solution found for length {}", length));
            }
        }

        Ok(Self { instructions })
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let sum = input.lines().fold(0, |sum, line| {
        let barcode: Barcode = line.into();
        let solution: BarcodeSolution = barcode.into();

        sum + solution.instructions.len()
    });

    Some(sum)
}

pub fn part_two(input: &str) -> Option<usize> {
    let input_lines: Vec<_> = input.lines().collect();
    let joined_input = input_lines.join("");

    let barcode: Barcode = joined_input.as_str().into();
    let solution: BarcodeSolution = barcode.into();

    Some(solution.instructions.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
