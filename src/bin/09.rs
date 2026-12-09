advent_of_code::solution!(9);

use anyhow::{Context, Result, anyhow};
use std::collections::{BTreeSet, VecDeque};

use aoc_lib::grid::{Direction, Location, Map};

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
    // fn to_char(&self) -> char {
    //     match self {
    //         Self::Obstruction => '#',
    //         Self::Damaged => '.',
    //         Self::Vertical => '│',
    //         Self::Horizontal => '─',
    //         Self::NorthEast => '└',
    //         Self::NorthWest => '┘',
    //         Self::SouthEast => '┌',
    //         Self::SouthWest => '┐',
    //     }
    // }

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

    fn to_parts(&self) -> Option<(Direction, Direction)> {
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

enum MatchType {
    AllFilled,
    Exhausted,
    Invalid,
    Single(Location, TraceType),
    Multi(Location, Vec<TraceType>),
}

fn classify(map: &Map<TraceType>, location: &Location) -> Result<Option<MatchType>> {
    let mut loose_matches = Vec::new();
    let mut strict_matches = Vec::new();
    for dir in Direction::all() {
        // We can make valid joins with edges
        if let Some(loc) = map.go_direction(location, dir) {
            let value = map.get(&loc);
            if let TraceType::Damaged = value {
                loose_matches.push(dir);
            }
            // Only strict joins will have parts
            if let Some(parts) = value.to_parts() {
                let inv = dir.invert();
                // If we have an opposite edge to join to we have match
                if parts.0 == inv || parts.1 == inv {
                    strict_matches.push(dir);
                }
            }
        }
    }

    Ok(if strict_matches.len() == 2 {
        let new_value = TraceType::from_parts(strict_matches[0], strict_matches[1])
            .context("found invalid pairing")?;
        Some(MatchType::Single(location.clone(), new_value))
    } else if loose_matches.len() == 2 && strict_matches.is_empty() {
        let new_value = TraceType::from_parts(loose_matches[0], loose_matches[1])
            .context("found invalid pairing")?;
        Some(MatchType::Single(location.clone(), new_value))
    } else if loose_matches.len() == 1 && strict_matches.len() == 1 {
        let new_value = TraceType::from_parts(strict_matches[0], loose_matches[0])
            .context("found invalid pairing")?;
        Some(MatchType::Single(location.clone(), new_value))
    } else if strict_matches.len() == 1 && loose_matches.len() == 2 {
        let mut options = Vec::new();
        for loose in loose_matches.iter() {
            options.push(
                TraceType::from_parts(strict_matches[0], loose).context("got invalid pariing")?,
            );
        }
        Some(MatchType::Multi(location.clone(), options))
    } else if strict_matches.is_empty() && loose_matches.len() > 2 {
        let mut options = Vec::new();
        for a in loose_matches.iter() {
            for b in loose_matches.iter() {
                if a == b {
                    continue;
                }
                options.push(TraceType::from_parts(a, b).context("got invalid pariing")?);
            }
        }
        Some(MatchType::Multi(location.clone(), options))
    } else if strict_matches.len() > 2 {
        Some(MatchType::Invalid)
    } else {
        None
    })
}

fn populate_next(map: &Map<TraceType>) -> Result<MatchType> {
    let mut needs_match = false;
    let mut first_multi = None;
    for row in map.iter() {
        for (location, value) in row {
            if let TraceType::Damaged = value {
                needs_match = true;
                match classify(map, &location)? {
                    Some(m @ MatchType::Multi(..)) => {
                        if first_multi.is_none() {
                            first_multi = Some(m);
                        }
                    }
                    Some(m) => return Ok(m),
                    None => {}
                }
            }
        }
    }

    Ok(match first_multi {
        None => {
            if needs_match {
                MatchType::Exhausted
            } else {
                MatchType::AllFilled
            }
        }
        Some(match_type) => match_type,
    })
}

fn populate(map: &mut Map<TraceType>) -> Result<()> {
    let mut queue = VecDeque::new();
    for row in map.iter() {
        for (location, value) in row {
            if let TraceType::Damaged = value {
                queue.push_back(location);
            }
        }
    }

    while let Some(loc) = queue.pop_front() {
        if !matches!(map.get(&loc), TraceType::Damaged) {
            continue;
        }
        match classify(map, &loc)? {
            Some(MatchType::Single(_, value)) => {
                *map.get_mut(&loc) = value;
                for direction in Direction::all() {
                    if let Some(next) = map.go_direction(&loc, direction)
                        && matches!(map.get(&next), TraceType::Damaged)
                    {
                        queue.push_back(next);
                    }
                }
            }
            Some(MatchType::Invalid) => {}
            _ => {}
        }
    }

    Ok(())
}

fn flood(start: Location, map: &Map<TraceType>, seen: &mut BTreeSet<Location>) -> bool {
    let mut to_visit = vec![start];
    while let Some(target) = to_visit.pop() {
        let value = map.get(&target);
        if let TraceType::Damaged = value {
            return false;
        }
        seen.insert(target.clone());
        if let Some(parts) = value.to_parts() {
            if let Some(next) = map.go_direction(&target, &parts.0)
                && !seen.contains(&next)
            {
                to_visit.push(next);
            }
            if let Some(next) = map.go_direction(&target, &parts.1)
                && !seen.contains(&next)
            {
                to_visit.push(next);
            }
        }
    }
    true
}

fn fully_connected(map: &Map<TraceType>, target_count: usize) -> bool {
    let mut seen = BTreeSet::new();
    flood(Location(0, 0), map, &mut seen);
    seen.len() == target_count
}

fn try_fill(map: &mut Map<TraceType>, target_count: usize) -> Result<bool> {
    let (loc, values) = match populate_next(map)? {
        MatchType::AllFilled => return Ok(fully_connected(map, target_count)),
        MatchType::Exhausted => return Ok(false),
        MatchType::Invalid => return Ok(false),
        MatchType::Single(loc, value) => (loc, vec![value]),
        MatchType::Multi(loc, values) => (loc, values),
    };
    for value in values {
        *map.get_mut(&loc) = value;
        let mut seen = BTreeSet::new();
        // If we just created a closed loop this can't be the solution
        if flood(loc.clone(), map, &mut seen) && seen.len() != target_count {
            *map.get_mut(&loc) = TraceType::Damaged;
        // See if we can find a valid fill this way
        } else if try_fill(map, target_count)? {
            return Ok(true);
        // revert if not
        } else {
            *map.get_mut(&loc) = TraceType::Damaged;
        }
    }
    Ok(false)
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let mut map: Map<TraceType> = input.try_into().context("failed to parse input")?;

    populate(&mut map).context("failed to populate map")?;
    // map.print(|c, _| c.to_char());

    Ok(Some(print_cost(&map)))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let mut map: Map<TraceType> = input.try_into().context("failed to parse input")?;

    // First fill in all the obvious ones
    populate(&mut map).context("failed to populate map")?;

    let mut target_count = 0;
    for row in map.iter() {
        for (_, value) in row {
            if let TraceType::Obstruction = value {
                continue;
            }
            target_count += 1;
        }
    }
    Ok(
        if try_fill(&mut map, target_count).context("failed to fill")? {
            //map.print(|c, _| c.to_char());
            Some(print_cost(&map))
        } else {
            None
        },
    )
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
    fn test_print_cost_full() -> anyhow::Result<()> {
        let expected = "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";
        let map: Map<TraceType> = expected.try_into()?;
        let result = print_cost(&map);
        assert_eq!(result, 2663193);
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
        let expected = Some(2663193);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
