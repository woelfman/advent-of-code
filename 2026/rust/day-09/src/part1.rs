use crate::board::Board;
use miette::Result;
use tracing::instrument;

/// Microseconds to print every trace whose shape can be deduced.
#[instrument(skip_all, ret, err)]
pub fn process(input: &str) -> Result<String> {
    let mut board = Board::parse(input)?;
    board.deduce()?;
    Ok(board.print_time().to_string())
}
