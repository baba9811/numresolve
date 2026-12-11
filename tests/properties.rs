use numresolve::{Locale, NumberKind, ParseOutcome, Parser};
use proptest::prelude::*;

fn resolved(input: &str, locale: Locale) -> String {
    match Parser::new().with_locale(locale).parse(input).unwrap() {
        ParseOutcome::Resolved(value) => value.value().to_string(),
        other => panic!("expected a unique interpretation, got {other:?}"),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    #[test]
    fn western_grouping_preserves_integers(high in 1u32..1000, low in 0u32..1000) {
        let expected = (high * 1000 + low).to_string();
        prop_assert_eq!(resolved(&format!("{high},{low:03}"), Locale::EnUs), expected.clone());
        prop_assert_eq!(resolved(&format!("{high}.{low:03}"), Locale::DeDe), expected);
    }

    #[test]
    fn indian_grouping_preserves_integers(high in 1u32..100, middle in 0u32..100, low in 0u32..1000) {
        let expected = (high * 100_000 + middle * 1000 + low).to_string();
        prop_assert_eq!(resolved(&format!("{high},{middle:02},{low:03}"), Locale::EnIn), expected);
    }

    #[test]
    fn compact_units_preserve_exact_fractional_coefficients(whole in 0u64..100_000, fraction in 0u64..100) {
        let expected = (whole * 1_000_000 + fraction * 10_000).to_string();
        prop_assert_eq!(resolved(&format!("{whole}.{fraction:02}M"), Locale::EnUs), expected);
    }

    #[test]
    fn composite_magnitudes_are_additive(high in 1u64..1000, low in 0u64..10_000) {
        let expected = (high * 100_000_000 + low * 10_000).to_string();
        prop_assert_eq!(resolved(&format!("{high}억 {low}만"), Locale::KoKr), expected);
    }

    #[test]
    fn distinct_separator_interpretations_are_never_silently_chosen(high in 1u32..1000, low in 0u32..1000) {
        let input = format!("{high},{low:03}");
        let outcome = Parser::new().parse(&input).unwrap();
        let ParseOutcome::Ambiguous(candidates) = outcome else {
            return Err(TestCaseError::fail("ambiguous grouping was resolved"));
        };
        prop_assert_eq!(candidates.len(), 2);
        let integer = (high * 1000 + low).to_string();
        prop_assert!(candidates.iter().any(|c| c.value().as_str() == integer));
        for candidate in candidates {
            prop_assert_eq!(candidate.kind(), NumberKind::Number);
            prop_assert!(!candidate.locales().is_empty());
            for &locale in candidate.locales() {
                prop_assert_eq!(resolved(&input, locale), candidate.value().as_str());
            }
        }
    }

    #[test]
    fn arbitrary_unicode_inputs_are_total_and_candidates_distinct(input in any::<String>()) {
        match Parser::new().parse(&input) {
            Ok(ParseOutcome::Resolved(candidate)) => {
                prop_assert!(!candidate.locales().is_empty());
            }
            Ok(ParseOutcome::Ambiguous(candidates)) => {
                prop_assert!(candidates.len() > 1);
                for (index, candidate) in candidates.iter().enumerate() {
                    prop_assert!(!candidate.locales().is_empty());
                    prop_assert!(!candidates[..index].iter().any(|other|
                        other.value() == candidate.value() && other.kind() == candidate.kind()));
                }
            }
            Err(_) => {}
        }
    }
}
