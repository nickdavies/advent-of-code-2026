#![allow(unused_imports)]
advent_of_code::solution!(9);

use anyhow::{Context, Result, anyhow};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::mem;

use aoc_lib::grid::{Direction, Location, Map, UnboundLocation};
use aoc_lib::parse::preamble::*;

use advent_of_code::template::RunType;

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord)]
enum TraceType {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl TryFrom<char> for TraceType {
    type Error = anyhow::Error;

    fn try_from(input: char) -> Result<Self, Self::Error> {
        Ok(match input {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'L' => Self::NorthEast,
            'J' => Self::NorthWest,
            '7' => Self::SouthWest,
            'F' => Self::SouthEast,
            other => {
                return Err(anyhow!("Found unexpected char '{}'", other));
            }
        })
    }
}

impl TraceType {
    fn to_char(&self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::Vertical => '│',
            Self::Horizontal => '─',
            Self::NorthEast => '└',
            Self::NorthWest => '┘',
            Self::SouthEast => '┌',
            Self::SouthWest => '┐',
        }
    }

    fn print_cost(&self) -> Result<u64> {
        Ok(match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
            Self::Obstruction | Self::Damaged => {
                return Err(anyhow!("asked for cost of # or ."));
            }
        })
    }

    fn into_parts(&self) -> Option<(Direction, Direction)> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => None,
            Self::Vertical => Some((Direction::North, Direction::South)),
            Self::Horizontal => Some((Direction::West, Direction::East)),
            Self::NorthEast => Some((Direction::North, Direction::East)),
            Self::NorthWest => Some((Direction::North, Direction::West)),
            Self::SouthEast => Some((Direction::South, Direction::East)),
            Self::SouthWest => Some((Direction::South, Direction::West)),
        }
    }

    fn from_parts(d1: &Direction, d2: &Direction) -> Result<Self> {
        Ok(match d1 {
            Direction::North => match d2 {
                Direction::East => Self::NorthEast,
                Direction::South => Self::Vertical,
                Direction::West => Self::NorthWest,
                Direction::North => {
                    return Err(anyhow!("invalid link from {:?} to {:?}", d1, d2));
                }
            },
            Direction::East => match d2 {
                Direction::North => Self::NorthEast,
                Direction::South => Self::SouthEast,
                Direction::West => Self::Horizontal,
                Direction::East => {
                    return Err(anyhow!("invalid link from {:?} to {:?}", d1, d2));
                }
            },
            Direction::South => match d2 {
                Direction::North => Self::Vertical,
                Direction::East => Self::SouthEast,
                Direction::West => Self::SouthWest,
                Direction::South => {
                    return Err(anyhow!("invalid link from {:?} to {:?}", d1, d2));
                }
            },
            Direction::West => match d2 {
                Direction::North => Self::NorthWest,
                Direction::East => Self::Horizontal,
                Direction::South => Self::SouthWest,
                Direction::West => {
                    return Err(anyhow!("invalid link from {:?} to {:?}", d1, d2));
                }
            },
        })
    }
}

fn location_print_cost(loc: &Location) -> u64 {
    1 + loc.0 as u64 + 1000 * loc.1 as u64
}

fn print_cost(map: &Map<TraceType>) -> u64 {
    let mut cost = 0;
    for row in map.iter() {
        for (location, value) in row {
            if let TraceType::Obstruction = value {
                continue;
            }
            if let TraceType::Damaged = value {
                continue;
            }
            let loc_cost = location_print_cost(&location);
            let value_cost = value.print_cost().unwrap();

            cost += value_cost * loc_cost;
        }
    }
    cost
}

fn populate_next(map: &Map<TraceType>) -> Result<Option<(Location, TraceType)>> {
    for row in map.iter() {
        for (location, value) in row {
            if let TraceType::Damaged = value {
                let mut loose_matches = Vec::new();
                let mut strict_matches = Vec::new();
                for dir in Direction::all() {
                    // We can make valid joins with edges
                    if let Some(loc) = map.go_direction(&location, dir) {
                        let value = map.get(&loc);
                        if let TraceType::Damaged = value {
                            loose_matches.push(dir);
                        }
                        // Only strict joins will have parts
                        if let Some(parts) = value.into_parts() {
                            let inv = dir.invert();
                            // If we have an opposite edge to join to we have match
                            if parts.0 == inv || parts.1 == inv {
                                strict_matches.push(dir);
                            }
                        }
                    }
                }

                if strict_matches.len() == 2 {
                    let new_value = TraceType::from_parts(strict_matches[0], strict_matches[1])
                        .context("found invalid pairing")?;
                    println!(
                        "strict: {:?}->{:?} = {:?}",
                        location, strict_matches, new_value
                    );
                    return Ok(Some((location.clone(), new_value)));
                } else if loose_matches.len() == 2 && strict_matches.is_empty() {
                    let new_value = TraceType::from_parts(loose_matches[0], loose_matches[1])
                        .context("found invalid pairing")?;
                    println!(
                        "loose: {:?}->{:?} = {:?}",
                        location, loose_matches, new_value
                    );
                    return Ok(Some((location.clone(), new_value)));
                } else if loose_matches.len() == 1 && strict_matches.len() == 1 {
                    let new_value = TraceType::from_parts(strict_matches[0], loose_matches[0])
                        .context("found invalid pairing")?;
                    println!(
                        "mixed: {:?}->{:?}/{:?} = {:?}",
                        location, strict_matches, loose_matches, new_value
                    );
                    return Ok(Some((location.clone(), new_value)));
                }
            }
        }
    }
    Ok(None)
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let mut map: Map<TraceType> = input.try_into().context("failed to parse input")?;

    while let Some((next_loc, next_value)) =
        populate_next(&map).context("failed to populate next")?
    {
        println!("Setting {:?} to {}", next_loc, next_value.to_char());
        *map.get_mut(&next_loc) = next_value;
        map.print(|c, _| c.to_char());
    }

    Ok(Some(print_cost(&map)))
}

pub fn part_two(_input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    Ok(None)
}

#[cfg(test)]
mod tests_day_9 {
    use super::*;

    #[test]
    fn test_print_cost() -> anyhow::Result<()> {
        let input = "F-7
|#|
L-J";
        let map: Map<TraceType> = input.try_into().context("failed to parse input")?;
        let result = print_cost(&map);
        assert_eq!(result, 50104);
        Ok(())
    }

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(1853455);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = None;
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
