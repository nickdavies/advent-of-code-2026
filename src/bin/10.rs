#![allow(unused_imports)]
advent_of_code::solution!(10);

use advent_of_code::template::RunType;

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use anyhow::{Context, Result, anyhow};
use aoc_lib::grid::{Direction, Location, Map};
use aoc_lib::parse::preamble::*;

enum Tile {
    Empty,
    Solid,
    Shelter,
    Robot,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(input: char) -> Result<Self, Self::Error> {
        Ok(match input {
            '.' => Self::Empty,
            '#' => Self::Solid,
            'S' => Self::Shelter,
            '@' => Self::Robot,
            other => {
                return Err(anyhow!("Found unexpected char '{}'", other));
            }
        })
    }
}

impl Tile {
    fn to_char(&self) -> char {
        match self {
            Self::Empty => '.',
            Self::Solid => '#',
            Self::Shelter => 'S',
            Self::Robot => '@',
        }
    }
}

fn shortest_path(map: &Map<Tile>, end: &Location) -> Map<Option<usize>> {
    let mut to_visit = BinaryHeap::new();
    to_visit.push((Reverse(0), 0_usize, end.clone()));

    let mut dist_map = map.transform(|_, _| None);

    while !to_visit.is_empty() {
        let (_, dist, current) = to_visit.pop().unwrap();
        if let Some(existing_dist) = dist_map.get(&current)
            && existing_dist <= &dist
        {
            continue;
        }
        *dist_map.get_mut(&current) = Some(dist);
        for direction in Direction::all() {
            if let Some(next) = map.go_direction(&current, direction)
                && dist_map.get(&next).is_none()
                && !matches!(map.get(&next), Tile::Solid)
            {
                to_visit.push((Reverse(dist + 1), dist + 1, next.clone()))
            }
        }
    }

    dist_map
}

fn find_robots_and_shelters(map: &Map<Tile>) -> (BTreeSet<Location>, BTreeSet<Location>) {
    let mut shelters = BTreeSet::new();
    let mut robots = BTreeSet::new();

    for row in map.iter() {
        for (loc, value) in row {
            match value {
                Tile::Robot => robots.insert(loc),
                Tile::Shelter => shelters.insert(loc),
                _ => false,
            };
        }
    }
    (robots, shelters)
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let mut maps: Vec<Map<Tile>> = Vec::new();
    for map_str in input.split("\n\n") {
        maps.push(map_str.try_into().context("failed to parse map")?);
    }

    let mut total_dist = 1;
    for map in maps.iter() {
        let mut region_dist = 0;
        let (robots, shelters) = find_robots_and_shelters(map);
        for shelter in shelters.iter() {
            let dist_map = shortest_path(map, shelter);
            let robot_dists: Vec<usize> =
                robots.iter().filter_map(|loc| *dist_map.get(loc)).collect();
            let dist = match robot_dists.len() {
                0 => {
                    return Err(anyhow!("did not find any robots for shelter {:?}", shelter));
                }
                1 => robot_dists.into_iter().next().unwrap(),
                n => {
                    return Err(anyhow!(
                        "found route for {} robots for shelter {:?}",
                        n,
                        shelter
                    ));
                }
            };
            region_dist += dist;
        }
        total_dist *= region_dist;
    }
    Ok(Some(total_dist))
}

pub fn part_two(_input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    Ok(None)
}

#[cfg(test)]
mod tests_day_10 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(48384);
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
