use crate::lighting::untangle;
use miette::{Result, miette};
use tracing::instrument;

/// ID of the light exactly in the middle of the untangled grid.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let grid = untangle(input)?;
    let center = grid
        .center()
        .ok_or_else(|| miette!("a {0}×{0} grid has no single middle light", grid.rows.len()))?;
    Ok(center.to_string())
}
