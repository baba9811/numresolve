#![no_main]

use libfuzzer_sys::fuzz_target;
use numresolve::{NumberKind, ParseOutcome, Parser, ResolveError};

fuzz_target!(|input: &str| {
    let parser = Parser::new();
    let result = parser.parse(input);
    match (&result, parser.parse_unique(input)) {
        (Err(parse), Err(ResolveError::Parse(resolve))) => assert_eq!(*parse, resolve),
        (Ok(ParseOutcome::Resolved(candidate)), Ok(unique)) => assert_eq!(*candidate, unique),
        (Ok(ParseOutcome::Ambiguous(candidates)), Err(ResolveError::Ambiguous(unique))) => {
            assert_eq!(*candidates, unique);
        }
        other => panic!("unique resolution disagrees with parse: {other:?}"),
    }
    let Ok(outcome) = result else { return };
    let candidates = outcome.candidates();
    assert!(!candidates.is_empty());
    if matches!(outcome, ParseOutcome::Ambiguous(_)) {
        assert!(candidates.len() > 1);
    }
    for (index, candidate) in candidates.iter().enumerate() {
        assert!(!candidate.locales().is_empty());
        assert!(!candidates[..index].iter().any(|other| {
            other.value() == candidate.value() && other.kind() == candidate.kind()
        }));
        // Sample both ends of the candidate set to bound the fuzzing overhead.
        if index == 0 || index == candidates.len() - 1 {
            let locale = candidate.locales()[0];
            let mut explicit = parser.with_locale(locale);
            if let NumberKind::Money(currency) = candidate.kind() {
                explicit = explicit.with_currency(currency);
            }
            let resolved = explicit
                .parse_unique(input)
                .expect("candidate must be reproducible");
            assert_eq!(resolved.value(), candidate.value());
            assert_eq!(resolved.kind(), candidate.kind());
            assert_eq!(resolved.locales(), &[locale]);
        }
    }
});
