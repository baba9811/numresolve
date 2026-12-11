use crate::{error::ParseError, limits, locale::Digits};

pub(crate) fn trim(input: &str) -> &str {
    input.trim_matches([' ', '\u{00a0}', '\u{202f}'])
}

fn digit(c: char) -> Option<(Digits, char)> {
    let (system, base) = match c {
        '0'..='9' => (Digits::Latin, '0'),
        '０'..='９' => (Digits::Fullwidth, '０'),
        '٠'..='٩' => (Digits::Arabic, '٠'),
        '०'..='९' => (Digits::Devanagari, '०'),
        _ => return None,
    };
    let ascii = b'0' + (c as u32 - base as u32) as u8;
    Some((system, char::from(ascii)))
}

pub(crate) fn normalize(input: &str) -> Result<(String, Digits), ParseError> {
    if input.len() > limits::MAX_INPUT_BYTES {
        return Err(ParseError::LimitExceeded);
    }
    let input = trim(input);
    if input.is_empty() {
        return Err(ParseError::EmptyInput);
    }
    let mut normalized = String::with_capacity(input.len());
    let mut digits = None;
    let mut count = 0;
    for c in input.chars() {
        if let Some((system, ascii)) = digit(c) {
            count += 1;
            if count > limits::MAX_INPUT_DIGITS {
                return Err(ParseError::LimitExceeded);
            }
            if digits.is_some_and(|previous| previous != system) {
                return Err(ParseError::MixedDigitSystems);
            }
            digits = Some(system);
            normalized.push(ascii);
        } else {
            normalized.push(match c {
                '．' => '.',
                '，' => ',',
                '＋' => '+',
                '－' | '−' => '-',
                '％' => '%',
                '（' => '(',
                '）' => ')',
                '＄' => '$',
                c if c.is_control() => return Err(ParseError::InvalidSyntax),
                c => c,
            });
        }
    }
    Ok((normalized, digits.unwrap_or(Digits::Latin)))
}

pub(crate) fn take_sign(input: &str) -> (Option<bool>, &str) {
    // CLDR includes an Arabic Letter Mark immediately before a sign.
    let input = input
        .strip_prefix('\u{061c}')
        .filter(|rest| rest.starts_with(['+', '-']))
        .unwrap_or(input);
    let (sign, rest) = if let Some(rest) = input.strip_prefix('-') {
        (Some(true), rest)
    } else if let Some(rest) = input.strip_prefix('+') {
        (Some(false), rest)
    } else {
        (None, input)
    };
    (sign, trim(rest))
}
