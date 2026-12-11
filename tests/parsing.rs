use numresolve::{CurrencyCode, Locale, NumberKind, ParseError, ParseOutcome, Parser};

fn unique(input: &str, locale: Locale) -> String {
    match Parser::new().with_locale(locale).parse(input).unwrap() {
        ParseOutcome::Resolved(candidate) => candidate.value().to_string(),
        other => panic!("expected a unique value for {input:?}, got {other:?}"),
    }
}

#[test]
fn locale_controls_decimal_and_grouping() {
    assert_eq!(unique("1,234", Locale::EnUs), "1234");
    assert_eq!(unique("1,234", Locale::DeDe), "1.234");
    assert_eq!(unique("1.234,56", Locale::DeDe), "1234.56");
    assert_eq!(unique("12,34,567.89", Locale::EnIn), "1234567.89");
    assert_eq!(unique("1\u{202f}234,56", Locale::FrFr), "1234.56");
    assert!(
        Parser::new()
            .with_locale(Locale::EnUs)
            .parse("1,23,4")
            .is_err()
    );
    assert!(
        Parser::new()
            .with_locale(Locale::EnIn)
            .parse("1,234,567")
            .is_err()
    );
}

#[test]
fn auto_reports_distinct_interpretations() {
    let outcome = Parser::new().parse("1,234").unwrap();
    let ParseOutcome::Ambiguous(candidates) = outcome else {
        panic!("must not guess")
    };
    let mut values: Vec<_> = candidates.iter().map(|c| c.value().to_string()).collect();
    values.sort();
    assert_eq!(values, ["1.234", "1234"]);
    assert!(candidates.iter().all(|c| !c.locales().is_empty()));
    assert!(matches!(
        Parser::new().parse("123").unwrap(),
        ParseOutcome::Resolved(_)
    ));
}

#[test]
fn exact_values_and_supported_digits() {
    assert_eq!(
        unique("9007199254740993.01", Locale::EnUs),
        "9007199254740993.01"
    );
    assert_eq!(
        unique("123456789012345678901234567890.123456789", Locale::EnUs),
        "123456789012345678901234567890.123456789"
    );
    assert_eq!(unique("1.2300", Locale::EnUs), "1.23");
    assert_eq!(unique("-0.00", Locale::EnUs), "0");
    assert_eq!(
        unique("1e-30", Locale::EnUs),
        "0.000000000000000000000000000001"
    );
    assert_eq!(unique("١٬٢٣٤٫٥٦", Locale::ArEg), "1234.56");
    assert_eq!(unique("१२,३४,५६७.८९", Locale::HiIn), "1234567.89");
    assert_eq!(unique("１２３４．５６", Locale::JaJp), "1234.56");
    assert!(Parser::new().parse("1٢3").is_err());
    assert!(Parser::new().parse("1２3").is_err());
}

#[test]
fn units_and_percent_are_exact() {
    assert_eq!(unique("1억 2,500만", Locale::KoKr), "125000000");
    assert_eq!(unique("1억 2천만", Locale::KoKr), "120000000");
    assert_eq!(unique("3.5만", Locale::KoKr), "35000");
    assert_eq!(unique("2.5万", Locale::JaJp), "25000");
    assert_eq!(unique("3.2亿", Locale::ZhCn), "320000000");
    assert_eq!(unique("1.2 lakh", Locale::EnIn), "120000");
    assert_eq!(unique("1.2M", Locale::EnUs), "1200000");
    let ParseOutcome::Resolved(c) = Parser::new()
        .with_locale(Locale::EnUs)
        .parse("12.5%")
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(c.value().to_string(), "0.125");
    assert_eq!(c.kind(), NumberKind::Percent);
    for input in ["1억 2억", "1만억", "1만 2억", "1억 2,500", "1.2K 3M"] {
        assert!(Parser::new().parse(input).is_err(), "{input}");
    }
}

#[test]
fn currency_does_not_guess_from_locale() {
    let parser = Parser::new().with_locale(Locale::EnUs);
    let ParseOutcome::Ambiguous(candidates) = parser.parse("$1.2M").unwrap() else {
        panic!("ambiguous symbol")
    };
    assert!(
        candidates
            .iter()
            .any(|c| c.kind() == NumberKind::Money("USD".parse().unwrap()))
    );
    assert!(
        candidates
            .iter()
            .any(|c| c.kind() == NumberKind::Money("CAD".parse().unwrap()))
    );
    assert!(
        candidates
            .iter()
            .all(|c| c.value().to_string() == "1200000")
    );
    let usd: CurrencyCode = "USD".parse().unwrap();
    let ParseOutcome::Resolved(c) = parser.with_currency(usd).parse("$1.2M").unwrap() else {
        panic!()
    };
    assert_eq!(c.kind(), NumberKind::Money(usd));
    assert_eq!(unique("1억 2,500만 원", Locale::KoKr), "125000000");
    assert_eq!(unique("(€1.234,56)", Locale::DeDe), "-1234.56");
    assert_eq!(unique("-€123", Locale::DeDe), "-123");
    assert_eq!(unique("₹1.2 lakh", Locale::EnIn), "120000");
    assert_eq!(unique("12,000원", Locale::KoKr), "12000");
    assert!(Parser::new().parse("USD 10 EUR").is_err());
    assert!(Parser::new().with_currency(usd).parse("EUR 1").is_err());
    assert!("ZZZ".parse::<CurrencyCode>().is_err());
}

