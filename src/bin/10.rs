advent_of_code::solution!(10);

use advent_of_code::template::RunType;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use anyhow::{Context, Result, anyhow};
use aoc_lib::grid::{Direction, Location, Map};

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

trait Seeker<W>: Sized {
    fn initial_weight(&self) -> W;
    fn at_target(&self, map: &Map<Tile>) -> bool;
    fn get_next(&self, map: &Map<Tile>, dist: usize) -> Vec<(Self, W)>;
}

impl Seeker<Reverse<usize>> for Location {
    fn initial_weight(&self) -> Reverse<usize> {
        Reverse(0)
    }

    fn at_target(&self, map: &Map<Tile>) -> bool {
        matches!(map.get(self), Tile::Robot)
    }

    fn get_next(&self, map: &Map<Tile>, dist: usize) -> Vec<(Location, Reverse<usize>)> {
        let mut out = Vec::new();
        for direction in Direction::all() {
            if let Some(next) = map.go_direction(self, direction)
                && !matches!(map.get(&next), Tile::Solid)
            {
                out.push((next.clone(), Reverse(dist + 1)))
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
struct RobotCollection<'a> {
    current_locations: Vec<Location>,
    weights: &'a BTreeMap<Location, usize>,
}

// Identity is the robots' positions only: two states at the same positions
// are the same search node, whatever path got them there.
impl PartialEq for RobotCollection<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.current_locations == other.current_locations
    }
}

impl Eq for RobotCollection<'_> {}

impl PartialOrd for RobotCollection<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RobotCollection<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.current_locations.cmp(&other.current_locations)
    }
}

impl<'a> Seeker<Reverse<usize>> for RobotCollection<'a> {
    fn initial_weight(&self) -> Reverse<usize> {
        Reverse(0)
    }

    fn at_target(&self, map: &Map<Tile>) -> bool {
        for l in &self.current_locations {
            if !matches!(map.get(l), Tile::Shelter) {
                return false;
            }
        }
        true
    }

    fn get_next(&self, map: &Map<Tile>, dist: usize) -> Vec<(RobotCollection<'a>, Reverse<usize>)> {
        let mut out = Vec::new();
        for direction in Direction::all() {
            let mut max_weight = 0;
            let mut num_valid = 0;
            let mut next_locations = Vec::with_capacity(self.current_locations.len());
            for l in &self.current_locations {
                if let Some(next) = map.go_direction(l, direction) {
                    let next_location = match map.get(&next) {
                        Tile::Solid => l.clone(),
                        _ => {
                            num_valid += 1;
                            next
                        }
                    };
                    max_weight =
                        std::cmp::max(max_weight, *self.weights.get(&next_location).unwrap());
                    next_locations.push(next_location);
                } else {
                    num_valid = 0;
                    break;
                }
            }
            if num_valid != 0 {
                out.push((
                    RobotCollection {
                        current_locations: next_locations,
                        weights: self.weights,
                    },
                    Reverse(dist + 1 + max_weight),
                ));
            }
        }
        out
    }
}

struct RobotHome {
    shelter: Location,
    robot: Location,
}

fn shortest_path<W: Ord, T: Seeker<W> + Ord + Clone>(
    map: &Map<Tile>,
    initial: T,
    bail_early: bool,
) -> BTreeMap<T, usize> {
    let mut to_visit = BinaryHeap::new();
    to_visit.push((initial.initial_weight(), 0_usize, initial));

    let mut dist_map: BTreeMap<T, usize> = BTreeMap::new();

    while let Some((_, dist, current)) = to_visit.pop() {
        if let Some(existing_dist) = dist_map.get(&current)
            && existing_dist <= &dist
        {
            continue;
        }
        dist_map.insert(current.clone(), dist);
        if bail_early && current.at_target(map) {
            return dist_map;
        }
        for (next, weight) in current.get_next(map, dist) {
            if !dist_map.contains_key(&next) {
                to_visit.push((weight, dist + 1, next.clone()))
            }
        }
    }

    dist_map
}

fn find_robots_and_shelters(map: &Map<Tile>) -> Result<Vec<RobotHome>> {
    let mut shelters = Vec::new();
    for row in map.iter() {
        for (l, value) in row {
            if let Tile::Shelter = value {
                shelters.push(l);
            }
        }
    }
    let mut pairs = Vec::new();
    for shelter in shelters {
        let mut robot = None;
        let mut seen = BTreeSet::new();
        let mut to_visit = vec![shelter.clone()];
        while let Some(current) = to_visit.pop() {
            if seen.contains(&current) {
                continue;
            }
            seen.insert(current.clone());

            match map.get(&current) {
                Tile::Shelter => {
                    if current != shelter {
                        return Err(anyhow!("Multiple shelters in 1 region!"));
                    }
                }
                Tile::Robot => {
                    if robot.is_some() {
                        return Err(anyhow!("Multiple robots in 1 region!"));
                    } else {
                        robot = Some(current.clone());
                    }
                }
                _ => {}
            }
            for direction in Direction::all() {
                if let Some(next) = map.go_direction(&current, direction)
                    && !matches!(map.get(&next), Tile::Solid)
                {
                    to_visit.push(next.clone());
                }
            }
        }

        match robot {
            Some(robot) => pairs.push(RobotHome { shelter, robot }),
            None => {
                return Err(anyhow!("No robot found in region"));
            }
        }
    }

    Ok(pairs)
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let mut maps: Vec<Map<Tile>> = Vec::new();
    for map_str in input.split("\n\n") {
        maps.push(map_str.try_into().context("failed to parse map")?);
    }

    let mut total_dist = 1;
    for map in maps.iter() {
        let mut region_dist = 0;
        let robot_homes =
            find_robots_and_shelters(map).context("failed to find robots and shelters")?;
        for RobotHome { shelter, robot } in robot_homes.iter() {
            let dist_map = shortest_path(map, shelter.clone(), true);
            region_dist += dist_map.get(robot).context("expected to find robot")?;
        }
        total_dist *= region_dist;
    }
    Ok(Some(total_dist))
}

pub fn part_two(input: &str, _run_type: RunType) -> Result<Option<usize>, anyhow::Error> {
    let mut maps: Vec<Map<Tile>> = Vec::new();
    for map_str in input.split("\n\n") {
        maps.push(map_str.try_into().context("failed to parse map")?);
    }

    let mut total_dist = 1;
    for map in maps.iter() {
        let robot_homes =
            find_robots_and_shelters(map).context("failed to find robots and shelters")?;

        let mut robot_weights = BTreeMap::new();
        for home in robot_homes.iter() {
            robot_weights.extend(shortest_path(map, home.shelter.clone(), false));
        }

        let dist_map = shortest_path(
            map,
            RobotCollection {
                current_locations: robot_homes.iter().map(|h| h.robot.clone()).collect(),
                weights: &robot_weights,
            },
            true,
        );

        let goal = RobotCollection {
            current_locations: robot_homes.iter().map(|h| h.shelter.clone()).collect(),
            weights: &robot_weights,
        };
        let region_dist = dist_map.get(&goal).context("no path to all shelters")?;
        total_dist *= region_dist;
    }
    Ok(Some(total_dist))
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
        let expected = Some(21 * 16 * 34);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
