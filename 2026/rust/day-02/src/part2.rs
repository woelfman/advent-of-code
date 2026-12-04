use crate::program::{COLORS, parse};
use miette::Result;
use tracing::instrument;

/// Total distance when the program is rearranged so every step takes the
/// longest move still available: the current color (a full lap) first, then
/// the color just behind it, and so on.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let mut left = [0usize; COLORS.len()];
    let program = parse(input)?;
    for &color in &program {
        left[color] += 1;
    }
    let n = COLORS.len();
    let (mut at, mut total) = (0, 0);
    for _ in &program {
        let distance = (1..=n)
            .rev()
            .find(|d| left[(at + d) % n] > 0)
            .expect("an instruction remains each step");
        at = (at + distance) % n;
        left[at] -= 1;
        total += distance;
    }
    Ok(total.to_string())
}
