use crate::forest::parse;
use glam::IVec2;
use miette::Result;
use tracing::instrument;

/// Number of grid-aligned squares with a tree on all four corners.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let forest = parse(input)?;
    let mut count = 0;
    // each tree as the top-left corner, with every side length that fits
    for p in forest.trees() {
        for k in 1..(forest.size() - p).min_element() {
            let (right, down) = (IVec2::new(k, 0), IVec2::new(0, k));
            if forest.has_tree(p + right)
                && forest.has_tree(p + down)
                && forest.has_tree(p + right + down)
            {
                count += 1;
            }
        }
    }
    Ok(count.to_string())
}
