#![allow(unused_imports)]
advent_of_code::solution!(8);

use anyhow::{Context, Result};

use advent_of_code::template::RunType;

fn parse_input(input: &str) -> Result<(String, usize, usize)> {
    let mut iter = input.lines();

    let seed = iter
        .next()
        .context("expected seed line")?
        .split_once(": ")
        .context("failed to split seed line")?
        .1
        .to_string();

    let start: usize = iter
        .next()
        .context("expected start line")?
        .split_once(": ")
        .context("failed to split start line")?
        .1
        .parse()
        .context("failed to parse start int")?;

    let len: usize = iter
        .next()
        .context("expected len line")?
        .split_once(": ")
        .context("failed to split len line")?
        .1
        .parse()
        .context("failed to parse len int")?;

    Ok((seed, start - 1, len))
}

fn char_at(seed_len: usize, mut p: usize) -> usize {
    while p >= seed_len {
        // Walk forward block by block until we find the one containing p.
        // Block n starts at block_start and is n chars long.
        let mut n = 1;
        let mut block_start = seed_len;
        while p >= block_start + n {
            block_start += n;
            n += 1;
        }
        let j = p - block_start; // offset inside block n
        p = 2 * n - 2 - j; // block n is out[n-1..2n-1] reversed
    }
    p
}

fn gen_password(input: &str, extra: usize) -> Result<Option<String>> {
    let (seed, mut start, len) = parse_input(input).context("failed to parse input")?;
    start += extra;

    let mut out = String::new();
    for i in start..start + len {
        let idx = char_at(seed.len(), i);
        out.push(
            seed.chars()
                .nth(idx)
                .context("failed to get index from seed")?,
        );
    }
    Ok(Some(out))
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<String>, anyhow::Error> {
    gen_password(input, 0)
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<String>, anyhow::Error> {
    gen_password(input, 100000000000000)
}

#[cfg(test)]
mod tests_day_8 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some("dceacbed".to_string());
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some("edebcaac".to_string());
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
