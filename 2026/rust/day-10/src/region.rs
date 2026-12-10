//! One isolated region of the lake: robots, shelters, and the paths between them.
//!
//! Robots are interchangeable, so the fewest instructions is the cheapest assignment of
//! robots to distinct shelters by shortest-path distance. Collisions never cost extra:
//! whenever one robot's route runs through another, the two can trade roles and the
//! blocked robot walks the rest of the route instead (Yu & LaValle, unlabeled agents).

use std::collections::VecDeque;

use miette::{Result, bail, ensure};
use pathfinding::prelude::{Matrix, astar, kuhn_munkres_min};

#[derive(Debug)]
pub struct Region {
    width: usize,
    open: Vec<bool>,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

impl Region {
    /// Parse every blank-line-separated region in the input.
    pub fn parse_all(input: &str) -> Result<Vec<Self>> {
        input
            .split("\n\n")
            .filter(|block| !block.trim().is_empty())
            .map(Self::parse)
            .collect()
    }

    pub fn parse(block: &str) -> Result<Self> {
        let rows: Vec<&str> = block.lines().filter(|l| !l.is_empty()).collect();
        let width = rows.first().map_or(0, |r| r.len());
        ensure!(width > 0, "empty region");
        let (mut open, mut robots, mut shelters) = (Vec::new(), Vec::new(), Vec::new());
        for (r, row) in rows.iter().enumerate() {
            ensure!(
                row.len() == width,
                "row {r} is {} wide, expected {width}",
                row.len()
            );
            for (c, b) in row.bytes().enumerate() {
                let i = r * width + c;
                match b {
                    b'#' => open.push(false),
                    b'.' => open.push(true),
                    b'@' => {
                        open.push(true);
                        robots.push(i);
                    }
                    b'S' => {
                        open.push(true);
                        shelters.push(i);
                    }
                    _ => {
                        bail!("unknown tile {:?} at row {r}, column {c}", b as char);
                    }
                }
            }
        }
        ensure!(
            robots.len() <= shelters.len(),
            "{} robots but only {} shelters",
            robots.len(),
            shelters.len()
        );
        Ok(Self {
            width,
            open,
            robots,
            shelters,
        })
    }

    /// Open neighbors of tile `i`, in the order up, down, left, right (`None` where blocked).
    fn neighbors(&self, i: usize) -> [Option<usize>; 4] {
        let (r, c) = (i / self.width, i % self.width);
        [
            r.checked_sub(1).map(|r| r * self.width + c),
            Some(i + self.width),
            c.checked_sub(1).map(|c| r * self.width + c),
            (c + 1 < self.width).then_some(i + 1),
        ]
        .map(|n| n.filter(|&n| self.open.get(n) == Some(&true)))
    }

    /// Shortest-path distance from `start` to every tile (`None` if unreachable).
    fn distances(&self, start: usize) -> Vec<Option<u32>> {
        let mut dist = vec![None; self.open.len()];
        dist[start] = Some(0);
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            let d = dist[i].unwrap_or_default() + 1;
            for n in self.neighbors(i).into_iter().flatten() {
                if dist[n].is_none() {
                    dist[n] = Some(d);
                    queue.push_back(n);
                }
            }
        }
        dist
    }

    /// Fewest instructions to put every robot in its own shelter.
    pub fn fewest_instructions(&self) -> Result<u64> {
        if self.robots.is_empty() {
            return Ok(0);
        }
        // unreachable pairs cost more than any real assignment, so they're only chosen if forced
        let unreachable =
            i64::try_from(self.open.len() * self.robots.len() + 1).unwrap_or(i64::MAX);
        let costs = Matrix::from_rows(self.robots.iter().map(|&robot| {
            let dist = self.distances(robot);
            self.shelters
                .iter()
                .map(|&s| dist[s].map_or(unreachable, i64::from))
                .collect::<Vec<_>>()
        }))
        .map_err(|e| miette::miette!("{e}"))?;
        let (total, _) = kuhn_munkres_min(&costs);
        ensure!(total < unreachable, "some robot can't reach a free shelter");
        Ok(total.unsigned_abs())
    }

