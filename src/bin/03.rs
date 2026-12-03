#![allow(unused_imports)]
advent_of_code::solution!(3);

use advent_of_code::template::RunType;

use aoc_lib::grid::{Direction, Location, Map, UnboundLocation};
use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow};

#[derive(PartialEq, Debug)]
enum Tile {
    Empty,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(other: char) -> Result<Self> {
        Ok(match other {
            '.' => Self::Empty,
            '#' => Self::Tree,
            unknown => {
                return Err(anyhow!("Hot unexpected char '{}'", unknown));
            }
        })
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let map: Map<Tile> = input.try_into().context("failed to parse map")?;

    let mut out = 0;
    let mut trees = BTreeSet::new();
    for row in map.iter() {
        for (loc, value) in row {
            if value == &Tile::Tree {
                trees.insert(UnboundLocation(loc.0 as i64, loc.1 as i64));
            }
        }
    }
    for p1 in trees.iter() {
        for p2 in trees.iter() {
            if p1 == p2 {
                continue;
            }
            if p2.0 < p1.0 {
                continue;
            }
            if p2.1 < p1.1 {
                continue;
            }
            if p1.0 == p2.0 {
                let size = p2.1 - p1.1;

                if trees.contains(&p1.go_direction(&Direction::South, size as usize))
                    && trees.contains(&p2.go_direction(&Direction::South, size as usize))
                {
                    out += 1;
                }
            }
        }
    }

    Ok(Some(out))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let map: Map<Tile> = input.try_into().context("failed to parse map")?;

    let mut trees = BTreeSet::new();
    for row in map.iter() {
        for (loc, value) in row {
            if value == &Tile::Tree {
                trees.insert(UnboundLocation(loc.0 as i64, loc.1 as i64));
            }
        }
    }
    let mut squares = BTreeSet::new();
    for p1 in trees.iter() {
        for p2 in trees.iter() {
            if p1 == p2 {
                continue;
            }
            // Always look downwards
            if p2.0 < p1.0 {
                continue;
            }
            if p2.1 < p1.1 {
                continue;
            }
            let rise = p2.0 - p1.0;
            let run = p2.1 - p1.1;

            let p3 = UnboundLocation(p1.0 + run, p1.1 - rise);
            if !trees.contains(&p3) {
                continue;
            }
            let p4 = UnboundLocation(p3.0 + rise, p3.1 + run);
            if !trees.contains(&p4) {
                continue;
            }

            // Hack to catch duplicates, should figure out why they exist in the first place
            let mut square = [p1.clone(), p2.clone(), p3, p4.clone()];
            square.sort();
            squares.insert(square);
        }
    }

    Ok(Some(squares.len()))
}

#[cfg(test)]
mod tests_day_3 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(2);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some(6);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
