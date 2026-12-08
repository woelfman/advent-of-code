use miette::{LabeledSpan, Result, miette};
use tracing::instrument;
use winnow::ascii::{alpha1, dec_uint, line_ending, multispace0, space0};
use winnow::combinator::{alt, eof, preceded, terminated};
use winnow::error::{ContextError, StrContext};
use winnow::prelude::*;

/// The seed and where the password sits in the extended string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Params<'a> {
    pub seed: &'a str,
    /// 1-based position of the password's first letter.
    pub start: u64,
    pub len: usize,
}

impl<'a> Params<'a> {
    #[instrument(level = "debug", skip_all, err)]
    pub fn parse(input: &'a str) -> Result<Self> {
        /// `label value`, on a line of its own (the last may lack its newline)
        fn field<'i, O>(
            label: &'static str,
            value: impl Parser<&'i str, O, ContextError>,
        ) -> impl Parser<&'i str, O, ContextError> {
            terminated(
                preceded((label, space0), value),
                (space0, alt((line_ending, eof))),
            )
        }

        let (seed, start, len) = terminated(
            (
                field("Seed:", alpha1),
                field(
                    "Password start:",
                    dec_uint
                        .verify(|&start: &u64| start > 0)
                        .context(StrContext::Label("1-based password start")),
                ),
                field("Password length:", dec_uint),
            ),
            (multispace0, eof),
        )
        .parse(input)
        .map_err(|e| {
            miette!(
                labels = vec![LabeledSpan::at(e.char_span(), e.inner().to_string())],
                "malformed parameters"
            )
            .with_source_code(input.to_owned())
        })?;
        Ok(Self { seed, start, len })
    }

    /// The `len` letters starting at the `start`th letter of the extended seed.
    pub fn password(&self) -> Result<String> {
        let Some(extra) = (self.len as u64).checked_sub(1) else {
            return Ok(String::new());
        };
        let first = self.start - 1;
        let last = first
            .checked_add(extra)
            .ok_or_else(|| miette!("the password runs past letter {}", u64::MAX))?;
        // inclusive, so a password ending on index u64::MAX doesn't overflow
        (first..=last)
            .map(|i| letter_at(self.seed.as_bytes(), i).map(char::from))
            .collect()
    }
}

/// The letter at 0-based index `i` of the extended seed, without building it.
///
/// Step `k` appends `k` letters starting at index `base(k) = seed.len() + k(k-1)/2`,
/// and its `o`th one is a copy of index `2k - 2 - o`. Each such hop moves
/// from around `k²/2` down to around `2k`, so only a handful are needed to land
/// in the seed.
fn letter_at(seed: &[u8], i: u64) -> Result<u8> {
    let seed_len = seed.len() as u64;
    // Step k's earliest copied letter, 2k - 2, already exists when
    // (k-1)(k-4) + 2·seed_len > 0. That holds for every step from two letters
    // up, but a lone letter can't get past step 1: step 2 needs a third.
    if seed_len < 2 && i > seed_len {
        return Err(miette!(
            "a {seed_len}-letter seed extends to only {} letters, not index {i}",
            seed_len + 1
        ));
    }
    let mut at = i;
    while at >= seed_len {
        let k = last_step_within(at - seed_len);
        let base = seed_len + triangle(k).expect("k(k-1)/2 <= at");
        let src = 2 * k - 2 - (at - base);
        debug_assert!(src < base, "step {k} copies from index {src} of {base}");
        at = src;
    }
    Ok(seed[at as usize])
}

/// `k(k-1)/2`, the letters added before step `k`, or `None` past `u64::MAX`.
fn triangle(k: u64) -> Option<u64> {
    if k.is_multiple_of(2) {
        (k / 2).checked_mul(k - 1)
    } else {
        k.checked_mul((k - 1) / 2)
    }
}

/// The largest `k` with `k(k-1)/2 <= m`.
fn last_step_within(m: u64) -> u64 {
    // k is about sqrt(2m); start a few off and step to it, as 2m may overflow
    let mut k = ((m / 2).isqrt() * 2).max(1);
    while triangle(k + 1).is_some_and(|t| t <= m) {
        k += 1;
    }
    while triangle(k).is_none_or(|t| t > m) {
        k -= 1;
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The string after the example's 11 steps.
    const EXTENDED: &str =
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";

    #[test]
    fn matches_naive_extension() {
        for (i, &want) in EXTENDED.as_bytes().iter().enumerate() {
            assert_eq!(want, letter_at(b"abcde", i as u64).unwrap(), "index {i}");
        }
    }

    #[test]
    fn one_letter_seed_runs_out() {
        assert_eq!(b'a', letter_at(b"a", 1).unwrap());
        assert!(letter_at(b"a", 2).is_err());
        assert!(letter_at(b"a", u64::MAX).is_err());
    }
}