    /// Fewest broadcast instructions (every robot moves the same way, if it can) until
    /// every robot is in a shelter at once.
    ///
    /// Only regions where each robot is walled off from the others are supported: the
    /// puzzle never says what happens when broadcast robots bump into each other, and
    /// isolation makes "its own shelter" automatic.
    pub fn fewest_broadcast_instructions(&self) -> Result<u64> {
        let compartments = self
            .robots
            .iter()
            .map(|&robot| self.compartment(robot))
            .collect::<Result<Vec<_>>>()?;
        let bits: u32 = compartments.iter().map(|c| c.bits).sum();
        ensure!(
            bits <= u64::BITS,
            "{bits} bits of robot state don't fit in a u64"
        );

        // pack each robot's local tile index into its own bit field; the start tile is local 0
        let shifts: Vec<u32> = compartments
            .iter()
            .scan(0, |at, c| {
                let shift = *at;
                *at += c.bits;
                Some(shift)
            })
            .collect();
        let (compartments, shifts) = (&compartments, &shifts);
        let field = move |state: u64, k: usize| {
            let mask = (1u64 << compartments[k].bits) - 1;
            usize::try_from((state >> shifts[k]) & mask).unwrap_or_default()
        };

        let path = astar(
            &0u64,
            |&state| {
                (0..4).map(move |dir| {
                    let next = compartments.iter().enumerate().fold(0u64, |acc, (k, c)| {
                        acc | (c.step[field(state, k)][dir] as u64) << shifts[k]
                    });
                    (next, 1u64)
                })
            },
            // each instruction moves a robot at most one tile closer
            |&state| {
                compartments
                    .iter()
                    .enumerate()
                    .map(|(k, c)| u64::from(c.to_shelter[field(state, k)]))
                    .max()
                    .unwrap_or_default()
            },
            |&state| {
                compartments
                    .iter()
                    .enumerate()
                    .all(|(k, c)| c.to_shelter[field(state, k)] == 0)
            },
        );
        match path {
            Some((_, cost)) => Ok(cost),
            None => {
                bail!("no broadcast sequence shelters every robot");
            }
        }
    }

    /// The tiles one robot can reach, renumbered from 0 at its start.
    fn compartment(&self, robot: usize) -> Result<Compartment> {
        let dist = self.distances(robot);
        let tiles: Vec<usize> = (0..self.open.len())
            .filter(|&i| dist[i].is_some())
            .collect();
        let mut local = vec![usize::MAX; self.open.len()];
        local[robot] = 0;
        let mut ordered = vec![robot];
        for &t in tiles.iter().filter(|&&t| t != robot) {
            local[t] = ordered.len();
            ordered.push(t);
        }
        let others = self
            .robots
            .iter()
            .filter(|&&r| r != robot && dist[r].is_some())
            .count();
        ensure!(
            others == 0,
            "robots share a compartment; broadcast collisions aren't modeled"
        );
        let shelters: Vec<usize> = self
            .shelters
            .iter()
            .copied()
            .filter(|&s| dist[s].is_some())
            .collect();
        ensure!(!shelters.is_empty(), "a robot can't reach any shelter");

        let step = ordered
            .iter()
            .map(|&t| self.neighbors(t).map(|n| n.map_or(local[t], |n| local[n])))
            .collect();
        let mut to_shelter = vec![u32::MAX; ordered.len()];
        for s in shelters {
            // distances are symmetric, so BFS from the shelter gives tile -> shelter
            let from_shelter = self.distances(s);
            for (l, &t) in ordered.iter().enumerate() {
                if let Some(d) = from_shelter[t] {
                    to_shelter[l] = to_shelter[l].min(d);
                }
            }
        }
        let bits = usize::BITS - (ordered.len() - 1).leading_zeros();
        Ok(Compartment {
            bits,
            step,
            to_shelter,
        })
    }
}

/// One robot's reachable tiles, by local index.
struct Compartment {
    /// bits needed to store a local index
    bits: u32,
    /// `step[tile][dir]`: where an up/down/left/right instruction leaves the robot
    step: Vec<[usize; 4]>,
    /// distance from each tile to the nearest shelter
    to_shelter: Vec<u32>,
}
