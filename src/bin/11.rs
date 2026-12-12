advent_of_code::solution!(11);

use advent_of_code::template::RunType;
use aoc_lib::parse::preamble::*;
use aoc_lib::ranges::{InclusiveRange, merge_inclusive_ranges, range_intersection};

use std::str::FromStr;

use anyhow::{Context, Result, anyhow};

type Range = InclusiveRange<i64, i64>;

const PI_LOCATION: i64 = 2026;

struct ConditionRanges {
    inclusive: Range,
    exclusive: Range,
}

#[derive(Debug)]
enum Condition {
    Lt(i64),
    Gt(i64),
}

impl Condition {
    fn passes(&self, acc: i64) -> bool {
        match self {
            Self::Lt(rhs) => acc < *rhs,
            Self::Gt(rhs) => acc > *rhs,
        }
    }

    fn get_ranges(&self) -> ConditionRanges {
        match self {
            Self::Lt(rhs) => ConditionRanges {
                inclusive: Range {
                    start: i64::MIN,
                    end: *rhs - 1,
                },
                exclusive: Range {
                    start: *rhs,
                    end: i64::MAX,
                },
            },
            Self::Gt(rhs) => ConditionRanges {
                inclusive: Range {
                    start: *rhs + 1,
                    end: i64::MAX,
                },
                exclusive: Range {
                    start: i64::MIN,
                    end: *rhs,
                },
            },
        }
    }
}

impl FromStr for Condition {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if let Some((_, rhs)) = input.split_once(" < ") {
            Ok(Self::Lt(rhs.parse().context("failed to parse constant")?))
        } else if let Some((_, rhs)) = input.split_once(" > ") {
            Ok(Self::Gt(rhs.parse().context("failed to parse constant")?))
        } else {
            Err(anyhow!("unknown operation: {}", input))
        }
    }
}

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl Op {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::Add(extra) => acc + extra,
            Self::Sub(extra) => extra - acc,
        }
    }

    fn apply_inverse(&self, r: &Range) -> Range {
        match self {
            Self::Add(extra) => Range {
                start: r.start - extra,
                end: r.end - extra,
            },
            Self::Sub(extra) => Range {
                start: extra - r.end,
                end: extra - r.start,
            },
        }
    }
}

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if let Some((_, rhs)) = input.split_once(" + ") {
            Ok(Self::Add(rhs.parse().context("failed to parse constant")?))
        } else if let Some((lhs, _)) = input.split_once(" - ") {
            Ok(Self::Sub(lhs.parse().context("failed to parse constant")?))
        } else {
            Err(anyhow!("unknown operation: {}", input))
        }
    }
}

#[derive(Debug)]
struct Command {
    op: Op,
    condition: Option<Condition>,
}

impl Command {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition
            && !condition.passes(acc)
        {
            return acc;
        }

        self.op.apply(acc)
    }

    fn apply_inverse(&self, r: &Range) -> Vec<Range> {
        let full_inverse = self.op.apply_inverse(r);
        match &self.condition {
            Some(condition) => {
                let ranges = condition.get_ranges();

                let op_applied = range_intersection(full_inverse, ranges.inclusive);
                let op_unapplied = range_intersection(r.clone(), ranges.exclusive);

                match (op_applied, op_unapplied) {
                    (Some(a), Some(b)) => vec![a, b],
                    (Some(a), None) => vec![a],
                    (None, Some(b)) => vec![b],
                    (None, None) => vec![],
                }
            }
            None => vec![full_inverse],
        }
    }
}

impl FromStr for Command {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (_, rhs) = input
            .split_once(" = ")
            .context("failed to split assignment")?;

        let (op, condition) = match rhs.split_once(" if ") {
            Some((op_str, condition_str)) => (
                op_str.parse().context("failed to parse operation")?,
                Some(condition_str.parse().context("failed to parse condition")?),
            ),
            None => (rhs.parse().context("failed to parse operation")?, None),
        };

        Ok(Self { op, condition })
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<i64>, anyhow::Error> {
    let lines: Vec<Command> =
        parse_input(LineSplitter, ParseFromStr, input).context("failed to parse input")?;

    let mut acc = PI_LOCATION;
    for command in lines {
        acc = command.apply(acc);
    }

    Ok(Some(acc))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<i64>, anyhow::Error> {
    let mut commands: Vec<Command> =
        parse_input(LineSplitter, ParseFromStr, input).context("failed to parse input")?;
    commands.reverse();

    let mut ranges = vec![Range {
        start: PI_LOCATION,
        end: PI_LOCATION,
    }];
    for command in commands {
        let mut next_ranges = Vec::with_capacity(ranges.len());
        for range in ranges {
            next_ranges.extend(command.apply_inverse(&range));
        }
        ranges = merge_inclusive_ranges(next_ranges);
    }

    let mut count = 0;
    for range in ranges {
        count += range.end - range.start + 1;
    }
    Ok(Some(count))
}

#[cfg(test)]
mod tests_day_11 {
    use super::*;
    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(3545);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(40);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
