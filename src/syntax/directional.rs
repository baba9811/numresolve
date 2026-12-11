use crate::{error::ParseError, locale::Digits};
use std::borrow::Cow;

const ALM: char = '\u{061c}';
const LRM: char = '\u{200e}';
const RLM: char = '\u{200f}';

pub(crate) struct Prepared<'a> {
    pub text: Cow<'a, str>,
    pub arabic_locale: bool,
    pub suffix_currency: bool,
}

fn has_directional_affix(input: &str) -> bool {
    input.contains([ALM, LRM, RLM, '٪'])
}

fn signed_prefix(input: &str, mark: char) -> Option<(char, &str)> {
    let rest = input.strip_prefix(mark)?;
    let sign = rest.chars().next()?;
    if matches!(sign, '+' | '-') {
        Some((sign, &rest[1..]))
    } else {
        None
    }
}

// Only recognize CLDR affixes at the boundary of a complete value. Arbitrary
// bidi controls must never disappear from the interior of a numeric token.
pub(crate) fn prepare(input: &str, digits: Digits) -> Result<Prepared<'_>, ParseError> {
    if !has_directional_affix(input) {
        return Ok(Prepared {
            text: Cow::Borrowed(input),
            arabic_locale: false,
            suffix_currency: false,
        });
    }

    let mut body = input;
    let mut sign = None;
    let mut accounting = false;
    let mut suffix_currency = false;
    let mut percent = false;

    match digits {
        Digits::Arabic => {
            if let Some((parsed_sign, rest)) = signed_prefix(body, ALM) {
                sign = Some(parsed_sign);
                body = rest;
            }
            if let Some(rest) = body.strip_prefix(RLM) {
                suffix_currency = true;
                body = rest;
            }
            if let Some(rest) = body
                .strip_suffix("٪\u{061c}")
                .or_else(|| body.strip_suffix('٪'))
            {
                percent = true;
                body = rest;
            }
        }
        Digits::Latin => {
            if let Some(rest) = body.strip_prefix(RLM) {
                suffix_currency = true;
                body = rest;
            } else if let Some(rest) = body.strip_prefix("(\u{061c}") {
                accounting = true;
                suffix_currency = true;
                body = rest.strip_suffix(')').ok_or(ParseError::InvalidSyntax)?;
            } else if let Some(rest) = body.strip_prefix(ALM) {
                if !rest.starts_with(|c: char| c.is_ascii_digit()) {
                    return Err(ParseError::InvalidSyntax);
                }
                suffix_currency = true;
                body = rest;
            }
            if let Some((parsed_sign, rest)) = signed_prefix(body, LRM) {
                if accounting {
                    return Err(ParseError::InvalidSyntax);
                }
                sign = Some(parsed_sign);
                body = rest;
            }
            if let Some(rest) = body.strip_suffix("\u{200e}%\u{200e}") {
                percent = true;
                body = rest;
            }
        }
        _ => return Err(ParseError::InvalidSyntax),
    }

    if has_directional_affix(body)
        || (suffix_currency && (percent || !body.starts_with(|c: char| c.is_ascii_digit())))
    {
        return Err(ParseError::InvalidSyntax);
    }
    let mut text = String::with_capacity(input.len());
    if accounting {
        text.push('(');
    }
    if let Some(sign) = sign {
        text.push(sign);
    }
    text.push_str(body);
    if percent {
        text.push('%');
    }
    if accounting {
        text.push(')');
    }
    Ok(Prepared {
        text: Cow::Owned(text),
        arabic_locale: true,
        suffix_currency,
    })
}
