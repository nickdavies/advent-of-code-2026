advent_of_code::solution!(1);

use anyhow::{Context, Result};
use std::collections::BTreeMap;

use advent_of_code::template::RunType;

fn counts(input: &str) -> Result<Vec<(u32, usize)>> {
    let mut counts = BTreeMap::new();
    for line in input.lines() {
        let n: u32 = line.parse().context("failed to parse input int")?;
        *counts.entry(n).or_insert(0) += 1;
    }

    Ok(counts.into_iter().collect())
}

fn mult_top_n(top: Vec<(u32, usize)>, n: usize) -> u32 {
    top.iter().take(n).map(|(id, _)| id).product()
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let mut top = counts(input).context("failed to parse input")?;
    top.sort_by(|(_, a), (_, b)| b.cmp(a));
    Ok(Some(mult_top_n(top, 3)))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let mut top = counts(input).context("failed to parse input")?;
    top.sort_by_key(|&(_, a)| a);
    Ok(Some(mult_top_n(top, 3)))
}

#[cfg(test)]
mod tests_day_1 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(186276);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(193050);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
