use crate::forest::parse;
use miette::Result;
use tracing::instrument;

/// Number of squares at any rotation with a tree on all four corners.
///
/// Walking a square's sides in rotation order, exactly one of the four side
/// vectors has `x > 0` and `y >= 0`. So taking each pair of trees `p -> q`
/// along such a vector as one side, and checking the other two corners a
/// quarter turn away, sees every square exactly once.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let forest = parse(input)?;
    let trees: Vec<_> = forest.trees().collect();
    let mut count = 0;
    for &p in &trees {
        for &q in &trees {
            let side = q - p;
            if side.x > 0 && side.y >= 0 {
                let across = side.perp();
                if forest.has_tree(p + across) && forest.has_tree(q + across) {
                    count += 1;
                }
            }
        }
    }
    Ok(count.to_string())
}
