use numresolve::{Locale, Parser};
use std::{hint::black_box, time::Instant};

const ITERATIONS: usize = 30_000;

struct Case<'a> {
    name: &'a str,
    parser: Parser,
    input: &'a str,
    valid: bool,
}

fn sample(case: &Case<'_>) -> f64 {
    for _ in 0..1_000 {
        assert_eq!(
            black_box(case.parser.parse(black_box(case.input))).is_ok(),
            case.valid
        );
    }
    let start = Instant::now();
    for _ in 0..ITERATIONS {
        let _ = black_box(case.parser.parse(black_box(case.input)));
    }
    start.elapsed().as_secs_f64() * 1e9 / ITERATIONS as f64
}

fn main() {
    let oversized = "1".repeat(4097);
    let cases = [
        Case {
            name: "ascii_decimal",
            parser: Parser::new().with_locale(Locale::EnUs),
            input: "1234.56",
            valid: true,
        },
        Case {
            name: "western_grouping",
            parser: Parser::new().with_locale(Locale::DeDe),
            input: "1.234,56",
            valid: true,
        },
        Case {
            name: "korean_composite",
            parser: Parser::new().with_locale(Locale::KoKr),
            input: "1억 2,500만 원",
            valid: true,
        },
        Case {
            name: "indian_magnitude",
            parser: Parser::new().with_locale(Locale::EnIn),
            input: "₹1.2 lakh",
            valid: true,
        },
        Case {
            name: "arabic_decimal",
            parser: Parser::new().with_locale(Locale::ArEg),
            input: "١٬٢٣٤٫٥٦",
            valid: true,
        },
        Case {
            name: "large_decimal",
            parser: Parser::new().with_locale(Locale::EnUs),
            input: "123456789012345678901234567890.123456789",
            valid: true,
        },
        Case {
            name: "auto_ambiguity",
            parser: Parser::new(),
            input: "1,234",
            valid: true,
        },
        Case {
            name: "currency_ambiguity",
            parser: Parser::new(),
            input: "$1,234",
            valid: true,
        },
        Case {
            name: "invalid_grouping",
            parser: Parser::new().with_locale(Locale::EnUs),
            input: "1,23,4",
            valid: false,
        },
        Case {
            name: "oversized_input",
            parser: Parser::new(),
            input: &oversized,
            valid: false,
        },
    ];
    let single = std::env::args().any(|arg| arg == "--sample");
    for case in &cases {
        if single {
            println!("{}\t{:.3}", case.name, sample(case));
        } else {
            let mut samples: Vec<_> = (0..7).map(|_| sample(case)).collect();
            samples.sort_by(f64::total_cmp);
            println!(
                "{:24} {:>9.1} ns/parse (median of 7)",
                case.name, samples[3]
            );
        }
    }
}
