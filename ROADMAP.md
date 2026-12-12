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
- [ ] Sustained fuzzing and independently reviewed adversarial cases.
- [ ] Qualify the first crate release.

## Next

- [x] Typed Python API, native wheel and source distribution.
- [x] Cross-platform Python wheel and source distribution checks.
- [ ] Qualify bundled dependency notices and Python publishing.
- [x] Typed JavaScript API, npm tarball and browser WebAssembly.
- [ ] Qualify bundled dependency notices and npm publishing.
- Broader locale and currency coverage driven by real use cases.
- Richer diagnostics and measured performance improvements.

Compatibility and correctness take priority over adding formats.