#[test]
fn rejects_partial_and_invalid_inputs_and_bounds_resources() {
    let parser = Parser::new();
    for input in [
        "",
        "NaN",
        "Infinity",
        "10 to 20 USD",
        "12.5% USD",
        "about 5",
        "1e",
        "1e+",
        "--1",
        "(+1)",
        "1\n2",
        "1.2.3",
        "1%2",
        "1\u{200b}2",
        "1,234xyz",
        "1, 234",
    ] {
        assert!(parser.parse(input).is_err(), "{input:?}");
    }
    for input in ["1e257".to_owned(), "1".repeat(257), " ".repeat(4097)] {
        assert_eq!(parser.parse(&input), Err(ParseError::LimitExceeded));
    }
}

#[test]
fn arabic_cldr_sign_and_percent_markers() {
    assert_eq!(unique("\u{061c}-١٬٢٣٤٫٥٦", Locale::ArEg), "-1234.56");
    let ParseOutcome::Resolved(candidate) = Parser::new()
        .with_locale(Locale::ArEg)
        .parse("١٢٫٥٪\u{061c}")
        .unwrap()
    else {
        panic!("expected an exact percentage")
    };
    assert_eq!(candidate.value().as_str(), "0.125");
    assert_eq!(candidate.kind(), NumberKind::Percent);
    for input in ["١\u{061c}٢", "\u{061c}١", "١\u{202e}٢"] {
        assert!(Parser::new().parse(input).is_err());
    }
}

#[test]
fn explicit_options_do_not_change_a_bare_number_into_money() {
    let usd = "USD".parse().unwrap();
    let p = Parser::new().with_locale(Locale::EnUs).with_currency(usd);
    let ParseOutcome::Resolved(c) = p.parse("10").unwrap() else {
        panic!()
    };
    assert_eq!(c.kind(), NumberKind::Number);
    for input in [
        "USD USD 10",
        "USD 10 USD",
        "$10 EUR",
        "$-+10",
        "USD (10)",
        "(USD -10)",
    ] {
        assert!(p.parse(input).is_err(), "{input}");
    }
}

#[test]
fn exact_large_and_small_unit_boundaries() {
    assert_eq!(unique("1조 2억 3만", Locale::KoKr), "1000200030000");
    assert_eq!(unique("2천3백4십", Locale::KoKr), "2340");
    assert_eq!(unique("1億2,500万", Locale::JaJp), "125000000");
    assert_eq!(unique("1億2,500萬", Locale::ZhTw), "125000000");
    assert_eq!(unique("1.2 crore", Locale::EnIn), "12000000");
    assert_eq!(unique("1,2 Mio.", Locale::DeDe), "1200000");
    assert_eq!(unique("1,2 mi", Locale::PtBr), "1200000");
    assert_eq!(unique("1.25%", Locale::EnUs), "0.0125");
    for input in [
        "1억 10000만",
        "1.5억 1만",
        "1억 2.5만",
        "1e2만",
        "1만 1만",
        "1천1천",
    ] {
        assert!(
            Parser::new()
                .with_locale(Locale::KoKr)
                .parse(input)
                .is_err(),
            "{input}"
        );
    }
}

#[test]
fn locale_and_currency_configuration_are_validated() {
    assert_eq!("en-us".parse::<Locale>().unwrap(), Locale::EnUs);
    assert!("en".parse::<Locale>().is_err());
    for locale in Locale::ALL {
        assert_eq!(locale.as_str().parse::<Locale>().unwrap(), locale);
    }
    assert_eq!("JPY".parse::<CurrencyCode>().unwrap().as_str(), "JPY");
    assert!("usd".parse::<CurrencyCode>().is_err());
    assert_eq!(
        Parser::new().with_locale(Locale::EnUs).parse("١٢٣"),
        Err(ParseError::UnsupportedDigitSystem)
    );
    assert_eq!(
        Parser::new().parse("1２"),
        Err(ParseError::MixedDigitSystems)
    );
}

