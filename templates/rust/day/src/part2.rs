use anyhow::Result;

pub fn process(input: &str) -> Result<String> {
    let _ = input;
    todo!("day __DAY__ part 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
";

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!("", process(TEST)?);
        Ok(())
    }
}
