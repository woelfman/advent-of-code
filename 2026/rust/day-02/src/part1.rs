use crate::program::{distance, parse};
use itertools::Itertools;
use miette::Result;
use tracing::instrument;

/// Total distance traveled following the program from a red waypoint.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let total: usize = std::iter::once(0)
        .chain(parse(input)?)
        .tuple_windows()
        .map(|(at, to)| distance(at, to))
        .sum();
    Ok(total.to_string())
}
