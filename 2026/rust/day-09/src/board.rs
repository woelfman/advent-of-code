//! The mainboard grid and deduction of damaged traces by constraint propagation.
//!
//! Every non-obstruction tile is a trace connecting in exactly two directions,
//! and two neighbors agree on whether the edge between them is connected.
//! Each tile keeps the set of shapes still possible; a shape survives only if,
//! in every direction, the neighbor can still agree with it. Propagating that
//! to a fixed point leaves singleton sets for the shapes that can be deduced.

use miette::{Result, miette};
use std::collections::VecDeque;

pub(crate) const N: u8 = 1;
pub(crate) const E: u8 = 2;
pub(crate) const S: u8 = 4;
pub(crate) const W: u8 = 8;
const DIRS: [u8; 4] = [N, E, S, W];

/// Trace shapes: (glyph, connections, base print time).
pub(crate) const SHAPES: [(char, u8, u64); 6] = [
    ('|', N | S, 2),
    ('-', E | W, 3),
    ('F', S | E, 5),
    ('7', S | W, 7),
    ('L', N | E, 11),
    ('J', N | W, 13),
];
const ANY: u8 = (1 << SHAPES.len()) - 1;

fn opposite(d: u8) -> u8 {
    match d {
        N => S,
        S => N,
        E => W,
        _ => E,
    }
}

/// Bitmask over [`SHAPES`] of the shapes still possible for a tile; 0 for an obstruction.
type Domain = u8;

pub struct Board {
    pub(crate) width: usize,
    height: usize,
    pub(crate) tiles: Vec<Domain>,
}

impl Board {
    pub fn parse(input: &str) -> Result<Self> {
        let rows: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |r| r.len());
        let mut tiles = Vec::with_capacity(width * height);
        for (y, row) in rows.iter().enumerate() {
            if row.len() != width {
                return Err(miette!("row {y} has width {}, expected {width}", row.len()));
            }
            for (x, c) in row.chars().enumerate() {
                tiles.push(match c {
                    '#' => 0,
                    '.' => ANY,
                    _ => {
                        let i = SHAPES
                            .iter()
                            .position(|&(g, ..)| g == c)
                            .ok_or_else(|| miette!("unknown tile {c:?} at ({x}, {y})"))?;
                        1 << i
                    }
                });
            }
        }
        Ok(Self {
            width,
            height,
            tiles,
        })
    }

    pub(crate) fn is_trace(&self, i: usize) -> bool {
        self.tiles[i] != 0
    }

    pub(crate) fn neighbor(&self, i: usize, d: u8) -> Option<usize> {
        let (x, y) = (i % self.width, i / self.width);
        match d {
            N => (y > 0).then(|| i - self.width),
            S => (y + 1 < self.height).then(|| i + self.width),
            W => (x > 0).then(|| i - 1),
            _ => (x + 1 < self.width).then(|| i + 1),
        }
    }

    /// Which connection states (bit 0: not connected, bit 1: connected) the
    /// tile at `i` still allows in direction `d`.
    fn allowed(&self, i: usize, d: u8) -> u8 {
        SHAPES
            .iter()
            .enumerate()
            .filter(|&(s, _)| self.tiles[i] & (1 << s) != 0)
            .fold(0, |acc, (_, &(_, conn, _))| {
                acc | if conn & d != 0 { 2 } else { 1 }
            })
    }

    /// Narrow every tile's shapes until nothing more can be ruled out.
    pub fn deduce(&mut self) -> Result<()> {
        let mut queue: VecDeque<usize> = (0..self.tiles.len()).collect();
        let mut queued = vec![true; self.tiles.len()];
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            let before = self.tiles[i];
            if before == 0 {
                continue;
            }
            let mut domain = before;
            for d in DIRS {
                // an obstruction or the edge never connects
                let theirs = self
                    .neighbor(i, d)
                    .filter(|&n| self.tiles[n] != 0)
                    .map_or(1, |n| self.allowed(n, opposite(d)));
                for (s, &(_, conn, _)) in SHAPES.iter().enumerate() {
                    let mine = if conn & d != 0 { 2 } else { 1 };
                    if mine & theirs == 0 {
                        domain &= !(1 << s);
                    }
                }
            }
            if domain == 0 {
                let (x, y) = (i % self.width, i / self.width);
                return Err(miette!("no trace shape fits at ({x}, {y})"));
            }
            if domain != before {
                self.tiles[i] = domain;
                for d in DIRS {
                    if let Some(n) = self.neighbor(i, d)
                        && !queued[n]
                    {
                        queued[n] = true;
                        queue.push_back(n);
                    }
                }
            }
        }
        Ok(())
    }

    /// Total print time of every trace whose shape is known.
    pub fn print_time(&self) -> u64 {
        self.tiles
            .iter()
            .enumerate()
            .filter(|&(_, &t)| t.is_power_of_two())
            .map(|(i, &t)| {
                let (x, y) = (i % self.width, i / self.width);
                let factor = 1 + y as u64 + 1000 * x as u64;
                SHAPES[t.trailing_zeros() as usize].2 * factor
            })
            .sum()
    }

    /// The board with deduced shapes filled in and unknown traces as `.`.
    pub fn render(&self) -> String {
        let mut out = String::with_capacity((self.width + 1) * self.height);
        for row in self.tiles.chunks(self.width) {
            for &t in row {
                out.push(match t {
                    0 => '#',
                    t if t.is_power_of_two() => SHAPES[t.trailing_zeros() as usize].0,
                    _ => '.',
                });
            }
            out.push('\n');
        }
        out
    }
}
