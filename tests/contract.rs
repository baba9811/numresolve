use numresolve::{
    Candidate, CurrencyCode, Locale, NumberKind, ParseError, ParseOutcome, Parser, ResolveError,
};

fn input(text: &str) -> String {
    if let Some(hex) = text.strip_prefix("hex:") {
        assert_eq!(hex.len() % 2, 0);
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        String::from_utf8(bytes).unwrap()
    } else {
        text.to_owned()
    }
}

fn code(error: ParseError) -> &'static str {
    match error {
        ParseError::EmptyInput => "empty_input",
        ParseError::InvalidSyntax => "invalid_syntax",
        ParseError::MixedDigitSystems => "mixed_digit_systems",
        ParseError::UnsupportedDigitSystem => "unsupported_digit_system",
        ParseError::CurrencyConflict => "currency_conflict",
        ParseError::LimitExceeded => "limit_exceeded",
        _ => "unknown",
    }
}

fn key(candidate: &Candidate) -> String {
    let (kind, currency) = match candidate.kind() {
        NumberKind::Number => ("number", "-".to_owned()),
        NumberKind::Percent => ("percent", "-".to_owned()),
        NumberKind::Money(code) => ("money", code.to_string()),
        _ => panic!("unknown kind"),
    };
    format!("{kind}:{currency}:{}", candidate.value())
}

#[test]
fn shared_parsing_contract() {
    let mut count = 0;
    for row in include_str!("fixtures/parse-contract.tsv")
        .lines()
        .filter(|row| !row.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [label, locale, currency, text, expected] = fields.as_slice() else {
            panic!("malformed row: {row}")
        };
        count += 1;
        let input = input(text);
        let mut parser = Parser::new();
        if *locale != "-" {
            match locale.parse::<Locale>() {
                Ok(locale) => parser = parser.with_locale(locale),
                Err(_) => {
                    assert_eq!(*expected, "error:unsupported_locale", "{label}");
                    continue;
                }
            }
        }
        if *currency != "-" {
            match currency.parse::<CurrencyCode>() {
                Ok(currency) => parser = parser.with_currency(currency),
                Err(_) => {
                    assert_eq!(*expected, "error:unsupported_currency", "{label}");
                    continue;
                }
            }
        }
        let outcome = parser.parse(&input);
        if let Some(expected_code) = expected.strip_prefix("error:") {
            let error = outcome.unwrap_err();
            assert_eq!(code(error), expected_code, "{label}");
            assert_eq!(
                parser.parse_unique(&input),
                Err(ResolveError::Parse(error)),
                "{label}"
            );
        } else {
            let outcome = outcome.unwrap_or_else(|error| panic!("{label}: {error}"));
            let mut actual: Vec<_> = outcome.candidates().iter().map(key).collect();
            let mut expected: Vec<_> = expected.split(';').collect();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected, "{label}");
            match outcome {
                ParseOutcome::Resolved(candidate) => {
                    assert_eq!(parser.parse_unique(&input).unwrap(), candidate, "{label}")
                }
                ParseOutcome::Ambiguous(candidates) => assert_eq!(
                    parser.parse_unique(&input),
                    Err(ResolveError::Ambiguous(candidates)),
                    "{label}"
                ),
            }
        }
    }
    assert!(count >= 60);
}
