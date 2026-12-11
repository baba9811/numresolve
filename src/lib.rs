#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod currency;
mod error;
mod limits;
mod locale;
mod magnitude;
mod number;
mod parser;
mod syntax;

pub use currency::{CurrencyCode, UnsupportedCurrency};
pub use error::ParseError;
pub use locale::{Locale, UnsupportedLocale};
pub use number::Decimal;
pub use parser::{Candidate, NumberKind, ParseOutcome, Parser};
