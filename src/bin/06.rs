#![allow(unused_imports)]
advent_of_code::solution!(6);

use anyhow::{Context, Result, anyhow};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::mem;

use aoc_lib::grid::{Direction, Location, Map, UnboundLocation};
use aoc_lib::parse::preamble::*;

use advent_of_code::template::RunType;

type Graph = BTreeMap<u32, BTreeSet<u32>>;

#[derive(Debug, Clone)]
struct Corners {
    top_left: u32,
    top_right: u32,
    bottom_left: u32,
    bottom_right: u32,
}

#[derive(Debug, Clone)]
struct Layer {
    corners: Corners,
    top: Vec<u32>,
    bottom: Vec<u32>,
    left: Vec<u32>,
    right: Vec<u32>,
}

impl Layer {
    fn new(
        graph: &Graph,
        corner_set: &BTreeSet<u32>,
        sides: &BTreeSet<u32>,
        first_corner: u32,
    ) -> Result<Self> {
        let (start_side_1, start_side_2) = Self::get_first_sides(graph, first_corner, sides)
            .context("failed to get outbound from corners")?;

        let (side_1, next_corner_1, last_side_1) =
            Self::walk_side(graph, start_side_1, first_corner, corner_set, sides);
        let (side_2, next_corner_2, last_side_2) =
            Self::walk_side(graph, start_side_2, first_corner, corner_set, sides);

        let start_side_3 = {
            let (a, b) = Self::get_first_sides(graph, next_corner_1, sides)
                .context("failed to get outbound from next_corner_1")?;
            if a == last_side_1 { b } else { a }
        };
        let start_side_4 = {
            let (a, b) = Self::get_first_sides(graph, next_corner_2, sides)
                .context("failed to get outbound from next_corner_2")?;
            if a == last_side_2 { b } else { a }
        };

        let (side_3, final_corner_1, _) =
            Self::walk_side(graph, start_side_3, next_corner_1, corner_set, sides);
        let (side_4, final_corner_2, _) =
            Self::walk_side(graph, start_side_4, next_corner_2, corner_set, sides);
        if final_corner_1 != final_corner_2 {
            return Err(anyhow!(
                "got non-equal final corners: {} != {}",
                final_corner_1,
                final_corner_2
            ));
        }

        Ok(Self {
            corners: Corners {
                top_left: first_corner,
                top_right: next_corner_1,
                bottom_right: final_corner_1,
                bottom_left: next_corner_2,
            },
            top: side_1,
            bottom: side_4,
            left: side_2,
            right: side_3,
        })
    }

    fn get_first_sides(graph: &Graph, corner: u32, sides: &BTreeSet<u32>) -> Result<(u32, u32)> {
        let next: Vec<u32> = graph
            .get(&corner)
            .unwrap()
            .iter()
            .filter(|n| sides.contains(n))
            .cloned()
            .collect();

        if next.len() == 2 {
            Ok((next[0], next[1]))
        } else {
            Err(anyhow!(
                "got more than 2 sides from corner {}: {:?}",
                corner,
                next
            ))
        }
    }

    fn walk_side(
        graph: &Graph,
        mut current: u32,
        mut prev: u32,
        corners: &BTreeSet<u32>,
        sides: &BTreeSet<u32>,
    ) -> (Vec<u32>, u32, u32) {
        let mut out = Vec::new();
        loop {
            out.push(current);
            for outbound in graph.get(&current).unwrap() {
                if outbound == &prev {
                    continue;
                }
                if corners.contains(outbound) {
                    return (out, *outbound, current);
                }
                if !sides.contains(outbound) {
                    continue;
                }
                prev = current;
                current = *outbound;
                break;
            }
        }
    }
}

fn build_graph(input: &str) -> Result<Graph> {
    let lines: Vec<(u32, Vec<u32>)> = parse_input(
        LineSplitter,
        ParseTuple2(ParseFromStr, SplitDelim(ParseFromStr, ","), "-"),
        input,
    )
    .context("failed to parse input")?;
    let mut graph = BTreeMap::new();
    for (first, rest) in lines {
        for other in rest {
            graph
                .entry(first)
                .or_insert_with(BTreeSet::new)
                .insert(other);
            graph
                .entry(other)
                .or_insert_with(BTreeSet::new)
                .insert(first);
        }
    }
    Ok(graph)
}

