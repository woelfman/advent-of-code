use std::collections::BTreeSet;

use miette::{LabeledSpan, Result, miette};
use tracing::instrument;

/// One of the fancy microwave's buttons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    /// `[A]`: append the digits of A (replacing a lone 0).
    Append(String),
    /// `[*A]`
    Mul(u64),
    /// `[/A]`, rounding down
    Div(u64),
    /// `[A->B]`: replace every occurrence of A's digits with B's.
    Replace(String, String),
    /// `[oct]`: show the octal digits of the value.
    Oct,
    /// `[bksp]`: drop the last digit (0 if only one).
    Bksp,
}

impl Button {
    /// The value after pressing this button on `value`, or `None` if it would
    /// overflow a `u64` (or divide by zero).
    pub fn press(&self, value: u64) -> Option<u64> {
        match self {
            Button::Append(a) => digits(&format!("{}{a}", nonzero(value))),
            Button::Mul(a) => value.checked_mul(*a),
            Button::Div(a) => value.checked_div(*a),
            Button::Replace(a, b) => digits(&value.to_string().replace(a, b)),
            Button::Oct => digits(&format!("{value:o}")),
            Button::Bksp => Some(value / 10),
        }
    }
}

/// `value` as a prefix to append to: empty for 0, since appending replaces it.
fn nonzero(value: u64) -> String {
    if value == 0 {
        String::new()
    } else {
        value.to_string()
    }
}

/// A displayed digit string read back as a number (leading zeros dropped).
fn digits(s: &str) -> Option<u64> {
    s.parse().ok()
}

/// Every value reachable from 0 in at most `presses` button presses (`None`
/// for any number), where a press that would show more than `max` does nothing.
#[instrument(level = "debug", skip(buttons), ret(level = "trace"))]
pub fn reachable(buttons: &[Button], presses: Option<usize>, max: u64) -> BTreeSet<u64> {
    let mut seen = BTreeSet::from([0]);
    let mut frontier = vec![0];
    let mut step = 0;
    while !frontier.is_empty() && presses.is_none_or(|n| step < n) {
        step += 1;
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().filter_map(move |b| b.press(v)))
            .filter(|&v| v <= max && seen.insert(v))
            .collect();
        tracing::debug!(step, new = frontier.len(), total = seen.len());
    }
    seen
}

/// Buttons written as `[label]`, separated by whitespace.
#[instrument(level = "debug", skip_all, fields(bytes = input.len()), ret)]
pub fn parse(input: &str) -> Result<Vec<Button>> {
    let bad = |at: usize, len: usize, msg: &str| {
        miette!(
            labels = vec![LabeledSpan::at(at..at + len.max(1), msg)],
            help = "buttons look like [3], [*11], [/7], [1->8], [oct], or [bksp]",
            "invalid button",
        )
        .with_source_code(input.to_string())
    };
    let number = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());

    let mut buttons = Vec::new();
    let mut rest = input;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok(buttons);
        }
        let at = input.len() - rest.len();
        let end = rest.find(']').filter(|_| rest.starts_with('['));
        let Some(end) = end else {
            return Err(bad(
                at,
                rest.find(char::is_whitespace).unwrap_or(rest.len()),
                "expected [button]",
            ));
        };
        let label = &rest[1..end];
        let button = match label {
            "oct" => Some(Button::Oct),
            "bksp" => Some(Button::Bksp),
            _ if number(label) => Some(Button::Append(label.to_string())),
            _ => match (
                label.strip_prefix('*'),
                label.strip_prefix('/'),
                label.split_once("->"),
            ) {
                (Some(a), ..) => a.parse().ok().map(Button::Mul),
                (_, Some(a), _) => a.parse().ok().filter(|&a| a != 0).map(Button::Div),
                (.., Some((a, b))) if number(a) && number(b) => {
                    Some(Button::Replace(a.to_string(), b.to_string()))
                }
                _ => None,
            },
        };
        let Some(button) = button else {
            return Err(bad(at, end + 1, "unknown button"));
        };
        buttons.push(button);
        rest = &rest[end + 1..];
    }
}
