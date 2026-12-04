use day_02::part2::process;
use miette::Result;
use rstest::rstest;

#[rstest]
#[case::walkthrough("rybryb", "32")]
#[case::violets("vrvbvg", "33")]
#[case::groovy("groovyyoyo", "55")]
#[case::three_rainbows("roygbvroygbvroygbv", "103")]
#[test_log::test]
fn example(#[case] program: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(program)?);
    Ok(())
}
