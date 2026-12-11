mod data;

use crate::{error::ParseError, syntax::trim};
use std::{fmt, str::FromStr};

/// A validated currency code from the pinned CLDR tender-currency table.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CurrencyCode([u8; 3]);

impl CurrencyCode {
    /// The three uppercase ASCII letters of the code.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("currency codes are validated ASCII")
    }
}

impl fmt::Display for CurrencyCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A currency code is absent from the supported table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedCurrency;

impl fmt::Display for UnsupportedCurrency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unsupported currency code")
    }
}

impl std::error::Error for UnsupportedCurrency {}

impl FromStr for CurrencyCode {
    type Err = UnsupportedCurrency;
    fn from_str(code: &str) -> Result<Self, Self::Err> {
        if data::CODES.binary_search(&code).is_err() {
            return Err(UnsupportedCurrency);
        }
        Ok(Self(
            code.as_bytes()
                .try_into()
                .map_err(|_| UnsupportedCurrency)?,
        ))
    }
}

fn match_marker(input: &str, prefix: bool) -> Option<(&str, Vec<CurrencyCode>)> {
    let boundary = if prefix {
        input.as_bytes().first()
    } else {
        input.as_bytes().last()
    }?;
    // Generated markers cannot start or end in a digit.
    if boundary.is_ascii_digit() {
        return None;
    }
    let slice = |marker: &str| {
        if prefix {
            input.strip_prefix(marker)
        } else {
            input.strip_suffix(marker)
        }
    };
    let code = if prefix {
        input.get(..3)
    } else {
        input.get(input.len().saturating_sub(3)..)
    };
    let explicit = code.and_then(|code| {
        code.parse::<CurrencyCode>()
            .ok()
            .map(|parsed| (code, parsed))
    });
    let symbol = data::SYMBOLS
        .iter()
        .find_map(|(symbol, codes)| slice(symbol).map(|rest| (*symbol, rest, *codes)));
    if let Some((code, parsed)) = explicit {
        if symbol.is_none_or(|(symbol, _, _)| code.len() >= symbol.len()) {
            return slice(code).map(|rest| (trim(rest), vec![parsed]));
        }
    }
    symbol.map(|(_, rest, codes)| {
        (
            trim(rest),
            codes
                .iter()
                .map(|code| code.parse().expect("generated currency code"))
                .collect(),
        )
    })
}

pub(crate) struct CurrencyMatch<'a> {
    pub body: &'a str,
    pub codes: Vec<CurrencyCode>,
    pub prefix: bool,
}

pub(crate) fn resolve(
    input: &str,
    expected: Option<CurrencyCode>,
) -> Result<CurrencyMatch<'_>, ParseError> {
    let prefix = match_marker(input, true);
    let suffix = match_marker(prefix.as_ref().map_or(input, |(rest, _)| rest), false);
    let (body, mut codes, is_prefix) = match (prefix, suffix) {
        (Some(_), Some(_)) => return Err(ParseError::CurrencyConflict),
        (Some((body, codes)), None) => (body, codes, true),
        (None, Some((body, codes))) => (body, codes, false),
        (None, None) => (input, Vec::new(), false),
    };
    if let Some(expected) = expected {
        if !codes.is_empty() {
            codes.retain(|code| *code == expected);
            if codes.is_empty() {
                return Err(ParseError::CurrencyConflict);
            }
        }
    }
    Ok(CurrencyMatch {
        body,
        codes,
        prefix: is_prefix,
    })
}
