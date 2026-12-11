use crate::part1::PI_ITEM;
use crate::program::Program;
use miette::Result;
use tracing::instrument;

/// How many location IDs the logistics software maps to item 2026.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let ranges = Program::parse(input)?.preimage(PI_ITEM)?;
    tracing::debug!(ranges = ranges.len(), "preimage");
    let count: i128 = ranges.iter().map(|&(lo, hi)| hi - lo + 1).sum();
    Ok(count.to_string())
}
