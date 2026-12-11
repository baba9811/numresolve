use crate::{CurrencyCode, Decimal, Locale, ParseError};
use std::fmt;

/// The semantic kind of a parsed numeric value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum NumberKind {
    /// A plain number.
    Number,
    /// A percentage expressed as an exact ratio, e.g. 12.5% becomes 0.125.
    Percent,
    /// A monetary amount expressed in the named currency's major units.
    Money(CurrencyCode),
}

/// One distinct interpretation and the locales that permit it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    pub(crate) value: Decimal,
    pub(crate) kind: NumberKind,
    pub(crate) locales: Vec<Locale>,
}

impl Candidate {
    /// The exact canonical decimal value.
    pub fn value(&self) -> &Decimal {
        &self.value
    }
    /// The interpretation's semantic kind.
    pub fn kind(&self) -> NumberKind {
        self.kind
    }
    /// The supported locales consistent with this interpretation.
    pub fn locales(&self) -> &[Locale] {
        &self.locales
    }
}

/// The result of a successful full-input parse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParseOutcome {
    /// All matching interpretations agree on the value and kind.
    Resolved(Candidate),
    /// Multiple distinct values or currency codes remain possible.
    Ambiguous(Vec<Candidate>),
}

impl ParseOutcome {
    /// All distinct interpretations, including the single resolved candidate.
    pub fn candidates(&self) -> &[Candidate] {
        match self {
            Self::Resolved(candidate) => std::slice::from_ref(candidate),
            Self::Ambiguous(candidates) => candidates,
        }
    }
}

/// Why an input could not be reduced to exactly one interpretation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ResolveError {
    /// The input could not be parsed.
    Parse(ParseError),
    /// The input has multiple distinct interpretations.
    Ambiguous(Vec<Candidate>),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => error.fmt(f),
            Self::Ambiguous(candidates) => write!(
                f,
                "ambiguous numeric input ({} candidates)",
                candidates.len()
            ),
        }
    }
}

impl std::error::Error for ResolveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Ambiguous(_) => None,
        }
    }
}

impl From<ParseError> for ResolveError {
    fn from(error: ParseError) -> Self {
        Self::Parse(error)
    }
}
