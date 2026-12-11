//! The warehouse logistics software: single-accumulator instructions, each optionally guarded.
//!
//! The puzzle's integers are unbounded. Everything here is `i128` with checked arithmetic, which
//! is exact unless a value passes ±1.7e38 (and then errors rather than answering wrong).

use miette::{Result, miette};
use winnow::ascii::{dec_int, line_ending, multispace0, space0, space1};
use winnow::combinator::{alt, eof, opt, preceded, separated, terminated};
use winnow::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `acc = acc + X`
    Add(i128),
    /// `acc = X - acc`
    SubFrom(i128),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    /// `if acc < Y`
    Less(i128),
    /// `if acc > Y`
    Greater(i128),
}

impl Cond {
    fn holds(self, acc: i128) -> bool {
        match self {
            Cond::Less(y) => acc < y,
            Cond::Greater(y) => acc > y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub op: Op,
    pub cond: Option<Cond>,
}

impl Instruction {
    fn apply(self, acc: i128) -> Option<i128> {
        if self.cond.is_some_and(|c| !c.holds(acc)) {
            return Some(acc);
        }
        match self.op {
            Op::Add(x) => acc.checked_add(x),
            Op::SubFrom(x) => x.checked_sub(acc),
        }
    }
}

/// Open ends of a guard's half-lines. Sets only ever get intersected with these, so the
/// bounds never reach the arithmetic in [`Instruction::preimage`].
const MIN: i128 = i128::MIN;
const MAX: i128 = i128::MAX;

impl Instruction {
    /// Inputs this instruction sends into `set` (sorted disjoint inclusive ranges), or `None`
    /// on overflow.
    fn preimage(self, set: &[(i128, i128)]) -> Option<Vec<(i128, i128)>> {
        // inputs where the op runs, and where it doesn't
        let (ran, skipped) = match self.cond {
            None => ((MIN, MAX), None),
            // y ± 1 overflows only when the guard can never hold: then nothing runs
            Some(Cond::Less(y)) => match y.checked_sub(1) {
                Some(below) => ((MIN, below), Some((y, MAX))),
                None => ((MAX, MIN), Some((MIN, MAX))),
            },
            Some(Cond::Greater(y)) => match y.checked_add(1) {
                Some(above) => ((above, MAX), Some((MIN, y))),
                None => ((MAX, MIN), Some((MIN, MAX))),
            },
        };
        let mut out = Vec::with_capacity(set.len() * 2);
        for &(lo, hi) in set {
            let undone = match self.op {
                Op::Add(x) => (lo.checked_sub(x)?, hi.checked_sub(x)?),
                Op::SubFrom(x) => (x.checked_sub(hi)?, x.checked_sub(lo)?),
            };
            out.extend(intersect(undone, ran));
            if let Some(skipped) = skipped {
                out.extend(intersect((lo, hi), skipped));
            }
        }
        Some(merge(out))
    }
}

fn intersect((a, b): (i128, i128), (c, d): (i128, i128)) -> Option<(i128, i128)> {
    let (lo, hi) = (a.max(c), b.min(d));
    (lo <= hi).then_some((lo, hi))
}

/// Sort and coalesce overlapping or adjacent ranges.
fn merge(mut v: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    v.sort_unstable();
    let mut out: Vec<(i128, i128)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program(pub Vec<Instruction>);

impl Program {
    pub fn parse(input: &str) -> Result<Self> {
        terminated(
            separated(0.., instruction, (space0, line_ending)),
            (multispace0, eof),
        )
        .map(Program)
        .parse(input.trim_start())
        .map_err(|e| miette!("bad program:\n{e}"))
    }

    /// Every starting accumulator that [`run`](Self::run) maps to `target`, as sorted, disjoint,
    /// non-adjacent inclusive ranges. Always finite: each step has at most two preimages per
    /// value. Errors if a value leaves the `i128` range.
    pub fn preimage(&self, target: i128) -> Result<Vec<(i128, i128)>> {
        let mut set = vec![(target, target)];
        for ins in self.0.iter().rev() {
            set = ins
                .preimage(&set)
                .ok_or_else(|| miette!("i128 overflow pulling back through {ins:?}"))?;
            tracing::trace!(ranges = set.len(), ?ins, "pulled back");
        }
        Ok(set)
    }

    /// Run every instruction top to bottom starting from `acc`.
    pub fn run(&self, acc: i128) -> Result<i128> {
        self.0.iter().try_fold(acc, |acc, ins| {
            ins.apply(acc)
                .ok_or_else(|| miette!("accumulator overflow at {ins:?} with acc = {acc}"))
        })
    }
}

fn instruction(input: &mut &str) -> ModalResult<Instruction> {
    let op = preceded(
        ("acc", space1, "=", space1),
        alt((
            preceded(("acc", space1, "+", space1), dec_int).map(Op::Add),
            terminated(dec_int, (space1, "-", space1, "acc")).map(Op::SubFrom),
        )),
    )
    .parse_next(input)?;
    let cond = opt(preceded(
        (space1, "if", space1, "acc", space1),
        alt((
            preceded(("<", space1), dec_int).map(Cond::Less),
            preceded((">", space1), dec_int).map(Cond::Greater),
        )),
    ))
    .parse_next(input)?;
    Ok(Instruction { op, cond })
}
