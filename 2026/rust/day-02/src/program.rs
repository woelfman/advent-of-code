use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

/// Waypoint colors in the order they repeat along the path.
pub const COLORS: &[u8; 6] = b"roygbv";

/// The program as color indices into [`COLORS`]. Whitespace is ignored; any
/// other unknown character is reported with a pointer into the input.
#[instrument(level = "debug", skip_all, fields(bytes = input.len()))]
pub fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .char_indices()
        .filter(|(_, c)| !c.is_whitespace())
        .map(|(i, c)| {
            COLORS
                .iter()
                .position(|&k| char::from(k) == c)
                .ok_or_else(|| {
                    miette!(
                        labels = vec![LabeledSpan::at(i..i + c.len_utf8(), "not a color")],
                        help = "instructions are one of r, o, y, g, b, v",
                        "invalid instruction {c:?}",
                    )
                    .with_source_code(input.to_string())
                })
        })
        .collect()
}

/// Distance from waypoint color `from` forward to the next waypoint of color
/// `to` (always 1..=6; the same color is a full lap away).
pub fn distance(from: usize, to: usize) -> usize {
    (to + COLORS.len() - from - 1) % COLORS.len() + 1
}
