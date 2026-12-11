# Roadmap

NumResolve aims to provide safe, exact numeric interpretation across languages, not general natural-language extraction or arithmetic.

## Core

- [x] Exact decimals, explicit ambiguity, and structured errors.
- [x] Locale-aware grouping, digit systems, currencies, percentages, and compact magnitudes.
- [x] Reproducible locale data, regression tests, property tests, and benchmarks.
- [ ] Complete cross-platform CI and run a sustained fuzzing campaign.
- [ ] Expand the independently reviewed conformance corpus and qualify the first crate release.

## Next

- Python bindings and wheels.
- JavaScript/TypeScript bindings and browser WebAssembly.
- Broader locale and currency coverage driven by real use cases.
- Richer diagnostics and measured performance improvements.

Compatibility and correctness take priority over adding formats.
