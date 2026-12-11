use numresolve::{CurrencyCode, Locale, NumberKind, ParseError, Parser, ResolveError};

#[test]
fn unique_resolution_preserves_exact_value_and_kind() {
    let p = Parser::new().with_locale(Locale::KoKr);
    let c = p.parse_unique("1억 2,500만 원").unwrap();
    assert_eq!(c.value().as_str(), "125000000");
    assert_eq!(c.kind(), NumberKind::Money("KRW".parse().unwrap()));
    assert_eq!(c.locales(), &[Locale::KoKr]);
}

#[test]
fn unique_resolution_returns_all_ambiguous_interpretations() {
    let p = Parser::new();
    let all = p.parse("1,234").unwrap();
    let err = p.parse_unique("1,234").unwrap_err();
    let ResolveError::Ambiguous(candidates) = err else {
        panic!("expected ambiguity");
    };
    assert_eq!(candidates, all.candidates());
    assert_eq!(candidates.len(), 2);
    assert!(candidates.iter().any(|c| c.value().as_str() == "1234"));
    assert!(candidates.iter().any(|c| c.value().as_str() == "1.234"));
}

#[test]
fn unique_resolution_distinguishes_parse_errors_and_currency_ambiguity() {
    let p = Parser::new().with_locale(Locale::EnUs);
    let err = p.parse_unique("NaN").unwrap_err();
    assert_eq!(err, ResolveError::Parse(ParseError::InvalidSyntax));
    assert!(std::error::Error::source(&err).is_some());
    assert!(!err.to_string().is_empty());
    let err = p.parse_unique("$100").unwrap_err();
    assert!(std::error::Error::source(&err).is_none());
    assert!(matches!(&err, ResolveError::Ambiguous(c) if c.len() > 1));
    assert!(!err.to_string().is_empty());
    let usd: CurrencyCode = "USD".parse().unwrap();
    let value = p.with_currency(usd).parse_unique("$100").unwrap();
    assert_eq!(value.kind(), NumberKind::Money(usd));
    assert_eq!(
        p.with_currency(usd).parse_unique("100").unwrap().kind(),
        NumberKind::Number
    );
    assert_eq!(p.parse("100").unwrap().candidates().len(), 1);
}

#[test]
fn global_cldr_currency_aliases_preserve_ambiguity() {
    let parser = Parser::new().with_locale(Locale::EnUs);
    let outcome = parser.parse("£100").unwrap();
    let actual: Vec<_> = outcome.candidates().iter().map(|c| c.kind()).collect();
    for code in ["EGP", "FKP", "GBP", "GIP", "SHP", "SSP", "SYP"] {
        assert!(
            actual.contains(&NumberKind::Money(code.parse().unwrap())),
            "{code}"
        );
    }
    let egp: CurrencyCode = "EGP".parse().unwrap();
    let c = parser.with_currency(egp).parse_unique("£100").unwrap();
    assert_eq!(c.kind(), NumberKind::Money(egp));

    for (symbol, code) in [
        ("฿", "THB"),
        ("₽", "RUB"),
        ("₺", "TRY"),
        ("₫", "VND"),
        ("₦", "NGN"),
        ("₪", "ILS"),
        ("₴", "UAH"),
        ("₮", "MNT"),
        ("₸", "KZT"),
        ("₡", "CRC"),
        ("₲", "PYG"),
        ("₵", "GHS"),
        ("₼", "AZN"),
        ("₾", "GEL"),
        ("৳", "BDT"),
        ("₭", "LAK"),
    ] {
        let c = parser.parse_unique(&format!("{symbol}12.5")).unwrap();
        assert_eq!(c.kind(), NumberKind::Money(code.parse().unwrap()));
        assert_eq!(c.value().as_str(), "12.5");
    }
    for (symbol, codes) in [
        ("₱", &["CUP", "PHP"][..]),
        ("₨", &["LKR", "MUR", "NPR", "PKR"][..]),
    ] {
        let actual = parser.parse(&format!("{symbol}12.5")).unwrap();
        assert_eq!(actual.candidates().len(), codes.len());
        for code in codes {
            assert!(
                actual
                    .candidates()
                    .iter()
                    .any(|c| c.kind() == NumberKind::Money(code.parse().unwrap()))
            );
        }
    }
}

#[test]
fn longest_currency_markers_take_precedence_at_both_boundaries() {
    let parser = Parser::new().with_locale(Locale::EnUs);
    for (marker, code) in [
        ("US$", "USD"),
        ("$US", "USD"),
        ("CA$", "CAD"),
        ("CN¥", "CNY"),
        ("JP¥", "JPY"),
        ("R$", "BRL"),
        ("E£", "EGP"),
        ("£E", "EGP"),
    ] {
        for input in [format!("{marker}123.45"), format!("123.45{marker}")] {
            let parsed = parser.parse_unique(&input).unwrap();
            assert_eq!(parsed.value().as_str(), "123.45");
            assert_eq!(parsed.kind(), NumberKind::Money(code.parse().unwrap()));
        }
    }
    assert!(parser.parse_unique("$123.45").is_err());
    assert_eq!(
        parser.parse_unique("123.45").unwrap().kind(),
        NumberKind::Number
    );
}
