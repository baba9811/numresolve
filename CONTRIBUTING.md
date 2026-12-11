# Contributing

Thank you for improving NumResolve. Keep changes focused, discuss substantial API changes before implementing them, and include reproducible inputs for parser defects.

## Local checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
cargo deny check
```

Add a failing regression or contract test before changing parsing behavior. Preserve exact decimal values, explicit ambiguity, and full-input validation. Do not change generated data by hand.

## Locale data

Install the pinned CLDR JSON packages into a temporary directory, run the generator, then format and inspect the changes:

```sh
data_dir=$(mktemp -d)
npm install --prefix "$data_dir" --ignore-scripts --no-audit --no-fund \
  cldr-core@49.0.0 cldr-numbers-full@49.0.0
python3 tools/generate_locale_data.py "$data_dir/node_modules"
cargo fmt --all
```

Use descriptive branches such as `feature/locale-name` or `fix/grouping` and Conventional Commits. Open a pull request with the rationale, tests, and compatibility implications.
