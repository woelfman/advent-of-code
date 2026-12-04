use crate::barcode::{min_instructions, parse};
use miette::Result;
use tracing::instrument;

/// Instructions needed to reprint the whole document as one barcode, with
/// the line breaks removed.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let barcode = parse(input)?.concat();
    tracing::debug!(len = barcode.len(), "joined into one barcode");
    Ok(min_instructions(&barcode).to_string())
}
