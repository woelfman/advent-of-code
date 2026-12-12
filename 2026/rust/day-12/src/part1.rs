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
        // on stderr, not tracing: logging is off by default and this must not be missed
        eprintln!("warning: off-middle doors are usable, so the answer may be too large");
    }
    crossing
        .steps
        .map(|steps| steps.to_string())
        .ok_or_else(|| miette!("no path crosses the workshop"))
}
