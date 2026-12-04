use day_01::part2::process;
use miette::Result;

const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

#[test_log::test]
fn example() -> Result<()> {
    assert_eq!("193050", process(EXAMPLE)?);
    Ok(())
}
