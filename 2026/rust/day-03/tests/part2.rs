use day_03::part2::process;
use miette::Result;
use rstest::rstest;

#[rstest]
#[case::aligned("#...#\n.....\n.....\n.....\n#...#\n", "1")]
#[case::tilted(".#...\n....#\n.....\n#....\n...#.\n", "1")]
#[case::diamond("..#..\n.....\n#...#\n.....\n..#..\n", "1")]
#[case::steep("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", "1")]
#[case::lattice("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", "6")]
#[case::tilted_lattice("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", "6")]
#[case::noisy("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", "5")]
#[case::full(
    "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
    "196"
)]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}
