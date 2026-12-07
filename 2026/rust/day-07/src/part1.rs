use crate::shovel::Instructions;
use miette::Result;
use tracing::instrument;

/// Coordinates (`x,y`) of the SHOVEL.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let at = Instructions::parse(input)?.locate("SHOVEL")?;
    Ok(format!("{},{}", at.x, at.y))
}
