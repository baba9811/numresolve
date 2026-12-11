# Repository working agreements

NumResolve parses human-written numeric values exactly and exposes ambiguity instead of guessing.

## Architecture and API

- Organize code by cohesive domain responsibilities. Keep dependencies acyclic and directed toward the core; adapters must not own parsing rules.
- Prefer idiomatic Rust, small public APIs, private implementation details, and explicit typed errors. Avoid speculative abstractions and unnecessary crates.
- Preserve exact decimal values. Never silently round, truncate input, choose between distinct interpretations, or infer currency from locale alone.
- Bound work on untrusted input. Reject unsupported syntax and resource exhaustion predictably; keep the core free of unsafe code, I/O, and mutable global state.
- Reuse maintained open-source components when they reduce risk. Check licensing, security, compatibility, and dependency cost before adding them.
- Pin internationalization data and make generation reproducible. Treat changes to accepted syntax, diagnostics, and results as compatibility-sensitive.

## Development and verification

- Read the relevant implementation and tests before editing. Plan substantive changes; keep edits focused and preserve unrelated work.
- Write failing behavior tests before implementation. Cover regression cases, invalid input, ambiguity, numeric boundaries, and Unicode; use properties and fuzzing where useful.
- Run formatting, lint, tests, documentation, and relevant CI-equivalent checks. Review the diff for correctness and unnecessary complexity. Never report unrun checks as passing.
- Preserve public API compatibility and the declared minimum supported Rust version. Measure performance claims with reproducible benchmarks.

## Documentation

- Write public documentation, identifiers, comments, and commit messages in English.
- Keep the README concise, examples runnable, and the roadmap aligned with verified capabilities. Document API contracts, errors, limits, and compatibility in Rustdoc.
- Explain why or non-obvious invariants in comments; do not restate code. Avoid redundant documentation, generated repository maps, and speculative plans in public history.

## Git and security

- Use descriptive lowercase branches with prefixes such as feature/, fix/, docs/, chore/, refactor/, test/, or perf/. Keep the default branch protected.
- Use focused Conventional Commits. Inspect staged changes and keep private planning artifacts, credentials, personal settings, and build output out of Git.
- Never weaken tests or security gates to obtain a passing result. Use least privilege for automation; verify third-party actions and dependency sources.
- Do not rewrite shared history, merge, publish packages, or make unrelated external changes without authorization. Report blockers and remaining risks accurately.
