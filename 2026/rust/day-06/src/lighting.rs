use std::collections::{HashMap, VecDeque};

use glam::{I64Vec2, Vec2Swizzles};
use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

/// The untangled lighting system: `rows[r][c]` is the ID of the light there.
///
/// Wiring only fixes the layout up to rotation and reflection; this one puts
/// the lowest-ID corner at the top left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    pub rows: Vec<Vec<u64>>,
}

impl Grid {
    /// The light exactly in the middle, if the side length is odd.
    pub fn center(&self) -> Option<u64> {
        let n = self.rows.len();
        (n % 2 == 1).then(|| self.rows[n / 2][n / 2])
    }

    /// `(row, column)` of the light with this ID.
    pub fn position(&self, id: u64) -> Option<I64Vec2> {
        self.rows.iter().zip(0..).find_map(|(row, r)| {
            row.iter()
                .zip(0..)
                .find_map(|(&light, c)| (light == id).then_some(I64Vec2::new(r, c)))
        })
    }

    /// Where `target` ends up once the grid is flipped, rotated and shifted
    /// (one unit per wire) so each `(id, coordinates)` anchor sits in place.
    #[instrument(level = "debug", skip(self), ret, err)]
    pub fn place(&self, anchors: &[(u64, I64Vec2)], target: u64) -> Result<I64Vec2> {
        let find = |id| {
            self.position(id)
                .ok_or_else(|| miette!("there's no light {id}"))
        };
        let target = find(target)?;
        let anchors = anchors
            .iter()
            .map(|&(id, at)| Ok((find(id)?, at)))
            .collect::<Result<Vec<_>>>()?;
        let Some(&(first, first_at)) = anchors.first() else {
            return Err(miette!("need at least one anchor to place the grid"));
        };

        // the 8 symmetries of a square: optionally swap the axes, then negate either
        let mut placements = Vec::new();
        for swap in [false, true] {
            for sign in [(1, 1), (1, -1), (-1, 1), (-1, -1)].map(I64Vec2::from) {
                let orient = |p: I64Vec2| if swap { p.yx() } else { p } * sign;
                let shift = first_at - orient(first);
                let place = |p| orient(p) + shift;
                if anchors.iter().all(|&(p, at)| place(p) == at) {
                    let at = place(target);
                    if !placements.contains(&at) {
                        placements.push(at);
                    }
                }
            }
        }
        match placements[..] {
            [at] => Ok(at),
            [] => Err(miette!("no flip or rotation puts every anchor in place")),
            _ => Err(miette!("the anchors fit more than one orientation")),
        }
    }
}

/// Undirected wiring between lights, stored by dense index.
struct Wiring {
    ids: Vec<u64>,
    adj: Vec<Vec<usize>>,
}

