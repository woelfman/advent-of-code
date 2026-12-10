use crate::region::Region;
use miette::Result;
use tracing::instrument;

/// Product over regions of the fewest broadcast instructions to shelter every robot.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let mut product: u64 = 1;
    for region in Region::parse_all(input)? {
        let n = region.fewest_broadcast_instructions()?;
        tracing::debug!(n, "region");
        product = product
            .checked_mul(n)
            .ok_or_else(|| miette::miette!("product overflows u64"))?;
    }
    Ok(product.to_string())
}
