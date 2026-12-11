#![no_main]

use libfuzzer_sys::fuzz_target;
use numresolve::{ParseOutcome, Parser};

fuzz_target!(|input: &str| {
    if let Ok(outcome) = Parser::new().parse(input) {
        match outcome {
            ParseOutcome::Resolved(candidate) => assert!(!candidate.locales().is_empty()),
            ParseOutcome::Ambiguous(candidates) => {
                assert!(candidates.len() > 1);
                for (index, candidate) in candidates.iter().enumerate() {
                    assert!(!candidate.locales().is_empty());
                    assert!(!candidates[..index].iter().any(|other| {
                        other.value() == candidate.value() && other.kind() == candidate.kind()
                    }));
                }
            }
        }
    }
});
