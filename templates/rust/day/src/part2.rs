use miette::Result;
use tracing::instrument;

#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let _ = input;
    todo!("day __DAY__ part 2")
}
