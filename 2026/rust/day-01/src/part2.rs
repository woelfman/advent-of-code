use crate::frequency::{counts_by_frequency, product_of_first_three};
use miette::Result;
use tracing::instrument;

/// Multiply together the three IDs that appear least often.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let by_count = counts_by_frequency(input)?;
    Ok(product_of_first_three(by_count.iter().rev()).to_string())
}
