use crate::{board::Board, circuit::repair};
use miette::Result;
use tracing::instrument;

/// Microseconds to print the board repaired into a single closed loop.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let mut board = Board::parse(input)?;
    repair(&mut board)?;
    Ok(board.print_time().to_string())
}
