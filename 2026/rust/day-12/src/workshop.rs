//! The space-warped workshop: room types that expand recursively into grids of rooms, and
//! finally into mundane mazes whose four doors sit at the middle of each outer wall.
//!
//! The fully expanded map is far too big to search, so distances are computed per room type
//! and expansion level, between the four doors in the middle of each side of the block that
//! room type fills. Every such distance is a real path, so the answer is never too small, and
//! it is exact if every other door along a block's edge leads nowhere: it opens into a
//! sub-block which it connects to none of that sub-block's other doors. [`Schematic::crossing`]
//! checks this at every level and reports whether it held.
//!
//! It holds for the real input. It fails for the puzzle's example, whose rooms connect all four
//! doors, yet there the middle-door answer still matches a brute-force search (see the tests).

use miette::{Result, ensure, miette};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use winnow::ascii::{line_ending, multispace0, multispace1, space0, space1};
use winnow::combinator::{delimited, eof, preceded, separated, terminated};
use winnow::prelude::*;
use winnow::token::{any, take_while};

/// Door sides, in the index order of [`Ports`].
const LEFT: usize = 0;
const UP: usize = 1;
const RIGHT: usize = 2;
const DOWN: usize = 3;
const SIDES: [usize; 4] = [LEFT, UP, RIGHT, DOWN];

fn opposite(side: usize) -> usize {
    (side + 2) % 4
}

/// Result of [`Schematic::crossing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
    /// Fewest steps using only blocks' middle doors, or `None` if that finds no path.
    pub steps: Option<u64>,
    /// Whether every off-middle door is a dead end, making `steps` the true fewest steps.
    /// Otherwise `steps` is an upper bound.
    pub exact: bool,
}

/// Position of the `i`th sub-block along `side` of an `n`x`n` grid.
fn edge(n: usize, side: usize, i: usize) -> (usize, usize) {
    match side {
        LEFT => (i, 0),
        UP => (0, i),
        RIGHT => (i, n - 1),
        _ => (n - 1, i),
    }
}

/// Fewest steps between a block's middle doors (`[from][to]`, sides left, up, right, down),
/// or `None` if one cannot reach the other inside the block.
pub type Ports = [[Option<u64>; 4]; 4];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// Room names filling this room in recursive mode.
    pub recursive: Vec<Vec<char>>,
    /// Open floor (`true`) and walls of this room in mundane mode.
    pub mundane: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schematic {
    pub rooms: HashMap<char, Room>,
    /// Side length of every recursive diagram.
    pub fanout: usize,
    /// Side length of every mundane diagram.
    pub size: usize,
}

