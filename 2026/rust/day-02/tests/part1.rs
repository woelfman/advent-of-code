use day_02::part1::process;
use miette::Result;
use rstest::rstest;

#[rstest]
#[case::walkthrough("obbvb", "16")]
#[case::each_color_once("roygbv", "11")]
#[case::reversed("vbgyor", "30")]
#[case::same_color("vvvvvv", "35")]
#[case::trailing_newline("obbvb\n", "16")]
#[test_log::test]
fn example(#[case] program: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(program)?);
    Ok(())
}

#[test_log::test]
fn bad_instruction_is_labelled() {
    let err = process("obxb").unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), (2, 1));
}
