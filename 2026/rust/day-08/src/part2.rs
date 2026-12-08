use crate::password::Params;
use miette::{Result, miette};
use tracing::instrument;

/// The recent change to the security protocol.
const START_OFFSET: u64 = 100_000_000_000_000;

/// The pass password word, starting `START_OFFSET` letters further in.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let mut params = Params::parse(input)?;
    params.start = params
        .start
        .checked_add(START_OFFSET)
        .ok_or_else(|| miette!("password start {} overflows with the offset", params.start))?;
    params.password()
}