#[test]
fn automatic_currency_and_number_ambiguity_form_distinct_candidates() {
    let ParseOutcome::Ambiguous(candidates) = Parser::new().parse("$1,234").unwrap() else {
        panic!()
    };
    let usd = NumberKind::Money("USD".parse().unwrap());
    let cad = NumberKind::Money("CAD".parse().unwrap());
    for (kind, value) in [(usd, "1234"), (usd, "1.234"), (cad, "1234"), (cad, "1.234")] {
        assert!(
            candidates
                .iter()
                .any(|c| c.kind() == kind && c.value().as_str() == value)
        );
    }
}

#[test]
fn limits_are_checked_before_expanding_exponents() {
    assert_eq!(
        unique("1e256", Locale::EnUs),
        format!("1{}", "0".repeat(256))
    );
    assert_eq!(
        unique("1e-256", Locale::EnUs),
        format!("0.{}1", "0".repeat(255))
    );
    assert_eq!(
        Parser::new().parse("1e99999999999999999999999"),
        Err(ParseError::LimitExceeded)
    );
    assert_eq!(
        Parser::new().parse("1e-257"),
        Err(ParseError::LimitExceeded)
    );
}

#[test]
fn locale_profiles_cover_all_documented_locales() {
    for (locale, input, expected) in [
        (Locale::EnUs, "1,234.56", "1234.56"),
        (Locale::EnGb, "1,234.56", "1234.56"),
        (Locale::DeDe, "1.234,56", "1234.56"),
        (Locale::FrFr, "1\u{202f}234,56", "1234.56"),
        (Locale::KoKr, "1,234.56", "1234.56"),
        (Locale::JaJp, "1,234.56", "1234.56"),
        (Locale::ZhCn, "1,234.56", "1234.56"),
        (Locale::ZhTw, "1,234.56", "1234.56"),
        (Locale::EnIn, "1,23,456.78", "123456.78"),
        (Locale::HiIn, "१,२३,४५६.७८", "123456.78"),
        (Locale::ArEg, "١٬٢٣٤٫٥٦", "1234.56"),
        (Locale::PtBr, "1.234,56", "1234.56"),
    ] {
        assert_eq!(unique(input, locale), expected, "{locale}");
        assert_eq!(locale.to_string(), locale.as_str());
    }
    assert_eq!(unique("1234.56", Locale::ArEg), "1234.56");
    assert!(
        Parser::new()
            .with_locale(Locale::FrFr)
            .parse("1 234,56")
            .is_err()
    );
}

#[test]
fn currency_aliases_and_signs_preserve_the_explicit_code() {
    let parser = Parser::new().with_locale(Locale::EnUs);
    for (input, currency, amount) in [
        ("USD 123", "USD", "123"),
        ("123 USD", "USD", "123"),
        ("US$123", "USD", "123"),
        ("CA$123", "CAD", "123"),
        ("+US$123", "USD", "123"),
        ("US$-123", "USD", "-123"),
        ("(US$123)", "USD", "-123"),
        ("−123 EUR", "EUR", "-123"),
        ("  €  .5  ", "EUR", "0.5"),
        ("R$123", "BRL", "123"),
    ] {
        let ParseOutcome::Resolved(c) = parser.parse(input).unwrap() else {
            panic!("{input}")
        };
        let NumberKind::Money(code) = c.kind() else {
            panic!("expected currency")
        };
        assert_eq!(code.to_string(), currency);
        assert_eq!(c.value().as_str(), amount);
    }
    let yen = "JPY".parse().unwrap();
    let yuan = "CNY".parse().unwrap();
    assert!(matches!(
        parser.parse("¥123").unwrap(),
        ParseOutcome::Ambiguous(_)
    ));
    for code in [yen, yuan] {
        let ParseOutcome::Resolved(c) = parser.with_currency(code).parse("¥123").unwrap() else {
            panic!()
        };
        assert_eq!(c.kind(), NumberKind::Money(code));
    }
}

#[test]
fn malformed_mantissas_are_not_classified_as_numeric_overflow() {
    assert_eq!(
        Parser::new().parse("fooE9999999999999"),
        Err(ParseError::InvalidSyntax)
    );
}

#[test]
fn failures_expose_distinct_diagnostic_categories() {
    let p = Parser::new().with_locale(Locale::EnUs);
    for (input, expected) in [
        ("   ", ParseError::EmptyInput),
        ("1.", ParseError::InvalidSyntax),
        ("1٢", ParseError::MixedDigitSystems),
        ("१२३", ParseError::UnsupportedDigitSystem),
        ("USD 1 EUR", ParseError::CurrencyConflict),
        ("1e257", ParseError::LimitExceeded),
    ] {
        let error = p.parse(input).unwrap_err();
        assert_eq!(error, expected, "{input}");
        assert!(!error.to_string().is_empty());
    }
    assert!(
        !"xx-XX"
            .parse::<Locale>()
            .unwrap_err()
            .to_string()
            .is_empty()
    );
    assert!(
        !"ZZZ"
            .parse::<CurrencyCode>()
            .unwrap_err()
            .to_string()
            .is_empty()
    );
}
