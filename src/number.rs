use crate::{error::ParseError, limits, locale::Profile};
use bigdecimal::BigDecimal;
use std::{fmt, str::FromStr};

/// A canonical exact decimal value, with insignificant trailing zeros removed.
///
/// The textual representation is platform-independent and never uses an exponent.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Decimal(String);

impl Decimal {
    pub(crate) fn from_exact(value: BigDecimal) -> Result<Self, ParseError> {
        let plain = value.normalized().to_plain_string();
        if plain.bytes().filter(u8::is_ascii_digit).count() > limits::MAX_OUTPUT_DIGITS {
            return Err(ParseError::LimitExceeded);
        }
        Ok(Self(plain))
    }

    /// The canonical decimal representation, without precision loss.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn ascii_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn integer_part(input: &str, profile: Profile) -> Result<String, ParseError> {
    if !input.contains(profile.group) {
        return if ascii_digits(input) {
            Ok(input.to_owned())
        } else {
            Err(ParseError::InvalidSyntax)
        };
    }
    let mut groups = input.rsplit(profile.group).peekable();
    let first = groups.next().ok_or(ParseError::InvalidSyntax)?;
    if !ascii_digits(first) || first.len() != profile.primary {
        return Err(ParseError::InvalidSyntax);
    }
    while let Some(group) = groups.next() {
        let valid_length = if groups.peek().is_some() {
            group.len() == profile.secondary
        } else {
            group.len() <= profile.secondary
        };
        if !ascii_digits(group) || !valid_length {
            return Err(ParseError::InvalidSyntax);
        }
    }
    Ok(input.replace(profile.group, ""))
}

pub(crate) fn parse_decimal(
    input: &str,
    profile: Profile,
    allow_exponent: bool,
) -> Result<BigDecimal, ParseError> {
    let mut pieces = input.split(['e', 'E']);
    let mantissa = pieces.next().ok_or(ParseError::InvalidSyntax)?;
    let exponent = pieces.next();
    if exponent.is_some() && (!allow_exponent || pieces.next().is_some()) {
        return Err(ParseError::InvalidSyntax);
    }

    let mut normalized = if let Some((whole, fraction)) = mantissa.split_once(profile.decimal) {
        if !ascii_digits(fraction) {
            return Err(ParseError::InvalidSyntax);
        }
        let whole = if whole.is_empty() {
            "0".to_owned()
        } else {
            integer_part(whole, profile)?
        };
        format!("{whole}.{fraction}")
    } else {
        integer_part(mantissa, profile)?
    };
    if let Some(raw) = exponent {
        let digits = raw.strip_prefix(['+', '-']).unwrap_or(raw);
        if !ascii_digits(digits) {
            return Err(ParseError::InvalidSyntax);
        }
        let exponent = raw.parse::<i32>().map_err(|_| ParseError::LimitExceeded)?;
        if exponent.unsigned_abs() > limits::MAX_EXPONENT {
            return Err(ParseError::LimitExceeded);
        }
        normalized.push('e');
        normalized.push_str(&exponent.to_string());
    }
    BigDecimal::from_str(&normalized).map_err(|_| ParseError::InvalidSyntax)
}
