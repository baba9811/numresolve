#!/usr/bin/env python3
"""Generate Rust tables from pinned Unicode CLDR JSON packages."""
import argparse
import json
import re
from pathlib import Path

VERSION = "49.0.0"
LOCALES = [
    ("EnUs", "en"), ("EnGb", "en-GB"), ("DeDe", "de"), ("FrFr", "fr"),
    ("KoKr", "ko"), ("JaJp", "ja"), ("ZhCn", "zh"), ("ZhTw", "zh-Hant"),
    ("EnIn", "en-IN"), ("HiIn", "hi"), ("ArEg", "ar-EG"), ("PtBr", "pt"),
]
SYSTEMS = {"latn": "Latin", "arab": "Arabic", "deva": "Devanagari"}
SYMBOLS = ["$", "¥", "￥", "₩", "￦", "€", "₹", "£", "R$", "US$", "CA$",
           "A$", "AU$", "NZ$", "SG$", "HK$", "CN¥", "JP¥", "NT$", "$US",
           "$CA", "$AU", "$NZ", "$SG", "E£", "£E", "원", "円", "元",
           "฿", "₽", "₺", "₫", "₦", "₪", "₱", "₴", "₮", "₸",
           "₡", "₲", "₵", "₼", "₾", "৳", "₭", "₨"]
# These aliases supplement the CLDR display data; they are not locale defaults.
EXTRA = {
    "원": ["KRW"], "円": ["JPY"], "元": ["CNY"], "NT$": ["TWD"],
    "HK$": ["HKD"], "SG$": ["SGD"], "￥": ["CNY", "JPY"],
    "￦": ["KRW", "KPW"], "₩": ["KRW", "KPW"], "¥": ["CNY", "JPY"],
}

def load(path):
    return json.loads(path.read_text(encoding="utf-8"))

def rust_string(value):
    return json.dumps(value, ensure_ascii=False)

def rust_char(value):
    assert len(value) == 1
    return "'" + value.replace("\\", "\\\\").replace("'", "\\'") + "'"

def grouping(pattern):
    integer = re.search(r"[#,0]+", pattern.split(";")[0])
    if integer is None:
        raise ValueError(f"Missing number pattern: {pattern}")
    groups = integer.group().split(",")
    primary = len(groups[-1])
    secondary = len(groups[-2]) if len(groups) > 2 else primary
    return primary, secondary


def generate(packages, root):
    core = packages / "cldr-core"
    numbers = packages / "cldr-numbers-full"
    for package in (core, numbers):
        if load(package / "package.json")["version"] != VERSION:
            raise ValueError(f"Expected CLDR {VERSION}: {package}")
    regions = load(core / "supplemental/currencyData.json")["supplemental"]["currencyData"]["region"]
    codes = sorted({
        code for records in regions.values() for entry in records
        for code, data in entry.items()
        if "_to" not in data and data.get("_tender", "true") != "false"
    })
    aliases = {symbol: set(EXTRA.get(symbol, [])) for symbol in SYMBOLS}
    profiles = []
    for variant, locale in LOCALES:
        folder = numbers / "main" / locale
        data = load(folder / "numbers.json")["main"][locale]["numbers"]
        systems = dict.fromkeys(["latn", data["defaultNumberingSystem"],
                                 data.get("otherNumberingSystems", {}).get("native", "latn")])
        for system in systems:
            if system not in SYSTEMS:
                continue
            symbols = data.get(f"symbols-numberSystem-{system}", data["symbols-numberSystem-latn"])
            formats = data.get(f"decimalFormats-numberSystem-{system}", data["decimalFormats-numberSystem-latn"])
            primary, secondary = grouping(formats["standard"])
            currency_formats = data.get(f"currencyFormats-numberSystem-{system}", data["currencyFormats-numberSystem-latn"])
            alternative = {grouping(currency_formats[key]) for key in ("standard", "accounting")} - {(primary, secondary)}
            if len(alternative) > 1:
                raise ValueError(f"Multiple alternate currency patterns: {locale}/{system}")
            profile = (
                f"    Profile::new(Locale::{variant}, Digits::{SYSTEMS[system]}, "
                f"{rust_char(symbols['decimal'])}, {rust_char(symbols['group'])}, {primary}, {secondary})"
            )
            if alternative:
                money_primary, money_secondary = alternative.pop()
                profile += f".with_money_grouping({money_primary}, {money_secondary})"
            profiles.append(profile + ",")
    # Currency interpretation is independent of the supported numeric locales.
    for source in sorted((numbers / "main").glob("*/currencies.json")):
        currencies = load(source)["main"][source.parent.name]["numbers"]["currencies"]
        for code, info in currencies.items():
            if code not in codes:
                continue
            for name in ("symbol", "symbol-alt-narrow"):
                symbol = info.get(name)
                if symbol in aliases:
                    aliases[symbol].add(code)
    header = f"// Generated from Unicode CLDR {VERSION}; see the bundled Unicode license.\n"
    locale_output = header + "use super::{Digits, Locale, Profile};\n\npub(super) const PROFILES: &[Profile] = &[\n"
    locale_output += "\n".join(profiles) + "\n];\n"
    (root / "src/locale/data.rs").write_text(locale_output, encoding="utf-8")
    currency_output = header + "pub(super) const CODES: &[&str] = &[\n"
    currency_output += "".join(f"    {rust_string(code)},\n" for code in codes) + "];\n\n"
    currency_output += "pub(super) const SYMBOLS: &[(&str, &[&str])] = &[\n"
    # Longest-first ordering and non-digit boundaries allow early exits in the parser.
    for symbol, values in sorted(aliases.items(), key=lambda x: (-len(x[0].encode("utf-8")), x[0])):
        if symbol[0].isdigit() or symbol[-1].isdigit():
            raise ValueError(f"Currency marker has a digit boundary: {symbol}")
        values = sorted(values.intersection(codes))
        if values:
            currency_output += f"    ({rust_string(symbol)}, &[{', '.join(map(rust_string, values))}]),\n"
    currency_output += "];\n"
    (root / "src/currency/data.rs").write_text(currency_output, encoding="utf-8")
    (root / "LICENSE-UNICODE").write_bytes((core / "LICENSE").read_bytes())

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", type=Path, help="Directory containing CLDR npm packages")
    args = parser.parse_args()
    generate(args.packages, Path(__file__).resolve().parents[1])
