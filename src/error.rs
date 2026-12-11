use std::fmt;

/// Why an input could not be parsed under the selected policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ParseError {
    /// No non-whitespace input was supplied.
    EmptyInput,
    /// The entire input does not match a supported numeric grammar.
    InvalidSyntax,
    /// More than one digit system was used in a single input.
    MixedDigitSystems,
    /// No selected locale supports the input's digit system.
    UnsupportedDigitSystem,
    /// Multiple currency markers or a conflicting expected currency.
    CurrencyConflict,
    /// A documented resource limit was exceeded.
    LimitExceeded,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyInput => "empty input",
            Self::InvalidSyntax => "invalid or unsupported numeric syntax",
            Self::MixedDigitSystems => "mixed digit systems",
            Self::UnsupportedDigitSystem => "unsupported digit system",
            Self::CurrencyConflict => "conflicting currency markers or preference",
            Self::LimitExceeded => "numeric parsing resource limit exceeded",
        })
    }
}

impl std::error::Error for ParseError {}
