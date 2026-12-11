use crate::program::Program;
use miette::Result;
use tracing::instrument;

/// Item number of the official North Pole hard copy of pi.
pub const PI_ITEM: i128 = 2026;

/// Location ID the logistics software reports for item 2026.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    Ok(Program::parse(input)?.run(PI_ITEM)?.to_string())
}
