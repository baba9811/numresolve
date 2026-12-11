mod data;

use std::{fmt, str::FromStr};

/// A supported locale with a pinned numeric profile.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Locale {
    EnUs,
    EnGb,
    DeDe,
    FrFr,
    KoKr,
    JaJp,
    ZhCn,
    ZhTw,
    EnIn,
    HiIn,
    ArEg,
    PtBr,
}

impl Locale {
    /// All locales supported by this version.
    pub const ALL: [Self; 12] = [
        Self::EnUs,
        Self::EnGb,
        Self::DeDe,
        Self::FrFr,
        Self::KoKr,
        Self::JaJp,
        Self::ZhCn,
        Self::ZhTw,
        Self::EnIn,
        Self::HiIn,
        Self::ArEg,
        Self::PtBr,
    ];

    /// The locale's canonical language tag.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::EnGb => "en-GB",
            Self::DeDe => "de-DE",
            Self::FrFr => "fr-FR",
            Self::KoKr => "ko-KR",
            Self::JaJp => "ja-JP",
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::EnIn => "en-IN",
            Self::HiIn => "hi-IN",
            Self::ArEg => "ar-EG",
            Self::PtBr => "pt-BR",
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The supplied language tag is not supported.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedLocale;

impl fmt::Display for UnsupportedLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unsupported locale")
    }
}

impl std::error::Error for UnsupportedLocale {}

impl FromStr for Locale {
    type Err = UnsupportedLocale;
    fn from_str(tag: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|locale| locale.as_str().eq_ignore_ascii_case(tag))
            .ok_or(UnsupportedLocale)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Digits {
    Latin,
    Fullwidth,
    Arabic,
    Devanagari,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Profile {
    pub locale: Locale,
    pub digits: Digits,
    pub decimal: char,
    pub group: char,
    pub primary: usize,
    pub secondary: usize,
    pub alternate_money_grouping: Option<(usize, usize)>,
}

impl Profile {
    const fn new(
        locale: Locale,
        digits: Digits,
        decimal: char,
        group: char,
        primary: usize,
        secondary: usize,
    ) -> Self {
        Self {
            locale,
            digits,
            decimal,
            group,
            primary,
            secondary,
            alternate_money_grouping: None,
        }
    }

    const fn with_money_grouping(mut self, primary: usize, secondary: usize) -> Self {
        self.alternate_money_grouping = Some((primary, secondary));
        self
    }

    pub(crate) fn without_money_grouping(mut self) -> Self {
        self.alternate_money_grouping = None;
        self
    }

    pub(crate) fn supports(self, digits: Digits) -> bool {
        self.digits == digits || (self.digits == Digits::Latin && digits == Digits::Fullwidth)
    }
}

pub(crate) fn profiles() -> &'static [Profile] {
    data::PROFILES
}
