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