fn write_layer(map: &mut Map<u32>, layer: &Layer, top_left_loc: &Location) -> Result<()> {
    // Fill in top row
    *map.get_mut(top_left_loc) = layer.corners.top_left;
    let mut loc = top_left_loc.clone();
    for value in &layer.top {
        loc = map
            .go_direction(&loc, &Direction::East)
            .context("Failed to write top edge")?;
        *map.get_mut(&loc) = *value;
    }
    loc = map
        .go_direction(&loc, &Direction::East)
        .context("Failed to write top right corner")?;
    *map.get_mut(&loc) = layer.corners.top_right;

    // Fill in right side
    for value in &layer.right {
        loc = map
            .go_direction(&loc, &Direction::South)
            .context("Failed to write right edge")?;
        *map.get_mut(&loc) = *value;
    }
    loc = map
        .go_direction(&loc, &Direction::South)
        .context("Failed to write bottom right corner")?;
    *map.get_mut(&loc) = layer.corners.bottom_right;

    // Fill in left side
    let mut loc = top_left_loc.clone();
    for value in &layer.left {
        loc = map
            .go_direction(&loc, &Direction::South)
            .context("Failed to write left edge")?;
        *map.get_mut(&loc) = *value;
    }
    loc = map
        .go_direction(&loc, &Direction::South)
        .context("Failed to write bottom left corner")?;
    *map.get_mut(&loc) = layer.corners.bottom_left;

    // Fill in bottom row
    for value in &layer.bottom {
        loc = map
            .go_direction(&loc, &Direction::East)
            .context("Failed to write bottom edge")?;
        *map.get_mut(&loc) = *value;
    }

    Ok(())
}

fn build_map(graph: &Graph, corner_idx: usize) -> Result<Map<u32>> {
    let mut corners = BTreeSet::new();
    let mut edges = BTreeSet::new();
    for (node, outbound) in graph.iter() {
        if outbound.len() == 2 {
            corners.insert(*node);
        } else if outbound.len() == 3 {
            edges.insert(*node);
        }
    }

    let size = (corners.len() + edges.len()) / 4 + 1;

    let mut map = Map::from_dimensions(size, size, |_| 0);
    let mut top_left_loc = map
        .get_location(0, 0)
        .context("failed to get location 0,0")?;

    let first_corner = *corners
        .iter()
        .nth(corner_idx)
        .context("failed to find first corner")?;

    let current_layer =
        Layer::new(graph, &corners, &edges, first_corner).context("failed to build first layer")?;
    write_layer(&mut map, &current_layer, &top_left_loc).context("failed to write first layer")?;

    let mut seen: BTreeSet<u32> = BTreeSet::new();
    seen.extend(corners);
    seen.extend(edges);
    while seen.len() != graph.len() {
        let up = map
            .go_direction(&top_left_loc, &Direction::East)
            .context("failed to first next right")?;
        let up_value = map.get(&up);
        let left = map
            .go_direction(&top_left_loc, &Direction::South)
            .context("failed to first next down")?;
        let left_value = map.get(&left);

        let mut new_top_left = None;
        let mut corners = BTreeSet::new();
        let mut edges = BTreeSet::new();
        for (node, all_outbound) in graph.iter() {
            if seen.contains(node) {
                continue;
            }
            let outbound: Vec<u32> = all_outbound
                .iter()
                .cloned()
                .filter(|n| !seen.contains(n))
                .collect();

            if outbound.len() <= 2 {
                if all_outbound.contains(up_value) && all_outbound.contains(left_value) {
                    new_top_left = Some(*node);
                }
                corners.insert(*node);
            } else if outbound.len() == 3 {
                edges.insert(*node);
            }
        }

        top_left_loc = map
            .go_direction(&top_left_loc, &Direction::East)
            .context("failed to move top_left east")?;
        top_left_loc = map
            .go_direction(&top_left_loc, &Direction::South)
            .context("failed to move top_left south")?;
        let top_left_node = new_top_left.context("no top left corner found!")?;

        if !edges.is_empty() {
            let current_layer = Layer::new(graph, &corners, &edges, top_left_node)
                .context("failed to build first layer")?;
            write_layer(&mut map, &current_layer, &top_left_loc)
                .context("failed to write first layer")?;
        } else {
            *map.get_mut(&top_left_loc) = top_left_node;
        }

        seen.extend(corners);
        seen.extend(edges);
    }

    Ok(map)
}