impl Schematic {
    pub fn parse(input: &str) -> Result<Self> {
        let parsed: Vec<(char, Vec<&str>, Vec<&str>)> =
            terminated(separated(1.., room, multispace1), (multispace0, eof))
                .parse(input.trim_start())
                .map_err(|e| miette!("bad schematic:\n{e}"))?;
        let fanout = parsed[0].1.len();
        let size = parsed[0].2.len();
        ensure!(
            fanout % 2 == 1,
            "recursive diagrams are {fanout} wide; need odd"
        );
        ensure!(size % 2 == 1, "mundane diagrams are {size} wide; need odd");
        let mut rooms = HashMap::new();
        for (name, recursive, mundane) in parsed {
            ensure!(
                is_square(&recursive, fanout),
                "room {name:?}: recursive diagram is not {fanout}x{fanout}"
            );
            ensure!(
                is_square(&mundane, size),
                "room {name:?}: mundane diagram is not {size}x{size}"
            );
            let mundane = mundane
                .iter()
                .map(|row| {
                    row.chars()
                        .map(|c| match c {
                            '.' => Ok(true),
                            '#' => Ok(false),
                            _ => Err(miette!("room {name:?}: bad mundane tile {c:?}")),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;
            check_walls(name, &mundane)?;
            let recursive = recursive.iter().map(|row| row.chars().collect()).collect();
            let room = Room { recursive, mundane };
            ensure!(
                rooms.insert(name, room).is_none(),
                "room {name:?} defined twice"
            );
        }
        for (name, room) in &rooms {
            for c in room.recursive.iter().flatten() {
                ensure!(
                    rooms.contains_key(c),
                    "room {name:?} uses undefined room {c:?}"
                );
            }
        }
        Ok(Schematic {
            rooms,
            fanout,
            size,
        })
    }

    /// Room types that a recursive deployment of `start` can ever contain, `start` included.
    fn reachable(&self, start: char) -> Result<Vec<char>> {
        ensure!(self.rooms.contains_key(&start), "no room {start:?}");
        let mut seen = HashSet::from([start]);
        let mut stack = vec![start];
        while let Some(name) = stack.pop() {
            for &c in self.rooms[&name].recursive.iter().flatten() {
                if seen.insert(c) {
                    stack.push(c);
                }
            }
        }
        let mut names: Vec<char> = seen.into_iter().collect();
        names.sort_unstable();
        Ok(names)
    }

    /// Fewest steps from the leftmost to the rightmost column after deploying `start`
    /// recursively, expanding `expansions` times, and deploying everything mundanely.
    pub fn crossing(&self, start: char, expansions: usize) -> Result<Crossing> {
        let names = self.reachable(start)?;
        // level 0: each room deployed mundanely
        let mut ports: HashMap<char, Ports> = names
            .iter()
            .map(|&c| (c, mundane_ports(&self.rooms[&c].mundane)))
            .collect();
        let mut exact = true;
        // level k + 1: each room deployed recursively, then its level-k contents
        for level in 1..=expansions + 1 {
            let mut next = HashMap::with_capacity(names.len());
            for &c in &names {
                if let Some((sub, at)) = self.live_off_middle_door(c, &ports) {
                    if exact {
                        tracing::warn!(level, room = ?c, ?sub, ?at, "off-middle door is usable");
                    }
                    exact = false;
                }
                next.insert(c, self.recursive_ports(c, &ports)?);
            }
            ports = next;
            tracing::debug!(level, ?start, ports = ?ports[&start], "level");
        }
        Ok(Crossing {
            steps: ports[&start][LEFT][RIGHT],
            exact,
        })
    }

    /// A sub-block on the edge of room `name` (deployed recursively, contents having door
    /// distances `inner`) whose door in that edge, off the middle, connects to another of its
    /// doors; with its position.
    fn live_off_middle_door(
        &self,
        name: char,
        inner: &HashMap<char, Ports>,
    ) -> Option<(char, (usize, usize))> {
        let grid = &self.rooms[&name].recursive;
        let n = self.fanout;
        SIDES.into_iter().find_map(|side| {
            (0..n).filter(|&i| i != n / 2).find_map(|i| {
                let (r, c) = edge(n, side, i);
                let sub = grid[r][c];
                let live = SIDES
                    .iter()
                    .any(|&t| t != side && inner[&sub][side][t].is_some());
                live.then_some((sub, (r, c)))
            })
        })
    }

    /// Middle-door distances of room `name` deployed recursively, its contents having
    /// middle-door distances `inner`.
    fn recursive_ports(&self, name: char, inner: &HashMap<char, Ports>) -> Result<Ports> {
        let grid = &self.rooms[&name].recursive;
        let n = self.fanout;
        let mid = n / 2;
        let edge = |side, i| edge(n, side, i);
        let mut out = [[None; 4]; 4];
        for from in SIDES {
            let (r, c) = edge(from, mid);
            let dist = self.dijkstra(grid, inner, (r, c, from))?;
            for to in SIDES {
                let (r, c) = edge(to, mid);
                out[from][to] = dist.get(&(r, c, to)).copied();
            }
        }
        Ok(out)
    }

    /// Distances from one door of one sub-block to every door of every sub-block in `grid`.
    fn dijkstra(
        &self,
        grid: &[Vec<char>],
        inner: &HashMap<char, Ports>,
        source: (usize, usize, usize),
    ) -> Result<HashMap<(usize, usize, usize), u64>> {
        let n = self.fanout;
        let mut dist = HashMap::from([(source, 0u64)]);
        let mut heap = BinaryHeap::from([Reverse((0u64, source))]);
        while let Some(Reverse((d, node @ (r, c, side)))) = heap.pop() {
            if dist[&node] < d {
                continue;
            }
            let mut relax = |next, step: u64| -> Result<()> {
                let nd = d.checked_add(step).ok_or_else(|| miette!("u64 overflow"))?;
                if dist.get(&next).is_none_or(|&old| nd < old) {
                    dist.insert(next, nd);
                    heap.push(Reverse((nd, next)));
                }
                Ok(())
            };
            // across this sub-block to another of its doors
            for to in SIDES {
                if let Some(step) = inner[&grid[r][c]][side][to].filter(|_| to != side) {
                    relax((r, c, to), step)?;
                }
            }
            // through the door into the neighboring sub-block
            let (dr, dc) = [(0, -1), (-1, 0), (0, 1), (1, 0)][side];
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if (0..n as isize).contains(&nr) && (0..n as isize).contains(&nc) {
                relax((nr as usize, nc as usize, opposite(side)), 1)?;
            }
        }
        Ok(dist)
    }

    /// The fully expanded map as open (`true`) and wall tiles. Only for small `expansions`.
    pub fn render(&self, start: char, expansions: usize) -> Result<Vec<Vec<bool>>> {
        ensure!(self.rooms.contains_key(&start), "no room {start:?}");
        let mut names = self.rooms[&start].recursive.clone();
        for _ in 0..expansions {
            names = expand(&names, self.fanout, |c| &self.rooms[&c].recursive);
        }
        Ok(expand(&names, self.size, |c| &self.rooms[&c].mundane))
    }
}

/// Replace each cell of `grid` by its `k`x`k` tile.
fn expand<'a, T: Copy, U: Copy + 'a>(
    grid: &[Vec<T>],
    k: usize,
    tile: impl Fn(T) -> &'a Vec<Vec<U>>,
) -> Vec<Vec<U>> {
    let mut out = Vec::with_capacity(grid.len() * k);
    for row in grid {
        for i in 0..k {
            out.push(
                row.iter()
                    .flat_map(|&t| tile(t)[i].iter().copied())
                    .collect(),
            );
        }
    }
    out
}

fn mundane_ports(maze: &[Vec<bool>]) -> Ports {
    let n = maze.len();
    let mid = n / 2;
    let doors = [(mid, 0), (0, mid), (mid, n - 1), (n - 1, mid)];
    let mut out = [[None; 4]; 4];
    for from in SIDES {
        let dist = bfs(maze, doors[from]);
        for to in SIDES {
            out[from][to] = dist[doors[to].0][doors[to].1];
        }
    }
    out
}

fn bfs(maze: &[Vec<bool>], start: (usize, usize)) -> Vec<Vec<Option<u64>>> {
    let n = maze.len();
    let mut dist = vec![vec![None; n]; n];
    dist[start.0][start.1] = Some(0);
    let mut queue = std::collections::VecDeque::from([start]);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap_or_default() + 1;
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            if nr < n && nc < n && maze[nr][nc] && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d);
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

fn is_square(rows: &[&str], n: usize) -> bool {
    rows.len() == n && rows.iter().all(|r| r.chars().count() == n)
}

/// Exactly one opening per outer wall, in the middle.
fn check_walls(name: char, maze: &[Vec<bool>]) -> Result<()> {
    let n = maze.len();
    let walls: [Vec<bool>; 4] = [
        (0..n).map(|i| maze[i][0]).collect(),
        (0..n).map(|i| maze[0][i]).collect(),
        (0..n).map(|i| maze[i][n - 1]).collect(),
        (0..n).map(|i| maze[n - 1][i]).collect(),
    ];
    for (side, wall) in walls.iter().enumerate() {
        let open: Vec<usize> = (0..n).filter(|&i| wall[i]).collect();
        ensure!(
            open == [n / 2],
            "room {name:?}: {} wall must have one opening in the middle, has {open:?}",
            ["left", "top", "right", "bottom"][side]
        );
    }
    Ok(())
}

/// `Room "X":`, its recursive diagram, then its mundane diagram.
fn room<'a>(input: &mut &'a str) -> ModalResult<(char, Vec<&'a str>, Vec<&'a str>)> {
    let name = delimited(
        ("Room", space1, "\""),
        any.verify(|c: &char| !c.is_whitespace() && *c != '"'),
        ("\":", space0),
    )
    .parse_next(input)?;
    let recursive = preceded(multispace1, grid).parse_next(input)?;
    // a blank line, so a missing one isn't read as one tall grid
    (line_ending, space0, line_ending, multispace0).parse_next(input)?;
    let mundane = grid.parse_next(input)?;
    Ok((name, recursive, mundane))
}

fn grid<'a>(input: &mut &'a str) -> ModalResult<Vec<&'a str>> {
    separated(
        1..,
        terminated(take_while(1.., |c: char| !c.is_whitespace()), space0),
        line_ending,
    )
    .parse_next(input)
}
