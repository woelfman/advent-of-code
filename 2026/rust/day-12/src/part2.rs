use miette::Result;
use tracing::instrument;

/// Part 2 is the closing story: no puzzle, its star comes from finishing the rest.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let _ = input;
    Ok("deliver everything else".to_string())
}
