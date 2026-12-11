use crate::{
    error::ParseError,
    locale::{Locale, Profile},
    number::parse_decimal,
    syntax::trim,
};
use bigdecimal::BigDecimal;

fn scale(exp: u32) -> BigDecimal {
    BigDecimal::from(10_u64.pow(exp))
}

fn compact_units(locale: Locale) -> &'static [(&'static str, u32)] {
    match locale {
        Locale::EnUs => &[("K", 3), ("M", 6), ("B", 9), ("T", 12)],
        Locale::EnGb => &[
            ("bn", 9),
            ("tn", 12),
            ("k", 3),
            ("m", 6),
            ("K", 3),
            ("M", 6),
            ("B", 9),
            ("T", 12),
        ],
        Locale::DeDe => &[("Mio.", 6), ("Mrd.", 9), ("Bio.", 12)],
        Locale::FrFr => &[("Md", 9), ("Bn", 12), ("k", 3), ("M", 6)],
        Locale::EnIn => &[("crore", 7), ("lakh", 5), ("Cr", 7), ("K", 3), ("L", 5)],
        Locale::HiIn => &[
            ("करोड़", 7),
            ("हज़ार", 3),
            ("लाख", 5),
            ("crore", 7),
            ("lakh", 5),
        ],
        Locale::ArEg => &[("تريليون", 12), ("مليار", 9), ("مليون", 6), ("ألف", 3)],
        Locale::PtBr => &[("mil", 3), ("tri", 12), ("bi", 9), ("mi", 6)],
        Locale::KoKr | Locale::JaJp | Locale::ZhCn | Locale::ZhTw => &[],
    }
}

type UnitTable = &'static [(char, u32)];

fn east_asian_units(locale: Locale) -> (UnitTable, UnitTable) {
    match locale {
        Locale::KoKr => (
            &[('만', 4), ('억', 8), ('조', 12)],
            &[('십', 1), ('백', 2), ('천', 3)],
        ),
        Locale::JaJp => (
            &[('万', 4), ('億', 8), ('兆', 12)],
            &[('十', 1), ('百', 2), ('千', 3)],
        ),
        Locale::ZhCn => (&[('万', 4), ('亿', 8)], &[('十', 1), ('百', 2), ('千', 3)]),
        Locale::ZhTw => (
            &[('萬', 4), ('億', 8), ('兆', 12)],
            &[('十', 1), ('百', 2), ('千', 3)],
        ),
        _ => (&[], &[]),
    }
}

// Descending additive terms prevent repeated or overlapping magnitude groups.
fn parse_terms(
    input: &str,
    units: &[(char, u32)],
    coefficient: impl Fn(&str) -> Result<BigDecimal, ParseError>,
) -> Result<Option<BigDecimal>, ParseError> {
    let mut total = BigDecimal::from(0);
    let mut start = 0;
    let mut previous: Option<(u32, bool)> = None;
    for (index, ch) in input.char_indices() {
        let Some((_, exp)) = units.iter().find(|(unit, _)| *unit == ch) else {
            continue;
        };
        let value = coefficient(trim(&input[start..index]))?;
        if let Some((prev_exp, prev_integer)) = previous {
            if prev_exp <= *exp
                || !prev_integer
                || !value.is_integer()
                || value >= scale(prev_exp - exp)
            {
                return Err(ParseError::InvalidSyntax);
            }
        }
        let is_integer = value.is_integer();
        total += value * scale(*exp);
        previous = Some((*exp, is_integer));
        start = index + ch.len_utf8();
    }
    if previous.is_none() {
        return Ok(None);
    }
    if !trim(&input[start..]).is_empty() {
        return Err(ParseError::InvalidSyntax);
    }
    Ok(Some(total))
}

pub(crate) fn parse_value(input: &str, profile: Profile) -> Result<BigDecimal, ParseError> {
    let (large, small) = east_asian_units(profile.locale);
    let small_number = |text: &str| {
        if let Some(value) = parse_terms(text, small, |part| parse_decimal(part, profile, false))? {
            Ok(value)
        } else {
            parse_decimal(text, profile, false)
        }
    };
    if let Some(value) = parse_terms(input, large, small_number)? {
        return Ok(value);
    }
    if let Some(value) = parse_terms(input, small, |part| parse_decimal(part, profile, false))? {
        return Ok(value);
    }

    if let Some((body, exp)) = compact_units(profile.locale)
        .iter()
        .filter_map(|(unit, exp)| {
            input
                .strip_suffix(unit)
                .map(|body| (trim(body), *exp, unit.len()))
        })
        .max_by_key(|(_, _, length)| *length)
        .map(|(body, exp, _)| (body, exp))
    {
        return Ok(parse_decimal(body, profile, false)? * scale(exp));
    }
    parse_decimal(input, profile, true)
}
