use day_03::part1::process;
use miette::Result;
use rstest::rstest;

#[rstest]
#[case::outer("#...#\n.....\n.....\n.....\n#...#\n", "1")]
#[case::offset(".#..#\n.....\n.....\n.#..#\n.....\n", "1")]
#[case::small(".....\n.....\n.##..\n.##..\n.....\n", "1")]
#[case::noisy("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", "1")]
#[case::nested("#..#\n.##.\n.##.\n#..#\n", "2")]
#[case::shared_corner("#...#\n.....\n..#.#\n.....\n#.#.#\n", "2")]
#[case::overlapping("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", "2")]
#[case::adjacent(".##..\n.##.#\n.....\n#.##.\n..##.\n", "2")]
#[case::lattice("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", "5")]
#[case::full("#####\n#####\n#####\n#####\n#####\n", "30")]
#[case::no_trailing_newline("##\n##", "1")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[test_log::test]
fn bad_character_is_labelled() {
    let err = process("#.\n#x\n").unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), (4, 1));
}
