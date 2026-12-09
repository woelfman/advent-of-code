use day_09::{Board, part1::process};
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

const UNDAMAGED: &str = "\
F-7
|#|
L-J
";

const LARGER: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "290521")]
#[case::undamaged(UNDAMAGED, "50104")]
#[case::larger(LARGER, "1853455")]
#[case::no_trailing_newline("F-7\n|#|\nL-J", "50104")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::example(EXAMPLE, "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n")]
#[case::larger(
    LARGER,
    "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n"
)]
#[test_log::test]
fn deduced_board(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    let mut board = Board::parse(input)?;
    board.deduce()?;
    assert_eq!(expected, board.render());
    Ok(())
}

#[rstest]
#[case::ragged("..\n.\n")]
#[case::unknown_tile(".x\n..\n")]
#[case::contradiction("-\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
