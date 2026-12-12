#![allow(unused_imports)]
advent_of_code::solution!(12);

use advent_of_code::template::RunType;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use anyhow::{Context, Result, anyhow};
use aoc_lib::grid::{Direction, Location, Map};

type RoomName = char;
type DoorCosts = [[Option<u64>; 4]; 4];

#[derive(Debug)]
enum MundaneTile {
    Empty,
    Wall,
}

impl TryFrom<char> for MundaneTile {
    type Error = anyhow::Error;

    fn try_from(input: char) -> Result<Self, Self::Error> {
        Ok(match input {
            '.' => Self::Empty,
            '#' => Self::Wall,
            other => {
                return Err(anyhow!("Found unexpected char '{}'", other));
            }
        })
    }
}

#[derive(Debug)]
struct Room {
    recursive: Map<RoomName>,
    doors: [Location; 4],
    mundane_distances: DoorCosts,
}

fn door_locations(mundane: &Map<MundaneTile>) -> Result<[Location; 4]> {
    let n = mundane.0.len();
    if n.is_multiple_of(2) {
        return Err(anyhow!("mundane room must be an odd-sized square"));
    }
    let (mid, last) = (n / 2, n - 1);
    let edge = |dir: &Direction, i: usize| match dir {
        Direction::North => Location(0, i),
        Direction::East => Location(i, last),
        Direction::South => Location(last, i),
        Direction::West => Location(i, 0),
    };
    for dir in Direction::all() {
        let open: Vec<usize> = (0..n)
            .filter(|&i| matches!(mundane.get(&edge(dir, i)), MundaneTile::Empty))
            .collect();
        if open != [mid] {
            return Err(anyhow!("{dir:?} openings at {open:?}, expected only {mid}"));
        }
    }
    Ok(Direction::all().clone().map(|d| edge(&d, mid)))
}

fn shortest_paths<N: Ord + Clone>(
    start: N,
    valid_squares: impl Fn(&N) -> Vec<(u64, N)>,
) -> BTreeMap<N, u64> {
    let mut to_visit = BinaryHeap::new();
    to_visit.push((Reverse(0_u64), 0_u64, start));

    let mut dist_map = BTreeMap::new();

    while let Some((_, dist, current)) = to_visit.pop() {
        if let Some(existing_dist) = dist_map.get(&current)
            && existing_dist <= &dist
        {
            continue;
        }
        dist_map.insert(current.clone(), dist);
        for (cost, next) in valid_squares(&current) {
            if !dist_map.contains_key(&next) {
                to_visit.push((Reverse(dist + cost), dist + cost, next.clone()))
            }
        }
    }

    dist_map
}

fn build_next_layer_costs(room: &Room, child_costs: &BTreeMap<RoomName, DoorCosts>) -> DoorCosts {
    let neighbours = |(loc, door): &(Location, Direction)| {
        let mut out = Vec::new();
        // Cross the child room from this door to one of its other doors.
        let through = &child_costs[room.recursive.get(loc)][door.idx()];
        for exit in Direction::all() {
            if exit != door
                && let Some(cost) = through[exit.idx()]
            {
                out.push((cost, (loc.clone(), exit.clone())));
            }
        }
        // Step through this door into the neighbouring child's facing door.
        if let Some(next) = room.recursive.go_direction(loc, door) {
            out.push((1, (next, door.invert())));
        }
        out
    };

    let mut costs = [[None; 4]; 4];
    for entry in Direction::all() {
        let start = (room.doors[entry.idx()].clone(), entry.clone());
        let dist = shortest_paths(start, neighbours);
        for exit in Direction::all() {
            if exit != entry {
                let target = (room.doors[exit.idx()].clone(), exit.clone());
                costs[entry.idx()][exit.idx()] = dist.get(&target).copied();
            }
        }
    }
    costs
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u64>, anyhow::Error> {
    let mut rooms = BTreeMap::new();
    for room_str in input.split("\n\n\n") {
        let (preamble, grid_strs) = room_str
            .split_once("\n\n")
            .context("failed to split out preamble")?;

        let name = preamble
            .split_once('"')
            .context("failed to split start of room input")?
            .1
            .split_once('"')
            .context("failed to remove room name suffix")?
            .0
            .chars()
            .next()
            .context("failed to get room name")?;

        let (recursive_grid_str, mundane_grid_str) = grid_strs
            .split_once("\n\n")
            .context("failed to separate maps")?;

        let mundane = mundane_grid_str
            .try_into()
            .context("failed to parse recursive grid")?;

        let doors = door_locations(&mundane).context("mundane is invalid")?;

        let mut mundane_distances = [[None; 4]; 4];
        for (d1_idx, d1) in doors.iter().enumerate() {
            let dist_maps = shortest_paths(d1.clone(), |l| {
                let mut out = Vec::new();
                for dir in Direction::all() {
                    if let Some(next) = mundane.go_direction(l, dir)
                        && let MundaneTile::Empty = mundane.get(l)
                    {
                        out.push((1, next.clone()));
                    }
                }
                out
            });
            for (d2_idx, d2) in doors.iter().enumerate() {
                if d1 != d2
                    && let Some(dist) = dist_maps.get(d2)
                {
                    mundane_distances[d1_idx][d2_idx] = Some(*dist);
                }
            }
        }

        rooms.insert(
            name,
            Room {
                recursive: recursive_grid_str
                    .try_into()
                    .context("failed to parse recursive grid")?,
                doors,
                mundane_distances,
            },
        );
    }

    let mut costs: BTreeMap<RoomName, DoorCosts> = rooms
        .iter()
        .map(|(name, room)| (*name, room.mundane_distances))
        .collect();

    // 8 expansions + the initial recursive deployment = 9 lifts
    for _ in 0..=8 {
        costs = rooms
            .iter()
            .map(|(name, room)| (*name, build_next_layer_costs(room, &costs)))
            .collect();
    }
    Ok(costs[&'T'][Direction::West.idx()][Direction::East.idx()])
}

pub fn part_two(_input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    Ok(None)
}

#[cfg(test)]
mod tests_day_12 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(19472200);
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
