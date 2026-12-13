#![forbid(unsafe_code)]

use numresolve::{Candidate, MAX_INPUT_BYTES, NumberKind, ParseError, Parser};
use pyo3::{
    create_exception,
    exceptions::{PyRuntimeError, PyValueError},
    prelude::*,
    types::{PyString, PyStringMethods},
};

create_exception!(_native, ParseFailure, PyValueError);

type CandidateData = (String, &'static str, Option<String>, Vec<&'static str>);

fn encode_candidate(candidate: &Candidate) -> PyResult<CandidateData> {
    let (kind, currency) = match candidate.kind() {
        NumberKind::Number => ("number", None),
        NumberKind::Percent => ("percent", None),
        NumberKind::Money(code) => ("money", Some(code.to_string())),
        _ => return Err(PyRuntimeError::new_err("unsupported numeric kind")),
    };
    Ok((
        candidate.value().to_string(),
        kind,
        currency,
        candidate
            .locales()
            .iter()
            .map(|locale| locale.as_str())
            .collect(),
    ))
}

fn encode_error(error: ParseError) -> PyErr {
    let code = match error {
        ParseError::EmptyInput => "empty_input",
        ParseError::InvalidSyntax => "invalid_syntax",
        ParseError::MixedDigitSystems => "mixed_digit_systems",
        ParseError::UnsupportedDigitSystem => "unsupported_digit_system",
        ParseError::CurrencyConflict => "currency_conflict",
        ParseError::LimitExceeded => "limit_exceeded",
        _ => "unknown",
    };
    ParseFailure::new_err((code, error.to_string()))
}

#[pyfunction]
#[pyo3(signature = (text, *, locale=None, currency=None))]
fn parse_candidates(
    text: &Bound<'_, PyString>,
    locale: Option<&str>,
    currency: Option<&str>,
) -> PyResult<Vec<CandidateData>> {
    let mut parser = Parser::new();
    if let Some(locale) = locale {
        parser =
            parser.with_locale(locale.parse().map_err(|_| {
                ParseFailure::new_err(("unsupported_locale", "unsupported locale"))
            })?);
    }
    if let Some(currency) = currency {
        parser = parser.with_currency(currency.parse().map_err(|_| {
            ParseFailure::new_err(("unsupported_currency", "unsupported currency"))
        })?);
    }
    // A Unicode character needs at least one UTF-8 byte. Bound conversion work
    // before allocating the UTF-8 representation of a Python string.
    if text.len()? > MAX_INPUT_BYTES {
        return Err(encode_error(ParseError::LimitExceeded));
    }
    let outcome = parser.parse(text.to_str()?).map_err(encode_error)?;
    outcome.candidates().iter().map(encode_candidate).collect()
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("ParseFailure", module.py().get_type::<ParseFailure>())?;
    module.add_function(wrap_pyfunction!(parse_candidates, module)?)?;
    Ok(())
}
