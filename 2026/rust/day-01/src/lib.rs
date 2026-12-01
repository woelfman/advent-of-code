pub mod part1;
pub mod part2;

use miette::{LabeledSpan, Result, ensure, miette};
use std::collections::HashMap;

/// This day's puzzle input, from the year's shared `input/` directory.
pub fn input() -> Result<String> {
    use miette::{Context, IntoDiagnostic};
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../input/01.txt");
    std::fs::read_to_string(path)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {path} (run `just get-input 01`)"))
}

/// One ID per line. A bad line is reported with a pointer into the input.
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
    Ok(ids)
}

/// `(id, count)` for every distinct ID, most common first. Ties are broken
/// by ID so the order is deterministic.
pub fn counts_by_frequency(input: &str) -> Result<Vec<(u64, usize)>> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in parse_ids(input)? {
        *counts.entry(id).or_default() += 1;
    }
    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    by_count.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ensure!(
        by_count.len() >= 3,
        "need at least three distinct IDs, found {}",
        by_count.len()
    );
    Ok(by_count)
}

/// Product of the first three IDs, warning if the 3rd and 4th are tied.
pub fn product_of_first_three<'a>(ids: impl IntoIterator<Item = &'a (u64, usize)>) -> u64 {
    let ids: Vec<_> = ids.into_iter().take(4).collect();
    if ids.len() > 3 && ids[2].1 == ids[3].1 {
        eprintln!("warning: tie for third place");
    }
    ids.iter().take(3).map(|&&(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_line_points_at_it() {
        let err = parse_ids("12\n 4x5\n7\n").unwrap_err();
        let label = err.labels().unwrap().next().unwrap();
        assert_eq!((label.offset(), label.len()), (4, 3));
    }
}
