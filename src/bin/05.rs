#![allow(unused_imports)]
advent_of_code::solution!(5);

use anyhow::{Context, Result, anyhow};
use std::collections::{BTreeMap, BTreeSet};

use advent_of_code::template::RunType;

#[derive(Debug)]
enum Op {
    Append(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, current: u64) -> u64 {
        match self {
            Op::Append(digit) => (current * 10) + digit,
            Op::Mult(digit) => current * digit,
            Op::Div(digit) => current / digit,
            Op::Replace(a, b) => current
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{:o}", current).parse().unwrap(),
            Op::Bksp => current / 10,
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Op>> {
    let mut ops = Vec::new();
    for str_op in input.trim().split(" ") {
        let inner = str_op
            .strip_circumfix('[', ']')
            .context("failed to remove brackets")?;
        let op = if inner == "oct" {
            Op::Oct
        } else if inner == "bksp" {
            Op::Bksp
        } else if let Some(digit) = inner.strip_prefix("*") {
            Op::Mult(digit.parse().context("failed to parse mult digit")?)
        } else if let Some(digit) = inner.strip_prefix("/") {
            Op::Div(digit.parse().context("failed to parse div digit")?)
        } else if let Some((a, b)) = inner.split_once("->") {
            Op::Replace(
                a.parse().context("failed to parse replace a digit")?,
                b.parse().context("failed to parse replace b digit")?,
            )
        } else {
            Op::Append(inner.parse().context("failed to parse append digit")?)
        };
        ops.push(op);
    }

    Ok(ops)
}

fn find_options(
    current: u64,
    buttons: &[Op],
    remaining: usize,
    cache: &mut BTreeSet<(u64, usize)>,
    seen: &mut BTreeSet<u64>,
) {
    seen.insert(current);
    if remaining == 0 {
        return;
    }

    if cache.contains(&(current, remaining)) {
        return;
    }

    for button in buttons {
        let new = button.apply(current);
        find_options(new, buttons, remaining - 1, cache, seen);
    }
    cache.insert((current, remaining));
}

fn find_options_unlimited(current: u64, buttons: &[Op], seen: &mut BTreeSet<u64>) {
    if seen.contains(&current) {
        return;
    }
    seen.insert(current);

    for button in buttons {
        let mut new = button.apply(current);
        if new >= 10000 {
            new = current;
        }
        find_options_unlimited(new, buttons, seen);
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let ops = parse_input(input).context("failed to parse input")?;

    let mut seen = BTreeSet::new();
    find_options(0, &ops, 3, &mut BTreeSet::new(), &mut seen);

    let total: u64 = seen.iter().sum();
    Ok(Some(total))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let ops = parse_input(input).context("failed to parse input")?;

    let mut seen = BTreeSet::new();
    find_options_unlimited(0, &ops, &mut seen);

    let total: u64 = seen.iter().sum();
    Ok(Some(total))
}

#[cfg(test)]
mod tests_day_5 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(4268);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(35332647);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
