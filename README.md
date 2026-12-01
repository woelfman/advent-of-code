# Advent of Code

Solutions organised by year and language:

```
2025/
  input/          # NN.txt puzzle inputs, shared by every language (gitignored)
  rust/           # Cargo workspace, one crate per day:
    day-07/
      src/lib.rs          # just `pub mod` declarations
      src/input.rs        # input::read() -> ../../input/07.txt
      src/part1.rs        # pub fn process(input: &str) -> miette::Result<String>
      src/part2.rs
      src/bin/part1.rs    # runs part 1 on the real input
      tests/part1.rs      # integration tests (examples from the puzzle)
      tests/part2.rs
      benches/bench.rs    # divan
  python/         # ...any other language, each with its own justfile
templates/<lang>/
  year/           # copied by `just new YEAR LANG` (__YEAR__ is substituted)
  day/            # copied by that language's `just create N` (__YEAR__, __DAY__)
xtask/           # `cargo xtask login|check|input` (used by the justfiles)
```

## Setup

Requires [`just`](https://github.com/casey/just) and stable Rust.
Rust also uses `cargo-nextest` and [`bacon`](https://dystroy.org/bacon) (`cargo binstall bacon`); Python uses `uv` (for `uvx pytest`).

Log in once; the cookie lasts about a month:

```
just login                      # GitHub: prompts for username, password, 2FA code
pass show github | just login   # password piped from a password manager also works
just check-session              # is the saved cookie still valid?
```

`just login` signs in to Advent of Code through GitHub without a browser, prompting for
whatever GitHub asks (password, authenticator/SMS code, emailed device code). Your username
is remembered as `AOC_GITHUB_USER`; the password is never stored. The session cookie goes in
the repo-root `.env` (gitignored, mode 600).

Other options:

- `just login --browser [NAME]` opens a browser window with a dedicated profile and captures the
  cookie once you've logged in. Use it for Google/Reddit/Twitter accounts, or when your GitHub 2FA
  is passkey/GitHub Mobile only. Works with Firefox, LibreWolf, Waterfox, Chromium, Chrome, Brave
  and Edge, native or Flatpak.
- `just login --paste` lets you paste a `session` cookie value you copied yourself.

## Usage

From the repo root:

| command | what it does |
| --- | --- |
| `just` | list recipes, years/languages, and templates |
| `just new 2026 rust` | start a new year/language from `templates/rust/year` |
| `just login` | get a session cookie (see Setup) |
| `just get-input 2026 1` | download `2026/input/01.txt` (`--force` to overwrite) |
| `just day 2026 rust test 1` | run any per-language recipe (same as `just 2026/rust/test 1`) |

Inside a `YEAR/LANG` directory (Rust shown; Python has the same minus benchmarks):

| command | what it does |
| --- | --- |
| `just create 8` | scaffold `day-08/` from the template and fetch its input |
| `just work 8` | re-run tests on every save (bacon: `t` tests, `c` clippy, `k` check) |
| `just test 8 [part]` | run the day's tests (all, or part 1 or 2) |
| `just run 8 [part]` | run both parts (or just 1 or 2) against the real input, release build |
| `just lint 8` | clippy |
| `just bench 8 [part]` | divan benchmark for one day (all, or part 1 or 2) |
| `just bench-all` | benchmark everything into `benchmarks.txt` |

## Adding a language

Create `templates/<lang>/year/justfile` with at least `create`, `get-input`, `run` and `test`
recipes (copy `templates/python` as a starting point), and put the day skeleton in
`templates/<lang>/day/`. Solutions should read `../input/NN.txt`.
