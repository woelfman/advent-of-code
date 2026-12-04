use day_01::part1::process;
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
    assert_eq!("186276", process(EXAMPLE)?);
    Ok(())
}

#[test_log::test]
fn bad_line_is_labelled() {
    let err = process("12\n 4x5\n7\n").unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), (4, 3));
}
