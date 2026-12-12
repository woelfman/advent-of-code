use crate::workshop::Schematic;
use miette::{Result, miette};
use tracing::instrument;

/// The room the whole workshop is a recursive deployment of.
pub const WORKSHOP: char = 'T';

/// Recursive expansions before the final mundane deployment.
pub const EXPANSIONS: usize = 8;

/// Fewest steps from the front door (leftmost column) to receiving (rightmost column).
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let crossing = Schematic::parse(input)?.crossing(WORKSHOP, EXPANSIONS)?;
    if !crossing.exact {
        tracing::warn!("off-middle doors are usable: the answer is an upper bound");
    }
    crossing
        .steps
        .map(|steps| steps.to_string())
        .ok_or_else(|| miette!("no path crosses the workshop"))
}
