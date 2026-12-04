use itertools::Itertools;
use miette::{LabeledSpan, Result, ensure, miette};
use std::cmp::Reverse;
use tracing::instrument;

/// One ID per line. A bad line is reported with a pointer into the input.
#[instrument(level = "debug", skip_all, fields(bytes = input.len()))]
fn parse_ids(input: &str) -> Result<Vec<u64>> {
    let mut ids = Vec::new();
    let mut offset = 0;
    for line in input.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            let id = trimmed.parse().map_err(|e| {
                let start = offset + (text.len() - text.trim_start().len());
                miette!(
                    labels = vec![LabeledSpan::at(
                        start..start + trimmed.len(),
                        format!("{e}")
                    )],
                    help = "each line should be a single container ID",
                    "invalid container ID",
                )
                .with_source_code(input.to_string())
            })?;
            ids.push(id);
        }
        offset += line.len();
    }
    tracing::debug!(count = ids.len(), "parsed IDs");
    Ok(ids)
}

/// `(id, count)` for every distinct ID, most common first. Ties are broken
/// by ID so the order is deterministic.
#[instrument(level = "debug", skip_all)]
pub fn counts_by_frequency(input: &str) -> Result<Vec<(u64, usize)>> {
    let by_count: Vec<_> = parse_ids(input)?
        .into_iter()
        .counts()
        .into_iter()
        .sorted_unstable_by_key(|&(id, count)| (Reverse(count), id))
        .collect();
    ensure!(
        by_count.len() >= 3,
        "need at least three distinct IDs, found {}",
        by_count.len()
    );
    tracing::debug!(distinct = by_count.len(), "counted IDs");
    Ok(by_count)
}

/// Product of the first three IDs, warning if the 3rd and 4th are tied.
pub fn product_of_first_three<'a>(ids: impl IntoIterator<Item = &'a (u64, usize)>) -> u64 {
    let ids: Vec<_> = ids.into_iter().take(4).collect();
    if ids.len() > 3 && ids[2].1 == ids[3].1 {
        tracing::warn!(count = ids[2].1, "tie for third place");
    }
    ids.iter().take(3).map(|&&(id, _)| id).product()
}
