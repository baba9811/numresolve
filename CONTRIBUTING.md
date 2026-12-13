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

Pull requests also check public API compatibility against their base commit. Add a failing regression or contract test before changing parsing behavior. Preserve exact decimal values, explicit ambiguity, and full-input validation. Do not change generated data by hand.

## Locale data

Install the pinned CLDR JSON packages into a temporary directory, run the generator, then format and inspect the changes:

```sh
data_dir=$(mktemp -d)
npm install --prefix "$data_dir" --ignore-scripts --no-audit --no-fund \
  cldr-core@49.0.0 cldr-numbers-full@49.0.0
python3 tools/generate_locale_data.py "$data_dir/node_modules"
cargo fmt --all
```

## Conformance fixtures

The committed reference corpus uses the ICU-backed JavaScript formatter with independently known exact quarter-unit values. It covers locale, currency, percentage, sign and accounting formats. Regenerate intentionally using the Node, ICU and CLDR versions in the fixture header, then inspect the diff:

```sh
node tools/generate_conformance.mjs > tests/fixtures/intl-conformance.tsv
cargo test --locked --test conformance
```

Use descriptive branches such as `feature/locale-name` or `fix/grouping` and Conventional Commits. Open a pull request with the rationale, tests, and compatibility implications.


The shared parsing contract fixture contains hand-specified expected candidate sets and error codes. All three language interfaces run these cases in addition to the independent formatter corpus. Update the common fixture when changing the public parsing contract.

## Python adapter

Use CPython 3.11 or newer and install the package into an isolated environment. Run tests against the installed extension, not the source tree.

```sh
python -m pip install .
python -m unittest discover -s bindings/python/tests
```

For adapter changes, also run Rust formatting and Clippy against the binding manifest, Ruff and mypy against the Python package, and the dependency policy for both Cargo manifests. CI builds native wheels, tests multiple CPython versions and rebuilds the source distribution. Keep the Python adapter free of numeric interpretation logic.


## JavaScript adapter

Use Node.js 22 or newer, a Rust toolchain with the WASM target, and the wasm-bindgen CLI matching the adapter's pinned crate version.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd bindings/javascript
npm ci --ignore-scripts
npm run build
npm run typecheck
npm run format:check
npm run test:package
```

The package test installs the npm tarball into a temporary consumer and checks its TypeScript declarations, project licenses, public API, and actual browser execution. Set `CHROME_BIN` if Chrome or Chromium is not in a standard location. Generated bindings and packages must not be committed.


## Performance and security

Use the same harness and toolchain to compare a change against its base commit:

```sh
python3 tools/compare_benchmarks.py --base "$(git rev-parse origin/main)" --output dist/benchmark-report.json
```

Seven alternating paired measurements cover common, ambiguous, and rejected inputs. CI requires a valid report and warns when at least five pairs are both 25% and 100 ns slower. Timing warnings are advisory on shared runners; use `--enforce` on a controlled machine. Raw samples are retained with the report.

Dependency review checks new high-severity vulnerabilities in PRs, in addition to the existing dependency policy. CodeQL scans Rust, Python, JavaScript/TypeScript, and workflows. Keep action references pinned to full commit SHAs and grant only necessary permissions. Review scan findings before release.

## Release candidates

Release builds use Rust 1.97.1, whose standard-library copyright notice is bundled with binary distributions. If redistributing builds made with another toolchain, include the corresponding toolchain notice. Regenerate dependency notices whenever a binding lockfile changes:

```sh
cargo fetch --locked --manifest-path bindings/python/Cargo.toml
cargo fetch --locked --manifest-path bindings/javascript/Cargo.toml
python3 tools/generate_notices.py
python3 tools/verify_release.py
```

CI builds and tests the Core crate, three native wheels, the Python source distribution and the npm tarball. It verifies source archives against tracked package files, wheel RECORD hashes and sizes, metadata, and bundled notices, then uploads a version-consistent candidate bundle with SHA-256 checksums. The CI workflow can be dispatched manually for a release rehearsal; use the sustained option in the Fuzz workflow for a ten-minute run. These workflows never publish packages or tags. The npm artifact is copied from the package that passed the installed-consumer tests. To verify a downloaded candidate without replacing its original checksum manifest:

```sh
python3 tools/verify_release.py --artifacts dist/release-candidate --verify-only
```

A checksum verifies integrity against the supplied manifest, not the identity of its author. Keep the original candidate and checksum manifest together. An explicit CI dispatch on protected `main` with `attest_candidate` enabled adds GitHub build provenance to the verified files without publishing them to any registry. Verify an attested file against the expected release commit and CI workflow:

```sh
gh attestation verify FILE --repo baba9811/numresolve \
  --signer-workflow baba9811/numresolve/.github/workflows/ci.yml \
  --source-ref refs/heads/main --source-digest EXPECTED_COMMIT \
  --deny-self-hosted-runners
```

This records build origin, not an independent security audit.

Publishing is a separate, authorized step. Configure registry trusted publishers and restricted publishing environments before enabling publication.
