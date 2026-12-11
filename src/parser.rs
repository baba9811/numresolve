use crate::{
    CurrencyCode, Decimal, Locale, ParseError, currency, limits, locale, magnitude,
    syntax::{directional, normalize, take_sign, trim},
};
use bigdecimal::BigDecimal;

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
    value: Decimal,
    kind: NumberKind,
    locales: Vec<Locale>,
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

/// An immutable parsing policy. The default searches every supported locale.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parser {
    locale: Option<Locale>,
    currency: Option<CurrencyCode>,
}

impl Parser {
    /// Create a strict parser without locale or currency preferences.
    pub const fn new() -> Self {
        Self {
            locale: None,
            currency: None,
        }
    }

    /// Restrict parsing to one supported locale.
    #[must_use]
    pub const fn with_locale(mut self, locale: Locale) -> Self {
        self.locale = Some(locale);
        self
    }

    /// Restrict explicit currency markers to the expected currency.
    ///
    /// This does not turn an unmarked number into a monetary amount.
    #[must_use]
    pub const fn with_currency(mut self, currency: CurrencyCode) -> Self {
        self.currency = Some(currency);
        self
    }

    /// Interpret a complete numeric input, preserving ambiguity.
    ///
    /// # Errors
    ///
    /// Returns a typed error for invalid input, incompatible options or resource limits.
    pub fn parse(&self, input: &str) -> Result<ParseOutcome, ParseError> {
        let (normalized, digits) = normalize(input)?;
        let prepared = directional::prepare(&normalized, digits)?;
        if prepared.arabic_locale && self.locale.is_some_and(|locale| locale != Locale::ArEg) {
            return Err(ParseError::InvalidSyntax);
        }
        let envelope = Envelope::parse(&prepared.text, self.currency, prepared.suffix_currency)?;
        let money = envelope
            .kinds
            .iter()
            .any(|kind| matches!(kind, NumberKind::Money(_)));
        let mut candidates: Vec<Candidate> = Vec::new();
        let mut supported_digits = false;
        for &profile in locale::profiles() {
            if self.locale.is_some_and(|locale| locale != profile.locale)
                || (prepared.arabic_locale && profile.locale != Locale::ArEg)
                || !profile.supports(digits)
            {
                continue;
            }
            supported_digits = true;
            let profile = if money {
                profile
            } else {
                profile.without_money_grouping()
            };
            let mut exact = match magnitude::parse_value(envelope.body, profile) {
                Ok(value) => value,
                Err(ParseError::LimitExceeded) => return Err(ParseError::LimitExceeded),
                Err(_) => continue,
            };
            if envelope.percent {
                exact *= BigDecimal::new(1.into(), 2);
            }
            if envelope.negative {
                exact = -exact;
            }
            let value = Decimal::from_exact(exact)?;
            for &kind in &envelope.kinds {
                if let Some(candidate) = candidates
                    .iter_mut()
                    .find(|c| c.kind == kind && c.value == value)
                {
                    if !candidate.locales.contains(&profile.locale) {
                        candidate.locales.push(profile.locale);
                    }
                } else {
                    if candidates.len() == limits::MAX_CANDIDATES {
                        return Err(ParseError::LimitExceeded);
                    }
                    candidates.push(Candidate {
                        value: value.clone(),
                        kind,
                        locales: vec![profile.locale],
                    });
                }
            }
        }
        match candidates.len() {
            0 if !supported_digits => Err(ParseError::UnsupportedDigitSystem),
            0 => Err(ParseError::InvalidSyntax),
            1 => Ok(ParseOutcome::Resolved(candidates.remove(0))),
            _ => Ok(ParseOutcome::Ambiguous(candidates)),
        }
    }
}

struct Envelope<'a> {
    body: &'a str,
    negative: bool,
    percent: bool,
    kinds: Vec<NumberKind>,
}

impl<'a> Envelope<'a> {
    fn parse(
        input: &'a str,
        expected: Option<CurrencyCode>,
        suffix_currency: bool,
    ) -> Result<Self, ParseError> {
        let (accounting, body) = if let Some(rest) = input.strip_prefix('(') {
            (
                true,
                trim(rest.strip_suffix(')').ok_or(ParseError::InvalidSyntax)?),
            )
        } else {
            (false, input)
        };
        let (outer_sign, body) = take_sign(body);
        let money = currency::resolve(body, expected)?;
        if suffix_currency && (money.prefix || money.codes.is_empty()) {
            return Err(ParseError::InvalidSyntax);
        }
        let (inner_sign, body) = if money.prefix {
            take_sign(money.body)
        } else {
            (None, money.body)
        };
        if (accounting && (outer_sign.is_some() || inner_sign.is_some() || money.codes.is_empty()))
            || (outer_sign.is_some() && inner_sign.is_some())
        {
            return Err(ParseError::InvalidSyntax);
        }
        let negative = accounting || outer_sign.or(inner_sign).unwrap_or(false);
        let (percent, body) = match body.strip_suffix('%') {
            Some(rest) => (true, trim(rest)),
            None => (false, body),
        };
        if percent && !money.codes.is_empty() {
            return Err(ParseError::InvalidSyntax);
        }
        let kinds = if percent {
            vec![NumberKind::Percent]
        } else if money.codes.is_empty() {
            vec![NumberKind::Number]
        } else {
            money.codes.into_iter().map(NumberKind::Money).collect()
        };
        Ok(Self {
            body,
            negative,
            percent,
            kinds,
        })
    }
}
