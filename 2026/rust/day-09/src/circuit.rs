//! Repairing the whole mainboard into one closed loop through every trace.
//!
//! The unknowns are the edges between neighboring tiles, each connected or
//! not. Every trace tile has exactly two connected edges, and no edge may close
//! a loop until that loop takes in every trace. Those rules are propagated to a
//! fixed point; when they stall, the search guesses an edge and backtracks on a
//! contradiction.

use crate::board::{Board, E, N, S, SHAPES, W};
use miette::{Result, miette};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Unknown,
    Yes,
    No,
}

/// A contradiction: the current guesses can't be completed.
struct Dead;

#[derive(Clone)]
struct State {
    /// Horizontal edges (`i` to `i + 1`) at `2 * i`, vertical (`i` to `i + width`) at `2 * i + 1`.
    edges: Vec<Edge>,
    /// For a tile at the end of a partial path, the tile at its other end.
    end: Vec<u32>,
    connected: usize,
    queue: Vec<usize>,
}

struct Solver<'a> {
    board: &'a Board,
    traces: usize,
}

impl Solver<'_> {
    /// The edge leaving tile `i` in direction `d`, unless it leads off the
    /// board or into an obstruction (and so can never be connected).
    fn edge(&self, i: usize, d: u8) -> Option<usize> {
        let n = self.board.neighbor(i, d)?;
        (self.board.is_trace(n)).then_some(match d {
            E => 2 * i,
            W => 2 * n,
            S => 2 * i + 1,
            _ => 2 * n + 1,
        })
    }

    fn ends(&self, e: usize) -> (usize, usize) {
        let i = e / 2;
        (
            i,
            if e.is_multiple_of(2) {
                i + 1
            } else {
                i + self.board.width
            },
        )
    }

    fn set(&self, st: &mut State, e: usize, to: Edge) -> Result<(), Dead> {
        match st.edges[e] {
            Edge::Unknown => {}
            now if now == to => return Ok(()),
            _ => return Err(Dead),
        }
        st.edges[e] = to;
        let (a, b) = self.ends(e);
        st.queue.extend([a, b]);
        if to == Edge::No {
            return Ok(());
        }
        st.connected += 1;
        let (ea, eb) = (st.end[a] as usize, st.end[b] as usize);
        if ea == b {
            // closing a loop: only the final edge of the full circuit may
            return if st.connected == self.traces {
                Ok(())
            } else {
                Err(Dead)
            };
        }
        st.end[ea] = eb as u32;
        st.end[eb] = ea as u32;
        // joining the new path's two ends would close a loop too early
        if st.connected + 1 < self.traces
            && let Some(e) = self.between(ea, eb)
            && st.edges[e] == Edge::Unknown
        {
            self.set(st, e, Edge::No)?;
        }
        Ok(())
    }

    fn between(&self, a: usize, b: usize) -> Option<usize> {
        [N, E, S, W]
            .into_iter()
            .find(|&d| self.board.neighbor(a, d) == Some(b))
            .and_then(|d| self.edge(a, d))
    }

    fn propagate(&self, st: &mut State) -> Result<(), Dead> {
        while let Some(i) = st.queue.pop() {
            let edges = [N, E, S, W].map(|d| self.edge(i, d));
            let count = |want| {
                edges
                    .iter()
                    .flatten()
                    .filter(|&&e| st.edges[e] == want)
                    .count()
            };
            let (yes, unknown) = (count(Edge::Yes), count(Edge::Unknown));
            if yes > 2 || yes + unknown < 2 {
                return Err(Dead);
            }
            if unknown > 0 && (yes == 2 || yes + unknown == 2) {
                let to = if yes == 2 { Edge::No } else { Edge::Yes };
                for &e in edges.iter().flatten() {
                    if st.edges[e] == Edge::Unknown {
                        self.set(st, e, to)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The unknown edge to guess next: one at a path end, where either choice
    /// settles the other remaining edge.
    fn pick(&self, st: &State) -> Option<usize> {
        let mut fallback = None;
        for i in (0..self.board.tiles.len()).filter(|&i| self.board.is_trace(i)) {
            let edges = [N, E, S, W].map(|d| self.edge(i, d));
            let unknown: Vec<usize> = edges
                .iter()
                .flatten()
                .copied()
                .filter(|&e| st.edges[e] == Edge::Unknown)
                .collect();
            let Some(&first) = unknown.first() else {
                continue;
            };
            let yes = edges
                .iter()
                .flatten()
                .filter(|&&e| st.edges[e] == Edge::Yes)
                .count();
            if yes == 1 && unknown.len() == 2 {
                return Some(first);
            }
            fallback.get_or_insert(first);
        }
        fallback
    }

    fn solve(&self, mut st: State) -> Option<State> {
        self.propagate(&mut st).ok()?;
        let Some(e) = self.pick(&st) else {
            return (st.connected == self.traces).then_some(st);
        };
        for guess in [Edge::Yes, Edge::No] {
            let mut next = st.clone();
            if self.set(&mut next, e, guess).is_ok()
                && let Some(done) = self.solve(next)
            {
                return Some(done);
            }
        }
        None
    }
}

/// Fill in every trace so they all form one closed loop.
pub fn repair(board: &mut Board) -> Result<()> {
    let tiles = board.tiles.len();
    let solver = Solver {
        board,
        traces: (0..tiles).filter(|&i| board.is_trace(i)).count(),
    };
    let mut st = State {
        edges: vec![Edge::Unknown; 2 * tiles],
        end: (0..tiles as u32).collect(),
        connected: 0,
        queue: (0..tiles).filter(|&i| board.is_trace(i)).collect(),
    };
    let dead = |_| miette!("the given traces can't be part of one loop");
    // the undamaged traces fix their own edges
    for i in 0..tiles {
        let t = board.tiles[i];
        if !board.is_trace(i) || !t.is_power_of_two() {
            continue;
        }
        let conn = SHAPES[t.trailing_zeros() as usize].1;
        for d in [N, E, S, W] {
            match (solver.edge(i, d), conn & d != 0) {
                (Some(e), on) => {
                    let to = if on { Edge::Yes } else { Edge::No };
                    solver.set(&mut st, e, to).map_err(dead)?;
                }
                (None, true) => return Err(dead(Dead)),
                (None, false) => {}
            }
        }
    }
    let st = solver
        .solve(st)
        .ok_or_else(|| miette!("no single loop covers every trace"))?;
    let shapes: Vec<(usize, u8)> = (0..tiles)
        .filter(|&i| board.is_trace(i))
        .map(|i| {
            let conn = [N, E, S, W]
                .into_iter()
                .filter(|&d| solver.edge(i, d).is_some_and(|e| st.edges[e] == Edge::Yes))
                .fold(0, |acc, d| acc | d);
            let s = SHAPES.iter().position(|&(_, c, _)| c == conn);
            (
                i,
                1 << s.expect("every tile in the loop has two connections"),
            )
        })
        .collect();
    for (i, shape) in shapes {
        board.tiles[i] = shape;
    }
    Ok(())
}
