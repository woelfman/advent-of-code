use crate::microwave::{parse, reachable};
use miette::Result;
use tracing::instrument;

/// Sum of every distinct value reachable in at most three button presses.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let buttons = parse(input)?;
    let sum: u64 = reachable(&buttons, Some(3), u64::MAX).iter().sum();
    Ok(sum.to_string())
}
