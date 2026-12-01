pub mod part1;
pub mod part2;

/// This day's puzzle input, from the year's shared `input/` directory.
pub fn input() -> anyhow::Result<String> {
    use anyhow::Context;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../input/__DAY__.txt");
    std::fs::read_to_string(path)
        .with_context(|| format!("reading {path} (run `just get-input __DAY__`)"))
}