impl Wiring {
    /// Hop counts from `start` to every light (`usize::MAX` if unreachable).
    fn distances(&self, start: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; self.ids.len()];
        dist[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for &j in &self.adj[i] {
                if dist[j] == usize::MAX {
                    dist[j] = dist[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        dist
    }
}

/// Lay the wiring out as a square grid.
///
/// In an n×n grid the corner lights are the only ones with two wires, and a
/// light at (r, c) is r + c hops from the top-left corner and r + (n-1-c)
/// from the top-right, so those two distances pin down every position.
#[instrument(level = "debug", skip_all, ret(level = "trace"), err)]
pub fn untangle(input: &str) -> Result<Grid> {
    let wiring = parse(input)?;
    let count = wiring.ids.len();
    let n = count.isqrt();
    if n * n != count {
        return Err(miette!("{count} lights can't form a square grid"));
    }
    if n == 1 {
        return Ok(Grid {
            rows: vec![vec![wiring.ids[0]]],
        });
    }

    let mut corners: Vec<usize> = (0..count).filter(|&i| wiring.adj[i].len() == 2).collect();
    corners.sort_by_key(|&i| wiring.ids[i]);
    // a 2×2 grid is all corners, so this check only means something for n > 2
    if corners.len() != 4 {
        return Err(miette!(
            "expected 4 corner lights (two wires each), found {}",
            corners.len()
        ));
    }
    let top_left = corners[0];
    let from_left = wiring.distances(top_left);
    if let Some(i) = from_left.iter().position(|&d| d == usize::MAX) {
        return Err(miette!(
            "light {} isn't wired to the rest of the grid",
            wiring.ids[i]
        ));
    }
    let top_right = *corners[1..]
        .iter()
        .find(|&&c| from_left[c] == n - 1)
        .ok_or_else(|| miette!("no corner is a side's length from the first"))?;
    let from_right = wiring.distances(top_right);

    let mut rows = vec![vec![None; n]; n];
    for i in 0..count {
        let (dl, dr) = (from_left[i], from_right[i]);
        let (Some(r2), Some(c2)) = ((dl + dr).checked_sub(n - 1), (dl + n - 1).checked_sub(dr))
        else {
            return Err(miette!("light {} isn't on the grid", wiring.ids[i]));
        };
        let (r, c) = (r2 / 2, c2 / 2);
        let cell = rows
            .get_mut(r)
            .and_then(|row| row.get_mut(c))
            .filter(|_| r2 % 2 == 0 && c2 % 2 == 0)
            .ok_or_else(|| miette!("light {} isn't on the grid", wiring.ids[i]))?;
        if let Some(other) = cell.replace(i) {
            return Err(miette!(
                "lights {} and {} both land at ({r}, {c})",
                wiring.ids[other],
                wiring.ids[i]
            ));
        }
    }
    let rows: Vec<Vec<usize>> = rows
        .into_iter()
        .map(|row| row.into_iter().collect::<Option<_>>())
        .collect::<Option<_>>()
        .ok_or_else(|| miette!("the grid has gaps"))?;

    // every light is placed; make sure each wire really joins grid neighbours
    let mut pos = vec![(0, 0); count];
    for (r, row) in rows.iter().enumerate() {
        for (c, &i) in row.iter().enumerate() {
            pos[i] = (r, c);
        }
    }
    for (i, &(r, c)) in pos.iter().enumerate() {
        let expected = usize::from(r > 0)
            + usize::from(r + 1 < n)
            + usize::from(c > 0)
            + usize::from(c + 1 < n);
        let adjacent = |&j: &usize| r.abs_diff(pos[j].0) + c.abs_diff(pos[j].1) == 1;
        if wiring.adj[i].len() != expected || !wiring.adj[i].iter().all(adjacent) {
            return Err(miette!(
                "light {}'s wires don't match its grid neighbours",
                wiring.ids[i]
            ));
        }
    }

    Ok(Grid {
        rows: rows
            .into_iter()
            .map(|row| row.into_iter().map(|i| wiring.ids[i]).collect())
            .collect(),
    })
}

/// Lines of `ID-ID,ID,...`; connections go both ways and may repeat.
fn parse(input: &str) -> Result<Wiring> {
    let bad = |at: usize, len: usize, msg: &str| {
        // at least one byte wide so it renders, but kept inside the input or
        // miette drops it (an empty last field with no trailing newline)
        let end = (at + len.max(1)).min(input.len());
        let start = at.min(end.saturating_sub(1));
        miette!(
            labels = vec![LabeledSpan::at(start..end, msg)],
            help = "lines look like 5-7,6,2",
            "invalid connection",
        )
        .with_source_code(input.to_string())
    };

    let mut index: HashMap<u64, usize> = HashMap::new();
    let mut wiring = Wiring {
        ids: Vec::new(),
        adj: Vec::new(),
    };
    let mut light = |id: u64, wiring: &mut Wiring| {
        *index.entry(id).or_insert_with(|| {
            wiring.ids.push(id);
            wiring.adj.push(Vec::new());
            wiring.ids.len() - 1
        })
    };

    let mut offset = 0;
    for line in input.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let text = line.trim_end();
        if text.is_empty() {
            continue;
        }
        // each comma- or dash-separated field must be a number
        let mut ids = Vec::new();
        let mut at = start;
        let Some((head, tail)) = text.split_once('-') else {
            return Err(bad(start, text.len(), "expected ID-ID,ID,..."));
        };
        // `ID-` alone is a light with no wires (only possible in a 1×1 grid)
        let tail = (!tail.trim().is_empty()).then(|| tail.split(','));
        for field in std::iter::once(head).chain(tail.into_iter().flatten()) {
            let lead = field.len() - field.trim_start().len();
            let id = field
                .trim()
                .parse::<u64>()
                .map_err(|_| bad(at + lead, field.trim().len(), "expected a light ID"))?;
            ids.push(id);
            at += field.len() + 1;
        }
        let from = light(ids[0], &mut wiring);
        for &id in &ids[1..] {
            let to = light(id, &mut wiring);
            if from == to {
                return Err(bad(start, text.len(), "a light can't connect to itself"));
            }
            if !wiring.adj[from].contains(&to) {
                wiring.adj[from].push(to);
                wiring.adj[to].push(from);
            }
        }
    }
    if wiring.ids.is_empty() {
        return Err(miette!("no lights in the manual"));
    }
    Ok(wiring)
}
