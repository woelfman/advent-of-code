use std::collections::HashMap;

use bitvec::vec::BitVec;
use glam::I64Vec2;
use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

use num_traits::Zero;

use crate::linear::{self, Equation, Ratio, Reduced};
use winnow::ascii::{digit1, line_ending, multispace0};
use winnow::combinator::{alt, eof, opt, preceded, separated, separated_pair, terminated};
use winnow::prelude::*;
use winnow::token::{one_of, take_while};

/// How one instruction pins down a location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule<'a> {
    /// `X is at 123,456`
    At(I64Vec2),
    /// `Y is -2,+8 from X`
    Offset(I64Vec2, &'a str),
    /// `Z is between X and Y`
    Between(&'a str, &'a str),
}

/// The emergency backup shovel location instructions.
///
/// A location may be described more than once. All the instructions must be
/// consistent with each other, even ones unrelated to the location asked for:
/// contradictory input is an error rather than something to route around.
#[derive(Debug)]
pub struct Instructions<'a> {
    input: &'a str,
    /// `(line, location, rule)`, with `line` a slice of `input`.
    rules: Vec<(&'a str, &'a str, Rule<'a>)>,
}

impl<'a> Instructions<'a> {
    #[instrument(level = "debug", skip_all, err)]
    pub fn parse(input: &'a str) -> Result<Self> {
        let rules = terminated(
            separated(
                0..,
                instruction
                    .with_taken()
                    .map(|((name, rule), line)| (line, name, rule)),
                line_ending,
            ),
            (multispace0, eof),
        )
        .parse(input)
        .map_err(|e| {
            miette!(
                labels = vec![LabeledSpan::at(e.char_span(), "here")],
                "malformed instruction"
            )
            .with_source_code(input.to_owned())
        })?;
        Ok(Self { input, rules })
    }

    /// Coordinates of `name`.
    ///
    /// Each instruction is a linear equation in the locations' coordinates
    /// (`Y - X = d`, `2Z - X - Y = 0`), and several may describe the same
    /// location. Solving them all together finds `name` even when no chain of
    /// single instructions leads there, and catches any that disagree.
    #[instrument(level = "debug", skip(self), ret, err)]
    pub fn locate(&self, name: &str) -> Result<I64Vec2> {
        let mut vars: HashMap<&str, usize> = HashMap::new();
        let mut var = |n: &'a str| {
            let next = vars.len();
            *vars.entry(n).or_insert(next)
        };

        let mut system = Reduced::default();
        for (i, &(_, target, rule)) in self.rules.iter().enumerate() {
            let mut eq = Equation {
                sources: {
                    let mut bits = BitVec::repeat(false, i + 1);
                    bits.set(i, true);
                    bits
                },
                ..Equation::default()
            };
            let mut term = |n, c: i64| {
                let t = eq.terms.entry(var(n)).or_insert(Ratio::zero());
                *t += Ratio::from(c);
            };
            let rhs = match rule {
                Rule::At(at) => {
                    term(target, 1);
                    at
                }
                Rule::Offset(delta, from) => {
                    term(target, 1);
                    term(from, -1);
                    delta
                }
                Rule::Between(a, b) => {
                    term(target, 2);
                    term(a, -1);
                    term(b, -1);
                    I64Vec2::ZERO
                }
            };
            eq.terms.retain(|_, c| !c.is_zero());
            eq.rhs = [rhs.x, rhs.y].map(Ratio::from);
            system.add(eq).map_err(|e| self.explain(e))?;
        }

        let [x, y] = vars
            .get(name)
            .and_then(|&v| system.value(v))
            .ok_or_else(|| miette!("the instructions don't pin down {name}"))?;
        let whole = |r: Ratio| r.is_integer().then(|| r.to_integer());
        match (whole(x), whole(y)) {
            (Some(x), Some(y)) => Ok(I64Vec2::new(x, y)),
            _ => Err(miette!("{name} isn't at a whole coordinate")),
        }
    }
}

impl Instructions<'_> {
    /// Turns a solver error into a report pointing at the instructions involved.
    fn explain(&self, error: linear::Error) -> miette::Report {
        match error {
            linear::Error::Overflow => {
                miette!("the coordinates get too large to work out exactly")
            }
            linear::Error::Contradiction(sources) => {
                let labels: Vec<_> = sources
                    .into_iter()
                    .map(|i| {
                        let line = self.rules[i].0;
                        let start = line.as_ptr().addr() - self.input.as_ptr().addr();
                        LabeledSpan::at(start..start + line.len(), "involved")
                    })
                    .collect();
                miette!(labels = labels, "these instructions contradict each other")
                    .with_source_code(self.input.to_owned())
            }
        }
    }
}

fn instruction<'a>(input: &mut &'a str) -> ModalResult<(&'a str, Rule<'a>)> {
    (terminated(name, " is "), rule).parse_next(input)
}

fn rule<'a>(input: &mut &'a str) -> ModalResult<Rule<'a>> {
    alt((
        preceded("at ", coords).map(Rule::At),
        (coords, preceded(" from ", name)).map(|(d, from)| Rule::Offset(d, from)),
        (preceded("between ", name), preceded(" and ", name)).map(|(a, b)| Rule::Between(a, b)),
    ))
    .parse_next(input)
}

fn name<'a>(input: &mut &'a str) -> ModalResult<&'a str> {
    take_while(1.., 'A'..='Z').parse_next(input)
}

fn coords(input: &mut &str) -> ModalResult<I64Vec2> {
    separated_pair(int, ',', int)
        .map(|(x, y)| I64Vec2::new(x, y))
        .parse_next(input)
}

/// A signed integer; unlike `dec_int` this takes the `-0`/`+0` the offsets use.
fn int(input: &mut &str) -> ModalResult<i64> {
    (opt(one_of(['+', '-'])), digit1)
        .take()
        .try_map(str::parse)
        .parse_next(input)
}
