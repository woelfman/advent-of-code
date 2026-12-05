use day_05::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

#[rstest]
#[case::example(EXAMPLE, "4268")]
#[case::no_buttons("", "0")]
#[case::append_replaces_zero("[3]", "369")] // 0 + 3 + 33 + 333
#[case::zero_replace("[0->8]", "8")]
#[case::multiply_zero("[*11]", "0")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[test_log::test]
fn bad_button_is_labelled() {
    let err = process("[9] [frob]").unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), (4, 6));
}
