# Roadmap

NumResolve aims to provide safe, exact numeric interpretation across languages, not general natural-language extraction or arithmetic.

## Core

- [x] Exact decimals, explicit ambiguity, and structured errors.
- [x] Locale-aware grouping, digit systems, currencies, percentages, and compact magnitudes.
- [x] Reproducible locale data, regression tests, property tests, and benchmarks.
- [x] Cross-platform CI and initial fuzz smoke test.
- [x] Independent formatter conformance corpus.
- [x] Strict unique-resolution API and expanded currency symbol coverage.
- [x] Adversarial input and resource-boundary regression tests.
- [x] Ten-minute sustained fuzz campaign.
- [x] Shared exact-value, ambiguity, and error contract fixtures across language adapters.
- [ ] Independent review of adversarial cases.
- [x] Complete six-package release candidate verification in remote CI.
- [x] Paired Core performance comparison and draft release notes.
- [x] GitHub-native CodeQL and dependency review; required CodeQL merge check.
- [x] Source archive identity and wheel RECORD verification.
- [x] Opt-in candidate provenance verified on protected main.
- [ ] Final independent release review.
- [ ] Qualify the first crate release.

## Next

- [x] Typed Python API, native wheel and source distribution.
- [x] Cross-platform Python wheel and source distribution checks.
- [x] Bundle third-party dependency and Rust toolchain notices.
- [ ] Configure trusted publishing and publish Python distributions.
- [x] Typed JavaScript API, npm tarball and browser WebAssembly.
- [x] Include license notices in the npm package and verify the installed archive.
- [ ] Configure trusted publishing and publish the npm package.
- Broader locale and currency coverage driven by real use cases.
- Richer diagnostics and measured performance improvements.

Compatibility and correctness take priority over adding formats.
