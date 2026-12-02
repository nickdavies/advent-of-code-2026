#![allow(unused_imports)]
advent_of_code::solution!(2);

use anyhow::{Context, Result, anyhow};
use std::collections::BTreeMap;

use advent_of_code::template::RunType;
use maplit::btreemap;

#[derive(Debug, Clone, PartialOrd, Ord, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;
    fn try_from(input: char) -> Result<Self> {
        Ok(match input {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            other => {
                return Err(anyhow!("invalid input character {}", other));
            }
        })
    }
}

fn distance(waypoint_count: usize, start_index: usize, target_index: usize) -> usize {
    if target_index == start_index {
        waypoint_count
    } else if target_index < start_index {
        target_index + waypoint_count - start_index
    } else {
        target_index - start_index
    }
}

fn make_distances_map(waypoints: Vec<Waypoint>) -> BTreeMap<(Waypoint, Waypoint), usize> {
    let mut out = BTreeMap::new();
    for (start_index, start) in waypoints.iter().enumerate() {
        for (target_index, target) in waypoints.iter().enumerate() {
            out.insert(
                (start.clone(), target.clone()),
                distance(waypoints.len(), start_index, target_index),
            );
        }
    }
    out
}

fn make_max_distances_map(waypoints: Vec<Waypoint>) -> BTreeMap<Waypoint, Vec<(Waypoint, usize)>> {
    let mut out = BTreeMap::new();
    for (start_index, start) in waypoints.iter().enumerate() {
        let mut row = Vec::new();
        for (target_index, target) in waypoints.iter().enumerate() {
            let diff = distance(waypoints.len(), start_index, target_index);
            row.push((target.clone(), diff));
        }
        row.sort_unstable_by(|(_, ad), (_, bd)| bd.cmp(ad));
        out.insert(start.clone(), row);
    }
    out
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let program: Vec<Waypoint> = input
        .trim()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<Vec<Waypoint>>>()
        .context("failed to parse input")?;

    let waypoints = vec![
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    let distances = make_distances_map(waypoints);

    let mut total_distance = 0;
    let mut current = Waypoint::Red;
    for step in program {
        let distance = distances
            .get(&(current.clone(), step.clone()))
            .context("found invalid step!")?;
        total_distance += distance;
        current = step;
    }

    Ok(Some(total_distance))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let mut program: BTreeMap<Waypoint, usize> = BTreeMap::new();

    let mut length = 0;
    for point_result in input.trim().chars().map(Waypoint::try_from) {
        let point = point_result.context("failed to parse input")?;
        *program.entry(point).or_insert(0) += 1;
        length += 1;
    }

    let waypoints = vec![
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    let distances = make_max_distances_map(waypoints);
    let mut total_distance = 0;
    let mut current = Waypoint::Red;
    for _ in 0..length {
        let (target, max_distance): &(Waypoint, usize) = distances
            .get(&current)
            .context("failed to lookup map of current position")?
            .iter()
            .find(|(w, _)| *program.get(w).unwrap_or(&0) > 0)
            .context("ran out of program somehow")?;

        total_distance += max_distance;
        current = target.clone();
        *program.get_mut(target).unwrap() -= 1;
    }

    Ok(Some(total_distance))
}

#[cfg(test)]
mod tests_day_2 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let table = btreemap! {
            "obbvb" => 16,
            "roygbv" => 11,
            "vbgyor" => 30,
            "vvvvvv" => 35,

        };
        for (input, expected) in table {
            println!("Testing '{}' -> {}", input, expected);
            let result = part_one(input, RunType::Example)?;
            assert_eq!(result, Some(expected));
        }
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let table = btreemap! {
            "rybryb" => 32,
            "vrvbvg" => 33,
            "groovyyoyo" => 55,
            "roygbvroygbvroygbv" => 103,

        };
        for (input, expected) in table {
            println!("Testing '{}' -> {}", input, expected);
            let result = part_two(input, RunType::Example)?;
            assert_eq!(result, Some(expected));
        }
        Ok(())
    }
}
