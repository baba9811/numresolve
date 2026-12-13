# Changelog

Changes are tracked before publication. Versions follow Semantic Versioning.

## Unreleased

Initial release candidate (0.1.0).

### Added

- Exact decimal parsing of complete numeric inputs with 12 supported locales, four digit systems, scientific notation, percentages, and curated compact and compound magnitudes.
- Currency codes and curated symbols with explicit numeric and currency ambiguity, strict unique resolution, and structured errors.
- Typed CPython 3.11+ adapter returning standard-library Decimal values.
- Typed ESM package for Node.js 22+ and browsers, using a single WebAssembly module and exact decimal strings.
- Bounded input, exponent, output, and candidate counts; deterministic embedded CLDR data.
- Shared contract fixtures, independent formatter reference data, property tests, and fuzz campaigns.

### Distribution

- Rust source crate, CPython stable-ABI wheels for Linux x86_64, macOS arm64, and Windows x86_64, a Python source distribution, and an npm tarball.
- Bundled project and dependency license notices, cross-platform installation checks, and checksummed release candidates.

### Limitations

- Locale and currency-symbol coverage is curated, not universal. No prose extraction, arithmetic evaluation, or currency conversion.
- Packages are not published yet.
