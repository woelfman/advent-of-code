use miette::{Context, IntoDiagnostic, Result};
use tracing_subscriber::EnvFilter;

/// This day's puzzle input, from the year's shared `input/` directory.
pub fn read() -> Result<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../input/__DAY__.txt");
    std::fs::read_to_string(path)
        .into_diagnostic()
        .wrap_err_with(|| format!("reading {path} (run `just get-input __DAY__`)"))
}

/// Log spans and events to stderr, filtered by `RUST_LOG` (default: off).
#[allow(dead_code)] // the bench includes this file but doesn't log
pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
}
