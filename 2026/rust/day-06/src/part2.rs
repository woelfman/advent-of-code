use crate::lighting::untangle;
use glam::I64Vec2;
use miette::Result;
use tracing::instrument;

/// Where the setup method puts lights 1, 2 and 3 for the real input.
pub const ANCHORS: [(u64, I64Vec2); 3] = [
    (1, I64Vec2::new(47, 30)),
    (2, I64Vec2::new(29, 59)),
    (3, I64Vec2::new(56, 35)),
];

/// The light whose coordinates the Elves want.
pub const TARGET: u64 = 2026;

/// Coordinates of light 2026 once the grid is oriented by [`ANCHORS`].
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    process_with(input, &ANCHORS, TARGET)
}

/// Coordinates (`x,y`) of `target` once the grid is oriented by `anchors`.
pub fn process_with(input: &str, anchors: &[(u64, I64Vec2)], target: u64) -> Result<String> {
    let at = untangle(input)?.place(anchors, target)?;
    Ok(format!("{},{}", at.x, at.y))
}
