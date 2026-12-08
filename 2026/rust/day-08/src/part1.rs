use crate::password::Params;
use miette::Result;
use tracing::instrument;

/// The pass password word.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    Params::parse(input)?.password()
}
