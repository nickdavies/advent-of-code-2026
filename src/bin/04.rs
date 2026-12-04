#![allow(unused_imports)]
advent_of_code::solution!(4);

use advent_of_code::template::RunType;

use anyhow::{Context, Result, anyhow};
use std::collections::BTreeMap;
use std::iter::Peekable;

#[derive(Debug, Copy, Clone, PartialOrd, Ord, PartialEq, Eq)]
enum Code {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Code {
    type Error = anyhow::Error;
    fn try_from(input: char) -> Result<Self> {
        Ok(match input {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Unknown,
            other => {
                return Err(anyhow!("invalid input character {}", other));
            }
        })
    }
}

fn matches_n(barcode: &[Code], len: usize) -> bool {
    for pattern_idx in 0..=len {
        let mut matched = None;
        let mut i = pattern_idx;
        while i < barcode.len() {
            let candidate = barcode[i];
            if candidate != Code::Unknown {
                if let Some(existing) = matched
                    && candidate != existing
                {
                    return false;
                } else {
                    matched = Some(candidate)
                }
            }
            i += len;
        }
    }
    true
}

fn find_longest(barcode: &[Code]) -> usize {
    // This is the pattern length
    for len in 1..=barcode.len() {
        if matches_n(barcode, len) {
            return len;
        }
    }
    unreachable!()
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let mut barcodes = Vec::new();
    for line in input.trim().lines() {
        let barcode: Vec<Code> = line
            .trim()
            .chars()
            .map(Code::try_from)
            .collect::<Result<Vec<Code>>>()
            .context("failed to parse input")?;
        barcodes.push(barcode);
    }

    let mut cost = 0;
    for barcode in barcodes {
        cost += find_longest(&barcode);
    }
    Ok(Some(cost))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let barcode: Vec<Code> = input
        .chars()
        .filter(|&c| c != '\n')
        .map(Code::try_from)
        .collect::<Result<Vec<Code>>>()
        .context("failed to parse input")?;

    let cost = find_longest(&barcode);
    Ok(Some(cost))
}

#[cfg(test)]
mod tests_day_4 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(16);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(16);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