struct Translator {
    swap: bool,
    scale_row: i64,
    scale_col: i64,
    offset: (i64, i64),
}

impl Translator {
    fn fit(known_points: &[(Location, UnboundLocation); 3]) -> Result<Self> {
        let mut matches = Vec::new();
        for swap in [false, true] {
            for scale_row in [1, -1] {
                for scale_col in [1, -1] {
                    let mut t = Translator {
                        swap,
                        scale_row,
                        scale_col,
                        offset: (0, 0),
                    };
                    let (loc0, UnboundLocation(ar, ac)) = &known_points[0];
                    let UnboundLocation(tr, tc) = t.scale(loc0);
                    t.offset = (ar - tr, ac - tc);

                    let fits = known_points
                        .iter()
                        .all(|(loc, known_location)| &t.apply(loc) == known_location);
                    if fits {
                        matches.push(t);
                    }
                }
            }
        }

        match matches.len() {
            1 => Ok(matches.into_iter().next().unwrap()),
            0 => Err(anyhow!("no symmetry fits the known locations")),
            many => Err(anyhow!("ambiguous fit, {} symmetries match", many)),
        }
    }

    fn apply(&self, loc: &Location) -> UnboundLocation {
        let scaled = self.scale(loc);
        UnboundLocation(scaled.0 + self.offset.0, scaled.1 + self.offset.1)
    }

    fn scale(&self, loc: &Location) -> UnboundLocation {
        let (a, b) = if self.swap {
            (loc.1, loc.0)
        } else {
            (loc.0, loc.1)
        };
        UnboundLocation(self.scale_row * a as i64, self.scale_col * b as i64)
    }
}

pub fn part_one(input: &str, _run_type: RunType) -> Result<Option<u32>, anyhow::Error> {
    let graph = build_graph(input).context("failed to build graph")?;
    let map = build_map(&graph, 0).context("failed to build grid")?;

    let mid = map.width().context("failed to get width")? / 2;
    let mid_loc = map.get_location(mid, mid).context("failed to get middle")?;

    Ok(Some(*map.get(&mid_loc)))
}

pub fn part_two(input: &str, run_type: RunType) -> Result<Option<String>, anyhow::Error> {
    let (target, known_locations) = match run_type {
        RunType::Real => (
            2026,
            (
                UnboundLocation(47, 30),
                UnboundLocation(29, 59),
                UnboundLocation(56, 35),
            ),
        ),
        RunType::Example => (
            7,
            (
                UnboundLocation(11, 20),
                UnboundLocation(10, 22),
                UnboundLocation(12, 20),
            ),
        ),
    };
    let graph = build_graph(input).context("failed to build graph")?;
    let map = build_map(&graph, 0).context("failed to build grid")?;

    let l1 = map.find(|(_, n)| **n == 1).context("failed to find l1")?;
    let l2 = map.find(|(_, n)| **n == 2).context("failed to find l2")?;
    let l3 = map.find(|(_, n)| **n == 3).context("failed to find l3")?;

    let target_loc = map
        .find(|(_, n)| **n == target)
        .context("failed to find target")?;

    println!("{:?} -> {:?}", l1, known_locations.0);
    println!("{:?} -> {:?}", l2, known_locations.1);
    println!("{:?} -> {:?}", l3, known_locations.2);
    println!("{:?} -> {:?}", target_loc, target);

    let loc_table = [
        (l1, known_locations.0),
        (l2, known_locations.1),
        (l3, known_locations.2),
    ];
    let translator = Translator::fit(&loc_table).context("failed to find single fit")?;
    let out = translator.apply(&target_loc);
    println!("{:?}", out);

    Ok(Some(format!("{},{}", out.0, out.1)))
}

#[cfg(test)]
mod tests_day_6 {
    use super::*;

    #[test]
    fn test_part_one() -> anyhow::Result<()> {
        let expected = Some(6);
        let input = &advent_of_code::template::read_file_part("examples", DAY, 1);
        assert!(expected.is_none() || !input.is_empty(), "example 1 empty!");
        let result = part_one(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_part_two() -> anyhow::Result<()> {
        let expected = Some("12,22".to_string());
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        assert!(expected.is_none() || !input.is_empty(), "example 2 empty!");
        let result = part_two(input, RunType::Example)?;
        assert_eq!(result, expected);
        Ok(())
    }
}
