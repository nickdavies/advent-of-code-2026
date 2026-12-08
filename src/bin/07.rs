advent_of_code::solution!(7);

use anyhow::{Context, Result, anyhow};
use std::collections::{BTreeMap, BTreeSet};

use aoc_lib::grid::UnboundLocation;

use advent_of_code::template::RunType;

#[derive(Debug, Clone)]
enum Position {
    // This says that X -> (x, y)
    Absolute(UnboundLocation),
    // This says that `other + offset = X`
    Relative {
        target: String,
        offset: UnboundLocation,
    },
    // This says that X is between A, B
    Between(String, String),
}

impl Position {
    fn downstream(&self) -> Vec<String> {
        match self.clone() {
            Self::Absolute(_) => Vec::new(),
            Self::Relative { target, .. } => vec![target],
            Self::Between(a, b) => vec![a, b],
        }
    }
}

fn parse_coords(input: &str) -> Result<UnboundLocation> {
    let (a, b) = input.split_once(",").context("no , in input")?;
    Ok(UnboundLocation(
        a.parse().context("failed to parse coord position 1")?,
        b.parse().context("failed to parse coord position 2")?,
    ))
}

fn parse_input(input: &str) -> Result<BTreeMap<String, Vec<Position>>> {
    let mut instructions = BTreeMap::new();
    for line in input.lines() {
        let (target, str_cmd) = line.split_once(" is ").context("expected 'is' delimiter")?;
        let instruction = if let Some(suffix) = str_cmd.strip_prefix("at ") {
            let loc = parse_coords(suffix).context("failed to parse coords after 'at'")?;
            Position::Absolute(loc)
        } else if let Some((coord, other)) = str_cmd.split_once(" from ") {
            let loc = parse_coords(coord).context("failed to parse coords before 'from'")?;
            Position::Relative {
                target: other.to_string(),
                offset: loc,
            }
        } else if let Some(suffix) = str_cmd.strip_prefix("between ") {
            let (a, b) = suffix
                .split_once(" and ")
                .context("failed to extract left/right from between")?;
            Position::Between(a.to_string(), b.to_string())
        } else {
            return Err(anyhow!("unknown entry: {}", str_cmd));
        };
        instructions
            .entry(target.to_string())
            .or_insert_with(Vec::new)
            .push(instruction);
    }

    Ok(instructions)
}

fn midpoint(a: UnboundLocation, b: UnboundLocation) -> Result<UnboundLocation> {
    let total_0 = a.0 + b.0;
    let total_1 = a.1 + b.1;

    if total_0 % 2 != 0 || total_1 % 2 != 0 {
        return Err(anyhow!(
            "asked to find between {:?} and {:?} but this doesn't divide evenly",
            a,
            b,
        ));
    }

    Ok(UnboundLocation(total_0 / 2, total_1 / 2))
}

fn resolve_single(
    position: &Position,
    instructions: &BTreeMap<String, Vec<Position>>,
    cache: &mut BTreeMap<String, UnboundLocation>,
) -> Result<UnboundLocation> {
    Ok(match position {
        Position::Absolute(p) => p.clone(),
        Position::Relative {
            target: subtarget,
            offset,
        } => {
            let subpos = resolve_location(subtarget, instructions, cache)
                .context("failed to get position for relative target")?;
            UnboundLocation(subpos.0 + offset.0, subpos.1 + offset.1)
        }
        Position::Between(a, b) => {
            let a_pos = resolve_location(a, instructions, cache)
                .context("failed to get position for target a")?;
            let b_pos = resolve_location(b, instructions, cache)
                .context("failed to get position for target b")?;
            midpoint(a_pos, b_pos).context("failed to find midpoint")?
        }
    })
}

fn resolve_location(
    target: &str,
    instructions: &BTreeMap<String, Vec<Position>>,
    cache: &mut BTreeMap<String, UnboundLocation>,
) -> Result<UnboundLocation> {
    if let Some(cached) = cache.get(target) {
        return Ok(cached.clone());
    }

    let positions = instructions
        .get(target)
        .context(format!("got unknown target {}", target))?;

    let mut last_err = None;
    for position in positions {
        match resolve_single(position, instructions, cache) {
            Ok(out) => {
                cache.insert(target.to_string(), out.clone());
                return Ok(out);
            }
            Err(e) => last_err = Some(e),
        }
    }

    Err(match last_err {
        Some(e) => e,
        None => anyhow!("got no error but no solution either!"),
    })
}

fn gcd_of_two_numbers(a: i64, b: i64) -> i64 {
    if b == 0 {
        return a.abs();
    }
    gcd_of_two_numbers(b, a % b)
}

