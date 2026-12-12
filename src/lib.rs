#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod currency;
mod error;
mod limits;
mod locale;
mod magnitude;
mod number;
mod outcome;
mod parser;
mod syntax;

pub use currency::{CurrencyCode, UnsupportedCurrency};
pub use error::ParseError;
pub use limits::MAX_INPUT_BYTES;
pub use locale::{Locale, UnsupportedLocale};
pub use number::Decimal;
pub use outcome::{Candidate, NumberKind, ParseOutcome, ResolveError};
pub use parser::Parser;
