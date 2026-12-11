# Roadmap

The goal is safe, exact numeric interpretation across languages, not a general natural-language extraction or arithmetic library.

## Core

- [ ] Exact decimal parsing with explicit ambiguity and structured errors.
- [ ] Locale-aware grouping, supported digit systems, currencies, percentages, and compact magnitudes.
- [ ] Reproducible locale data, regression fixtures, property tests, fuzzing, and benchmarks.
- [ ] Cross-platform CI, packaging checks, and documented supported syntax.

## Next

- Python bindings and wheels.
- JavaScript/TypeScript bindings and browser WebAssembly.
- Broader locale and currency coverage driven by real use cases.
- Diagnostics and performance improvements backed by tests and measurements.

Release dates are not promised. Compatibility and correctness take priority over adding formats.
