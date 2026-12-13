# NumResolve

Exact, locale-aware parsing of human-written numbers, with explicit ambiguity instead of silent guesses.

NumResolve is a Rust library for validating numeric input in applications, imports, and data pipelines. It is deterministic, uses exact decimals, and requires no network access at runtime.

> Pre-release: the Rust, Python and npm packages are not yet published.

## Quick start

```rust
use numresolve::{Locale, NumberKind, Parser};

let value = Parser::new()
    .with_locale(Locale::KoKr)
    .parse_unique("1억 2,500만 원")
    .unwrap();

assert_eq!(value.value().as_str(), "125000000");
assert_eq!(value.kind(), NumberKind::Money("KRW".parse().unwrap()));
```

Use `parse_unique` when exactly one interpretation is required; ambiguity is a typed error containing every candidate. Use `parse` to inspect the candidate set directly. Without a locale, `1,234` can mean `1234` or `1.234`. A currency symbol such as `$` can also produce multiple currencies. Specify a locale and an expected currency when known; a currency preference does not turn an unmarked number into money.

## Python

The Python adapter uses the same Rust core, returns standard-library `Decimal` values, and has no runtime Python dependencies. It targets GIL-enabled CPython 3.11 and newer using the stable ABI.

Install from a source checkout with `pip install .` (a Rust toolchain is required).

```python
from decimal import Decimal
from numresolve import parse, parse_unique

value = parse_unique("1억 2,500만 원", locale="ko-KR")
assert value.value == Decimal("125000000")
assert value.currency == "KRW"

outcome = parse("1,234")
assert outcome.is_ambiguous
```

`parse_unique` raises `AmbiguousError` with every candidate if resolution is not unique. `ParseError.code` identifies parsing and option errors.

## JavaScript and TypeScript

The ESM package uses the same Rust core through WebAssembly. It has no runtime npm dependencies and returns exact decimal strings instead of JavaScript numbers. Node.js 22+ initializes automatically.

```typescript
import { parse, parseUnique } from "numresolve";

const value = parseUnique("1억 2,500만 원", { locale: "ko-KR" });
// value.value === "125000000", value.currency === "KRW"
const outcome = parse("1,234");
// outcome.isAmbiguous === true
```

In a browser, initialize the bundled WASM before parsing:

```typescript
import { init, parseUnique } from "numresolve/browser";

await init();
const value = parseUnique("3.5만원", { locale: "ko-KR" });
```

`parseUnique` throws `AmbiguousError` with all candidates when resolution is not unique. `ParseError.code` identifies invalid input and unsupported configuration. Pass options as a plain object with own data properties; inherited preferences and accessors are not accepted. See [contributing](https://github.com/baba9811/numresolve/blob/main/CONTRIBUTING.md) for a local npm build.

## Supported input

| Input | Locale | Exact value |
| --- | --- | --- |
| `1.234,56` | de-DE | 1234.56 |
| `12,34,567.89` | en-IN | 1234567.89 |
| `١٬٢٣٤٫٥٦` | ar-EG | 1234.56 |
| `3.5만 원` | ko-KR | 35000 KRW |
| `2.5万円` | ja-JP | 25000 JPY |
| `3.2亿` | zh-CN | 320000000 |
| `₹1.2 lakh` | en-IN | 120000 INR |
| `12.5%` | en-US | 0.125 (ratio) |

The initial locale set is en-US, en-GB, de-DE, fr-FR, ko-KR, ja-JP, zh-CN, zh-TW, en-IN, hi-IN, ar-EG, and pt-BR. Numeric profiles and currency data are derived from Unicode CLDR 49.0.0. Supported digit systems include Latin, fullwidth Latin, Arabic-Indic, and Devanagari in their applicable profiles.

Parsing consumes the whole input. Unsupported syntax, mixed digit systems, conflicting currencies, and malformed grouping return errors. Magnitude aliases are curated, not exhaustive. East Asian additive expressions require explicit coefficients and descending units; scientific notation is separate from magnitude suffixes. Currency grouping also accepts the documented CLDR accounting pattern. Arabic directional marks are recognized only at supported affix positions, never removed from numeric tokens. Currency codes use the pinned tender-currency table. Curated symbols are checked against all CLDR currency locales, independently of numeric locale support; they are not an exhaustive currency vocabulary. Locale alone does not choose a currency. Exact output removes insignificant trailing zeros and normalizes negative zero.

Limits: 4,096 input bytes, 256 input digits, absolute scientific exponent 256, 512 output digits, and 128 distinct interpretations. The parser does not extract numbers from prose, convert currencies, or evaluate arithmetic expressions.

## Development

Run `cargo test --locked` and `cargo doc --no-deps`. See [contributing](https://github.com/baba9811/numresolve/blob/main/CONTRIBUTING.md), the [roadmap](https://github.com/baba9811/numresolve/blob/main/ROADMAP.md), and [changes](https://github.com/baba9811/numresolve/blob/main/CHANGELOG.md).

## License

The original code is licensed under MIT or Apache-2.0, at your option. Derived CLDR data is distributed under Unicode-3.0; see the bundled Unicode license.
