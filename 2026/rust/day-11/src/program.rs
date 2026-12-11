//! The warehouse logistics software: single-accumulator instructions, each optionally guarded.

use miette::{Result, miette};
use winnow::ascii::{dec_int, line_ending, multispace0, space0, space1};
use winnow::combinator::{alt, eof, opt, preceded, separated, terminated};
use winnow::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    /// `if acc < Y`
    Less(i64),
    /// `if acc > Y`
    Greater(i64),
}

impl Cond {
    fn holds(self, acc: i64) -> bool {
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
    fn apply(self, acc: i64) -> Option<i64> {
        if self.cond.is_some_and(|c| !c.holds(acc)) {
            return Some(acc);
        }
        match self.op {
            Op::Add(x) => acc.checked_add(x),
            Op::SubFrom(x) => x.checked_sub(acc),
        }
    }
}

/// Bounds of the accumulator. [`Program::run`] errors outside them, so [`Program::preimage`]
/// clips every pulled-back set to them; that drops both out-of-range starting values and
/// paths that would overflow partway through.
const MIN: i128 = i64::MIN as i128;
const MAX: i128 = i64::MAX as i128;

impl Instruction {
    /// In-range inputs this instruction sends into `set` (sorted disjoint inclusive ranges).
    fn preimage(self, set: &[(i128, i128)]) -> Vec<(i128, i128)> {
        // inputs where the op runs, and where it doesn't
        let (ran, skipped) = match self.cond {
            None => ((MIN, MAX), None),
            Some(Cond::Less(y)) => {
                let y = i128::from(y);
                ((MIN, y - 1), Some((y, MAX)))
            }
            Some(Cond::Greater(y)) => {
                let y = i128::from(y);
                ((y + 1, MAX), Some((MIN, y)))
            }
        };
        let mut out = Vec::with_capacity(set.len() * 2);
        for &(lo, hi) in set {
            let undone = match self.op {
                Op::Add(x) => (lo - i128::from(x), hi - i128::from(x)),
                Op::SubFrom(x) => (i128::from(x) - hi, i128::from(x) - lo),
            };
            out.extend(intersect(undone, ran));
            if let Some(skipped) = skipped {
                out.extend(intersect((lo, hi), skipped));
            }
        }
        merge(out)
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
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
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
    /// non-adjacent inclusive ranges. Always finite: each step has at most two preimages per value.
    pub fn preimage(&self, target: i64) -> Vec<(i128, i128)> {
        let t = i128::from(target);
        let mut set = vec![(t, t)];
        for ins in self.0.iter().rev() {
            set = ins.preimage(&set);
            tracing::trace!(ranges = set.len(), ?ins, "pulled back");
        }
        set
    }

    /// Run every instruction top to bottom starting from `acc`.
    pub fn run(&self, acc: i64) -> Result<i64> {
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
