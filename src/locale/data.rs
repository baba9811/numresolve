// Generated from Unicode CLDR 49.0.0; see the bundled Unicode license.
use super::{Digits, Locale, Profile};

pub(super) const PROFILES: &[Profile] = &[
    Profile::new(Locale::EnUs, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::EnGb, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::DeDe, Digits::Latin, ',', '.', 3, 3),
    Profile::new(Locale::FrFr, Digits::Latin, ',', ' ', 3, 3),
    Profile::new(Locale::KoKr, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::JaJp, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::ZhCn, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::ZhTw, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::EnIn, Digits::Latin, '.', ',', 3, 2).with_money_grouping(3, 3),
    Profile::new(Locale::HiIn, Digits::Latin, '.', ',', 3, 2),
    Profile::new(Locale::HiIn, Digits::Devanagari, '.', ',', 3, 2),
    Profile::new(Locale::ArEg, Digits::Latin, '.', ',', 3, 3),
    Profile::new(Locale::ArEg, Digits::Arabic, '٫', '٬', 3, 3),
    Profile::new(Locale::PtBr, Digits::Latin, ',', '.', 3, 3),
];
