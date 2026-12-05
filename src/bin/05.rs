use anyhow::{Context, Result, anyhow};
use regex::Regex;
use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Clone)]
enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    ToOctal,
    RemoveLast,
}

impl TryFrom<&str> for Operation {
    type Error = anyhow::Error;

    fn try_from(input: &str) -> Result<Self> {
        let caps_for = |regex| {
            let caps = Regex::new(regex)?
                .captures(input)
                .context("Regex not matched")?;

            let parsed_caps: Vec<u64> = caps
                .iter()
                .skip(1)
                .filter_map(|v| v.map(|v| v.as_str().parse().unwrap()))
                .collect();

            Ok::<Vec<u64>, anyhow::Error>(parsed_caps)
        };

        match input {
            "[oct]" => Ok(Self::ToOctal),
            "[bksp]" => Ok(Self::RemoveLast),
            _ if let Ok(c) = caps_for(r"\[(\d+)\]") => Ok(Self::Append(c[0])),
            _ if let Ok(c) = caps_for(r"\[\*(\d+)\]") => Ok(Self::Multiply(c[0])),
            _ if let Ok(c) = caps_for(r"\[\/(\d+)\]") => Ok(Self::Divide(c[0])),
            _ if let Ok(c) = caps_for(r"\[(\d+)->(\d+)\]") => Ok(Self::Replace(c[0], c[1])),
            _ => Err(anyhow!("Invalid operation")),
        }
    }
}

impl Operation {
    fn apply(&self, other: u64) -> u64 {
        match self {
            Self::Append(own) => (other.to_string() + &own.to_string()).parse().unwrap(),
            Self::Multiply(own) => other * own,
            Self::Divide(own) => other / own,
            Self::Replace(target, replacement) => other
                .to_string()
                .replace(&target.to_string(), &replacement.to_string())
                .parse()
                .unwrap(),
            Self::ToOctal => format!("{:o}", other).parse().unwrap(),
            Self::RemoveLast => {
                let mut other_string = other.to_string();
                other_string.pop();
                other_string.parse().unwrap_or_default()
            }
        }
    }
}

struct Microwave {
    value: u64,
    operations: Vec<Operation>,
}

impl TryFrom<&str> for Microwave {
    type Error = anyhow::Error;

    fn try_from(input: &str) -> Result<Self> {
        let mut operations = Vec::new();
        for op in input.split_whitespace() {
            operations.push(Operation::try_from(op)?);
        }

        Ok(Self {
            value: 0,
            operations,
        })
    }
}

impl Microwave {
    fn apply_each_operation(
        &self,
        obtained_values: &mut HashSet<u64>,
        max_depth: Option<usize>,
        stop_condition: Option<&fn(u64) -> bool>,
    ) {
        // Stop if stop_condition is true, value has already been obtained or max_depth is reached
        if stop_condition.is_some_and(|cond| cond(self.value))
            || !obtained_values.insert(self.value)
            || max_depth == Some(0)
        {
            return;
        }

        for op in &self.operations {
            Self {
                value: op.apply(self.value),
                operations: self.operations.clone(),
            }
            .apply_each_operation(
                obtained_values,
                max_depth.map(|depth| depth - 1),
                stop_condition,
            );
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let microwave = Microwave::try_from(input).unwrap();
    let mut obtained_values = HashSet::new();
    microwave.apply_each_operation(&mut obtained_values, Some(3), None);

    Some(obtained_values.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let microwave = Microwave::try_from(input).unwrap();
    let mut obtained_values = HashSet::new();
    let stop_condition: fn(u64) -> bool = |value| value > 9999;
    microwave.apply_each_operation(&mut obtained_values, None, Some(&stop_condition));

    Some(obtained_values.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
