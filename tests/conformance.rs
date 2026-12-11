use numresolve::{Locale, NumberKind, ParseOutcome, Parser};

#[test]
fn independent_intl_formatter_corpus_round_trips() {
    let mut failures = Vec::new();
    let mut count = 0;
    for line in include_str!("fixtures/intl-conformance.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let locale = fields[0].parse::<Locale>().unwrap();
        let kind = match fields[1] {
            "number" => NumberKind::Number,
            "percent" => NumberKind::Percent,
            code => NumberKind::Money(code.parse().unwrap()),
        };
        let expected = fields[2];
        let input = fields[3];
        count += 1;
        let result = Parser::new().with_locale(locale).parse(input);
        if !matches!(&result, Ok(ParseOutcome::Resolved(c)) if c.value().as_str() == expected && c.kind() == kind)
        {
            failures.push(format!(
                "{locale} {input:?}: expected {expected} {kind:?}, got {result:?}"
            ));
            continue;
        }
        let automatic = Parser::new().parse(input);
        let matches = |c: &numresolve::Candidate| {
            c.value().as_str() == expected && c.kind() == kind && c.locales().contains(&locale)
        };
        let preserved = match automatic {
            Ok(ParseOutcome::Resolved(c)) => matches(&c),
            Ok(ParseOutcome::Ambiguous(candidates)) => candidates.iter().any(matches),
            Err(_) => false,
        };
        if !preserved {
            failures.push(format!(
                "{locale} {input:?}: automatic mode lost a valid interpretation"
            ));
        }
    }
    assert!(count >= 2500);
    assert!(
        failures.is_empty(),
        "{} of {count} cases failed:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn directional_marks_are_not_a_general_normalization_rule() {
    let western = Parser::new().with_locale(Locale::EnUs);
    for input in ["\u{061c}-123", "\u{200e}-123", "123٪", "\u{200f}123 USD"] {
        assert!(western.parse(input).is_err(), "{input:?}");
    }
    let arabic = Parser::new().with_locale(Locale::ArEg);
    for input in [
        "1\u{200e}23",
        "١\u{061c}٢",
        "1\u{200f}23",
        "\u{200f}123",
        "\u{061c}123",
        "\u{200e}123",
        "123\u{200e}",
        "1\u{202e}23",
        "1\u{2066}23",
        "\u{061c}-123",
        "\u{200e}-١٢٣",
        "\u{200f}123%",
        "\u{200f}USD 123",
        "١٢٣\u{200e}%\u{200e}",
        "123٪\u{061c}",
    ] {
        assert!(arabic.parse(input).is_err(), "{input:?}");
    }
}

#[test]
fn indian_accounting_grouping_is_currency_specific() {
    let parser = Parser::new().with_locale(Locale::EnIn);
    for input in ["USD 1,234,567.25", "(USD 1,234,567.25)", "USD 12,34,567.25"] {
        let ParseOutcome::Resolved(c) = parser.parse(input).unwrap() else {
            panic!("{input}")
        };
        let expected = if input.starts_with('(') {
            "-1234567.25"
        } else {
            "1234567.25"
        };
        assert_eq!(c.value().as_str(), expected);
        assert_eq!(c.kind(), NumberKind::Money("USD".parse().unwrap()));
    }
    for input in ["1,234,567.25", "1,234,567.25%", "USD 1,23,456,789.25"] {
        assert!(parser.parse(input).is_err(), "{input}");
    }
}

#[test]
fn arabic_directional_affixes_restrict_automatic_locale_provenance() {
    let parser = Parser::new();
    for (input, expected, kind) in [
        ("\u{200e}-1,234", "-1234", NumberKind::Number),
        ("\u{200e}+1,234", "1234", NumberKind::Number),
        ("12.5\u{200e}%\u{200e}", "0.125", NumberKind::Percent),
        (
            "\u{200f}1,234 USD",
            "1234",
            NumberKind::Money("USD".parse().unwrap()),
        ),
        (
            "(\u{061c}1,234 USD)",
            "-1234",
            NumberKind::Money("USD".parse().unwrap()),
        ),
        ("\u{061c}-١٬٢٣٤", "-1234", NumberKind::Number),
        ("١٢٫٥٪", "0.125", NumberKind::Percent),
    ] {
        let ParseOutcome::Resolved(c) = parser.parse(input).unwrap() else {
            panic!("{input:?}")
        };
        assert_eq!(c.value().as_str(), expected);
        assert_eq!(c.kind(), kind);
        assert_eq!(c.locales(), &[Locale::ArEg]);
    }
}
