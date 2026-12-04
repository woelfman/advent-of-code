use crate::barcode::{min_instructions, parse};
use miette::Result;
use tracing::instrument;

/// Total printer instructions needed to reprint every barcode.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let total: usize = parse(input)?.into_iter().map(min_instructions).sum();
    Ok(total.to_string())
}
