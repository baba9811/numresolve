#![forbid(unsafe_code)]

use js_sys::Array;
use numresolve::{Candidate, NumberKind, ParseError, Parser};
use wasm_bindgen::prelude::*;

fn failure(code: &str, message: &str) -> JsValue {
    let data = Array::new();
    data.push(&JsValue::from_str(code));
    data.push(&JsValue::from_str(message));
    data.into()
}

fn encode_candidate(candidate: &Candidate) -> Result<JsValue, JsValue> {
    let (kind, currency) = match candidate.kind() {
        NumberKind::Number => ("number", JsValue::NULL),
        NumberKind::Percent => ("percent", JsValue::NULL),
        NumberKind::Money(code) => ("money", JsValue::from_str(&code.to_string())),
        _ => return Err(failure("unknown", "unsupported numeric kind")),
    };
    let locales = Array::new();
    for locale in candidate.locales() {
        locales.push(&JsValue::from_str(locale.as_str()));
    }
    let data = Array::new();
    data.push(&JsValue::from_str(candidate.value().as_str()));
    data.push(&JsValue::from_str(kind));
    data.push(&currency);
    data.push(&locales.into());
    Ok(data.into())
}

fn encode_error(error: ParseError) -> JsValue {
    let code = match error {
        ParseError::EmptyInput => "empty_input",
        ParseError::InvalidSyntax => "invalid_syntax",
        ParseError::MixedDigitSystems => "mixed_digit_systems",
        ParseError::UnsupportedDigitSystem => "unsupported_digit_system",
        ParseError::CurrencyConflict => "currency_conflict",
        ParseError::LimitExceeded => "limit_exceeded",
        _ => "unknown",
    };
    failure(code, &error.to_string())
}

#[wasm_bindgen]
pub fn max_input_bytes() -> usize {
    numresolve::MAX_INPUT_BYTES
}

#[wasm_bindgen]
pub fn parse_candidates(
    text: &str,
    locale: Option<String>,
    currency: Option<String>,
) -> Result<Array, JsValue> {
    let mut parser = Parser::new();
    if let Some(locale) = locale {
        parser = parser.with_locale(
            locale
                .parse()
                .map_err(|_| failure("unsupported_locale", "unsupported locale"))?,
        );
    }
    if let Some(currency) = currency {
        parser = parser.with_currency(
            currency
                .parse()
                .map_err(|_| failure("unsupported_currency", "unsupported currency"))?,
        );
    }
    let outcome = parser.parse(text).map_err(encode_error)?;
    let data = Array::new();
    for candidate in outcome.candidates() {
        data.push(&encode_candidate(candidate)?);
    }
    Ok(data)
}
