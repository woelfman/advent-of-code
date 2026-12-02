use crate::program::{distance, parse};
use miette::Result;

/// Total distance traveled following the program from a red waypoint.
pub fn process(input: &str) -> Result<String> {
    let (_, total) = parse(input)?
        .into_iter()
        .fold((0, 0), |(at, total), to| (to, total + distance(at, to)));
    Ok(total.to_string())
}
