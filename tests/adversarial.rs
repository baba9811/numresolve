use numresolve::{Locale, NumberKind, ParseError, Parser, ResolveError};

#[test]
fn byte_and_digit_limits_are_exact() {
    let p = Parser::new().with_locale(Locale::EnUs);
    let at_byte_limit = format!("{}1", " ".repeat(4095));
    assert_eq!(
        p.parse_unique(&at_byte_limit).unwrap().value().as_str(),
        "1"
    );
    assert_eq!(
        p.parse_unique(&(at_byte_limit + " ")),
        Err(ResolveError::Parse(ParseError::LimitExceeded))
    );

    let at_digit_limit = "9".repeat(256);
    assert_eq!(
        p.parse_unique(&at_digit_limit).unwrap().value().as_str(),
        at_digit_limit
    );
    assert_eq!(
        p.parse_unique(&(at_digit_limit + "9")),
        Err(ResolveError::Parse(ParseError::LimitExceeded))
    );

    // UTF-8 byte limits and digit limits are distinct.
    let wide = "９".repeat(256);
    assert_eq!(
        p.parse_unique(&wide).unwrap().value().as_str(),
        "9".repeat(256)
    );
    assert_eq!(
        p.parse_unique(&(wide + "９")),
        Err(ResolveError::Parse(ParseError::LimitExceeded))
    );
}

#[test]
fn exact_extreme_exponents_and_percentages_remain_exact() {
    let p = Parser::new().with_locale(Locale::EnUs);
    for (input, expected) in [
        ("1e256".to_owned(), format!("1{}", "0".repeat(256))),
        ("1e-256".to_owned(), format!("0.{}1", "0".repeat(255))),
        ("1e-256%".to_owned(), format!("0.{}1", "0".repeat(257))),
        ("-9e255".to_owned(), format!("-9{}", "0".repeat(255))),
        ("0e256".to_owned(), "0".to_owned()),
    ] {
        assert_eq!(
            p.parse_unique(&input).unwrap().value().as_str(),
            expected,
            "{input}"
        );
    }
    assert_eq!(
        p.parse_unique("1e257"),
        Err(ResolveError::Parse(ParseError::LimitExceeded))
    );
}

#[test]
fn arbitrary_invisible_characters_do_not_disappear() {
    let p = Parser::new();
    let inputs = [
        "1234",
        "12.5%",
        "USD 12.5",
        "1억 2,500만 원",
        "١٬٢٣٤٫٥٦",
        "₹1.2 lakh",
    ];
    let controls = [
        '\u{0000}', '\u{0009}', '\u{000a}', '\u{000d}', '\u{007f}', '\u{00ad}', '\u{200b}',
        '\u{200c}', '\u{200d}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}',
        '\u{2060}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{feff}',
    ];
    for input in inputs {
        assert!(p.parse(input).is_ok(), "{input}");
        for mark in controls {
            let midpoint = input.char_indices().nth(1).unwrap().0;
            for modified in [
                format!("{mark}{input}"),
                format!("{input}{mark}"),
                format!("{}{mark}{}", &input[..midpoint], &input[midpoint..]),
            ] {
                assert!(p.parse(&modified).is_err(), "{modified:?}");
            }
        }
    }
}

#[test]
fn incompatible_numeric_and_currency_tokens_are_not_partially_parsed() {
    let p = Parser::new();
    for input in [
        "USD 1 EUR",
        "1 USD EUR",
        "USD USD 1",
        "$1 USD",
        "USD $1",
        "1€2",
        "1-2",
        "1 + 2",
        "1/2",
        "1..2",
        "1,,2",
        "1e2e3",
        "1e",
        "1e+",
        "1% USD",
        "USD 1%",
        "1%%",
        "(1)",
        "(-USD 1)",
        "(USD -1)",
        "1.2 lakh crore",
        "1억 2억",
        "1만억",
        "1억 10000만",
        "１２3",
        "١2",
        "१2",
        "1\u{200e}2",
        "NaN",
        "Infinity",
    ] {
        assert!(p.parse(input).is_err(), "{input:?}");
    }
}

#[test]
fn candidate_provenance_preserves_values_after_explicit_resolution() {
    let p = Parser::new();
    for input in [
        "1,234", "1.234", "$1,234", "£1.234", "₱1.25", "¥1,234", "1.2M", "3.5만", "12.5%",
    ] {
        let parsed = p.parse(input).unwrap();
        for candidate in parsed.candidates() {
            for &locale in candidate.locales() {
                let mut explicit = p.with_locale(locale);
                if let NumberKind::Money(currency) = candidate.kind() {
                    explicit = explicit.with_currency(currency);
                }
                let unique = explicit.parse_unique(input).unwrap();
                assert_eq!(unique.value(), candidate.value(), "{input} {locale}");
                assert_eq!(unique.kind(), candidate.kind(), "{input} {locale}");
                assert_eq!(unique.locales(), &[locale]);
            }
        }
    }
}
