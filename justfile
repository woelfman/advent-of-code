# Advent of Code, organised as YEAR/LANG/ with shared inputs in YEAR/input/.
#
# Day-level recipes live in each YEAR/LANG/justfile. Run them from inside
# that directory (`cd 2025/rust && just test 7`) or from here with a path
# prefix (`just 2025/rust/test 7`), or use the `day` shortcut below.

xtask := "cargo run --quiet --manifest-path " + justfile_directory() / "xtask/Cargo.toml --"

default:
    @just --list
    @echo
    @echo "years/languages:"
    @ls -d [0-9][0-9][0-9][0-9]/*/ 2>/dev/null | grep -v /input/ | sed 's|/$||; s|^|    |' || true
    @echo "templates: $(ls templates | tr '\n' ' ')"

# start a new YEAR/LANG from templates/LANG/year, e.g. `just new 2026 rust`
new year lang:
    #!/usr/bin/env bash
    set -euo pipefail
    src="templates/{{lang}}/year"; dst="{{year}}/{{lang}}"
    [ -d "$src" ] || { echo "no template for '{{lang}}' (have: $(ls templates | tr '\n' ' '))"; exit 1; }
    [ -e "$dst" ] && { echo "$dst already exists"; exit 1; }
    mkdir -p "{{year}}/input" && touch "{{year}}/input/.keep"
    cp -r "$src" "$dst"
    grep -rl __YEAR__ "$dst" | xargs -r sed -i 's/__YEAR__/{{year}}/g'
    echo "created $dst — next: just day {{year}} {{lang}} create 1"

# run any per-language recipe, e.g. `just day 2025 rust test 7`
day year lang recipe *args:
    just {{year}}/{{lang}}/{{recipe}} {{args}}

# log in via GitHub (prompts for password + 2FA); also: --browser [NAME] | --paste
login *flags:
    {{xtask}} login {{flags}}

# check that the saved session cookie still works
check-session:
    {{xtask}} check

# download YEAR/input/NN.txt (pass --force to overwrite)
get-input year day *flags:
    {{xtask}} input {{year}} {{day}} {{flags}}