fn gcd_of_row(row: &[i64]) -> i64 {
    let mut result = 0;
    for num in row {
        result = gcd_of_two_numbers(result, *num);
        if result == 1 {
            return result;
        }
    }
    result
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<String>, anyhow::Error> {
    let instructions = parse_input(input).context("failed to parse input")?;

    let shovel_loc = resolve_location("SHOVEL", &instructions, &mut BTreeMap::new())
        .context("failed to resolve location for SHOVEL")?;

    Ok(Some(format!("{},{}", shovel_loc.0, shovel_loc.1)))
}

fn populate_related(
    instructions: &BTreeMap<String, Vec<Position>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();

    for (target, positions) in instructions {
        for position in positions {
            let downstreams = position.downstream();
            out.entry(target.clone())
                .or_insert_with(BTreeSet::new)
                .extend(downstreams.clone());

            for downstream in downstreams.iter() {
                let tmp = out.entry(downstream.clone()).or_insert_with(BTreeSet::new);
                tmp.extend(downstreams.clone());
                tmp.insert(target.clone());
            }
        }
    }

    for (target, related) in out.iter_mut() {
        related.remove(target);
    }

    out
}

fn seek_related(
    start: &str,
    related: &BTreeMap<String, BTreeSet<String>>,
    out: &mut BTreeSet<String>,
) {
    if out.contains(start) {
        return;
    }
    out.insert(start.to_string());

    for other in related.get(start).unwrap() {
        seek_related(other, related, out);
    }
}

pub fn part_two(input: &str, run_type: RunType) -> Result<Option<String>, anyhow::Error> {
    let target_location = match run_type {
        RunType::Real => "X",
        RunType::Example => "SHOVEL",
    };
    let instructions = parse_input(input).context("failed to parse input")?;
    let related = populate_related(&instructions);

    let mut target_variables = BTreeSet::new();
    seek_related(target_location, &related, &mut target_variables);
    let indexes: BTreeMap<String, usize> = target_variables
        .iter()
        .enumerate()
        .map(|(n, v)| (v.clone(), n))
        .collect();

    println!("{} variables", target_variables.len());

    let mut matrix = Vec::new();
    for (target, positions) in instructions.iter() {
        if !target_variables.contains(target) {
            continue;
        }
        let target_idx = indexes.get(target).context("failed to get target index")?;
        for position in positions.iter() {
            let mut row = vec![0; target_variables.len() + 2];
            match position {
                Position::Absolute(loc) => {
                    row[*target_idx] += 1;
                    row[target_variables.len()] += loc.0;
                    row[target_variables.len() + 1] += loc.1;
                }
                Position::Relative {
                    target: other,
                    offset,
                } => {
                    let other_index = indexes.get(other).context("failed to get other index")?;
                    row[*target_idx] += 1;
                    row[*other_index] -= 1;
                    row[target_variables.len()] += offset.0;
                    row[target_variables.len() + 1] += offset.1;
                }
                Position::Between(a, b) => {
                    let a_idx = indexes.get(a).context("failed to get a index")?;
                    let b_idx = indexes.get(b).context("failed to get b index")?;

                    row[*target_idx] += 2;
                    row[*a_idx] -= 1;
                    row[*b_idx] -= 1;
                }
            }
            matrix.push(row);
        }
    }

    let matrix_width = target_variables.len() + 2;
    let mut pivot_row = 0;
    for col in 0..target_variables.len() {
        // First find row with non-empty for target variable
        if let Some((r, _)) = matrix
            .iter()
            .enumerate()
            .skip(pivot_row)
            .find(|(_, row)| row[col] != 0)
        {
            matrix.swap(pivot_row, r);
        } else {
            continue;
        }

        // Now go and eliminate from other rows this column
        for row in 0..matrix.len() {
            let r = matrix[row][col];
            if row != pivot_row && matrix[row][col] != 0 {
                let p = matrix[pivot_row][col];
                for c in 0..matrix_width {
                    matrix[row][c] = p * matrix[row][c] - r * matrix[pivot_row][c];
                }
                // Reduce row cause with the * method above they get large
                let gcd = gcd_of_row(&matrix[row]);
                for c in matrix[row].iter_mut() {
                    *c /= gcd;
                }
            }
        }
        pivot_row += 1;
    }

    let target_idx = indexes
        .get(target_location)
        .context("failed to get target index")?;

    for row in matrix.iter() {
        let mult = row[*target_idx];
        if mult != 0 {
            let x = row[matrix_width - 2];
            let y = row[matrix_width - 1];

            if x % mult != 0 || y % mult != 0 {
                return Err(anyhow!(
                    "found coords {},{} but they don't divide by mult {}",
                    x,
                    y,
                    mult
                ));
            }
            return Ok(Some(format!("{},{}", x / mult, y / mult)));
        }
    }
    Err(anyhow!("failed to find target row"))
}

#[cfg(test)]
mod tests_day_7 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some("10185,13797".to_string());
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some("10185,13797".to_string());
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
