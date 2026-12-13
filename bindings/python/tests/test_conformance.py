import unittest
from decimal import Decimal
from pathlib import Path

from numresolve import NumberKind, parse, parse_unique

FIXTURES = Path(__file__).resolve().parents[3] / "tests/fixtures/intl-conformance.tsv"


class ConformanceTests(unittest.TestCase):
    def test_shared_rust_reference_corpus(self) -> None:
        count = 0
        for line in FIXTURES.read_text(encoding="utf-8").splitlines():
            if line.startswith("#"):
                continue
            locale, kind, expected, text = line.split("\t")
            with self.subTest(locale=locale, text=text):
                candidate = parse_unique(text, locale=locale)
                self.assertEqual(candidate.value, Decimal(expected))
                expected_kind = {
                    "number": NumberKind.NUMBER,
                    "percent": NumberKind.PERCENT,
                }.get(kind, NumberKind.MONEY)
                self.assertEqual(candidate.kind, expected_kind)
                self.assertEqual(
                    candidate.currency,
                    kind if expected_kind == NumberKind.MONEY else None,
                )
                self.assertTrue(
                    any(
                        c.value == candidate.value
                        and c.kind == candidate.kind
                        and c.currency == candidate.currency
                        and locale in c.locales
                        for c in parse(text).candidates
                    )
                )
                count += 1
        self.assertGreaterEqual(count, 2500)

    def test_shared_parsing_contract(self) -> None:
        from numresolve import AmbiguousError, ParseError

        count = 0
        for row in (
            FIXTURES.with_name("parse-contract.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
        ):
            if row.startswith("#"):
                continue
            label, locale, currency, text, expected = row.split("\t")
            if text.startswith("hex:"):
                text = bytes.fromhex(text[4:]).decode("utf-8")
            options = {
                "locale": None if locale == "-" else locale,
                "currency": None if currency == "-" else currency,
            }
            with self.subTest(case=label):
                if expected.startswith("error:"):
                    for function in (parse, parse_unique):
                        with self.assertRaises(ParseError) as error:
                            function(text, **options)
                        self.assertEqual(error.exception.code.value, expected[6:])
                else:
                    result = parse(text, **options)
                    keys = [
                        f"{c.kind.value}:{c.currency or '-'}:{c.value:f}"
                        for c in result.candidates
                    ]
                    self.assertEqual(sorted(keys), sorted(expected.split(";")))
                    if result.is_ambiguous:
                        with self.assertRaises(AmbiguousError) as error:
                            parse_unique(text, **options)
                        self.assertEqual(error.exception.candidates, result.candidates)
                    else:
                        self.assertEqual(
                            parse_unique(text, **options), result.candidates[0]
                        )
            count += 1
        self.assertGreaterEqual(count, 60)
