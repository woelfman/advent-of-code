use crate::part1::PI_ITEM;
use crate::program::Program;
use miette::Result;
use tracing::instrument;

/// How many location IDs the logistics software maps to item 2026.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let ranges = Program::parse(input)?.preimage(PI_ITEM)?;
    tracing::debug!(ranges = ranges.len(), "preimage");
    // a range can span more than i128::MAX values, so count in u128
    let count = ranges.iter().try_fold(0u128, |sum, &(lo, hi)| {
        sum.checked_add(hi.abs_diff(lo))?.checked_add(1)
    });
    let count = count.ok_or_else(|| miette::miette!("count overflows u128"))?;
    Ok(count.to_string())
}
