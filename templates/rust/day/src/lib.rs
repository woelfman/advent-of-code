pub mod part1;
pub mod part2;

/// This day's puzzle input, from the year's shared `input/` directory.
pub fn input() -> miette::Result<String> {
    use miette::{Context, IntoDiagnostic};
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../input/__DAY__.txt");
    std::fs::read_to_string(path)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {path} (run `just get-input __DAY__`)"))
}
