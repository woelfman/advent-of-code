use crate::microwave::{parse, reachable};
use miette::Result;
use tracing::instrument;

/// The screen shows at most four digits; presses that would exceed it do nothing.
const MAX_DISPLAY: u64 = 9999;

/// Sum of every distinct value reachable in any number of button presses.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let buttons = parse(input)?;
    let sum: u64 = reachable(&buttons, None, MAX_DISPLAY).iter().sum();
    Ok(sum.to_string())
}
