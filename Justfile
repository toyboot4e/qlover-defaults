# Recipes of Mejiro, as in `just mejiro build`.
mod mejiro "plugins/mejiro"

# Lists the recipes.
[private]
default:
    @just --list

# Runs the linters and all tests.
check: lint check-scripts test

# Runs every linter of the commit hook on all files.
lint:
    hk check --all

# Fetches the dictionaries of the other projects into `sources/`, if they are not at their commits.
fetch:
    cargo run --quiet --manifest-path tests/Cargo.toml --example fetch

# Moves the sources, or only those named, to their newest commits, and writes the system files from them.
bump *sources:
    python3 scripts/bump.py {{ sources }}
    just fetch
    "${PLOVER_STROKE_PYTHON:-python3}" scripts/write_systems.py
    treefmt --quiet

# Compares the system files with the Plover plugins that they come from.
check-scripts: fetch
    python3 scripts/check_plover.py
    "${PLOVER_STROKE_PYTHON:-python3}" scripts/write_systems.py --check

# Runs all tests.
test: test-systems test-plover mejiro::test

# Tests the systems with qlover.
test-systems *args: fetch
    cargo test --manifest-path tests/Cargo.toml --test systems {{ args }}

# Compares the systems with Plover, if `PLOVER_STROKE_PYTHON` is set, as in the development shell.
test-plover *args: fetch
    cargo test --manifest-path tests/Cargo.toml --test plover {{ args }}
