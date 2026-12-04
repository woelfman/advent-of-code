use itertools::Itertools;
use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

/// Fewest printer instructions that reproduce `barcode`: the smallest period
/// `p` such that every known color agrees with all others at the same
/// position mod `p` (`?` matches anything). Always at least 1.
#[instrument(level = "trace", skip_all, fields(len = barcode.len()), ret)]
pub fn min_instructions(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&p| {
            (0..p).all(|start| {
                barcode[start..]
                    .iter()
                    .step_by(p)
                    .filter(|&&c| c != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(barcode.len().max(1))
}

/// One barcode per non-empty line, checked to hold only `roygbv?`.
#[instrument(level = "debug", skip_all, fields(bytes = input.len()))]
pub fn parse(input: &str) -> Result<Vec<&[u8]>> {
    let mut offset = 0;
    let mut barcodes = Vec::new();
    for line in input.split_inclusive('\n') {
        let code = line.trim_end();
        if let Some(i) = code.bytes().position(|c| !b"roygbv?".contains(&c)) {
            let at = offset + i;
            return Err(miette!(
                labels = vec![LabeledSpan::at(at..at + 1, "not a color")],
                help = "barcodes use r, o, y, g, b, v, or ? for illegible",
                "invalid barcode color",
            )
            .with_source_code(input.to_string()));
        }
        if !code.is_empty() {
            barcodes.push(code.as_bytes());
        }
        offset += line.len();
    }
    tracing::debug!(count = barcodes.len(), "parsed barcodes");
    Ok(barcodes)
}
