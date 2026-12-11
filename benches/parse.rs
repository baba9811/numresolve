use numresolve::{Locale, Parser};
use std::{hint::black_box, time::Instant};

fn measure(label: &str, parser: Parser, input: &str) {
    parser.parse(input).expect("valid benchmark input");
    let mut samples = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..50_000 {
            black_box(parser.parse(black_box(input))).expect("valid benchmark input");
        }
        samples.push(start.elapsed().as_secs_f64() * 1e9 / 50_000.0);
    }
    samples.sort_by(f64::total_cmp);
    println!("{label:24} {:>9.1} ns/parse (median of 7)", samples[3]);
}

fn main() {
    measure(
        "ASCII decimal",
        Parser::new().with_locale(Locale::EnUs),
        "1234.56",
    );
    measure(
        "Western grouping",
        Parser::new().with_locale(Locale::DeDe),
        "1.234,56",
    );
    measure(
        "Korean composite",
        Parser::new().with_locale(Locale::KoKr),
        "1억 2,500만 원",
    );
    measure(
        "Indian magnitude",
        Parser::new().with_locale(Locale::EnIn),
        "₹1.2 lakh",
    );
    measure("Auto ambiguity", Parser::new(), "1,234");
    measure("Currency ambiguity", Parser::new(), "$1,234");
}
