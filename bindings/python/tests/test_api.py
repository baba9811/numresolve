import unittest
from dataclasses import FrozenInstanceError
from decimal import Decimal, localcontext

from numresolve import (
    AmbiguousError,
    Candidate,
    ErrorCode,
    NumberKind,
    ParseError,
    parse,
    parse_unique,
)


class ApiTests(unittest.TestCase):
    def test_exact_value_and_currency(self) -> None:
        candidate = parse_unique("1억 2,500만 원", locale="ko-KR")
        self.assertIsInstance(candidate, Candidate)
        self.assertEqual(candidate.value, Decimal("125000000"))
        self.assertEqual(candidate.kind, NumberKind.MONEY)
        self.assertEqual(candidate.currency, "KRW")
        self.assertEqual(candidate.locales, ("ko-KR",))

    def test_decimal_is_not_rounded_by_context(self) -> None:
        source = "123456789012345678901234567890.123456789"
        with localcontext() as context:
            context.prec = 4
            self.assertEqual(
                parse_unique(source, locale="en-US").value, Decimal(source)
            )

    def test_ambiguity_preserves_all_candidates(self) -> None:
        outcome = parse("1,234")
        self.assertTrue(outcome.is_ambiguous)
        self.assertEqual(
            {c.value for c in outcome.candidates}, {Decimal("1234"), Decimal("1.234")}
        )
        with self.assertRaises(AmbiguousError) as exc:
            parse_unique("1,234")
        self.assertEqual(exc.exception.candidates, outcome.candidates)
        self.assertEqual(exc.exception.code, ErrorCode.AMBIGUOUS)

    def test_currency_preference_is_not_a_default_currency(self) -> None:
        outcome = parse("$100", locale="en-US")
        self.assertTrue(outcome.is_ambiguous)
        self.assertTrue({"USD", "CAD"} <= {c.currency for c in outcome.candidates})
        self.assertEqual(
            parse_unique("$100", locale="en-US", currency="USD").currency, "USD"
        )
        self.assertIsNone(parse_unique("100", currency="USD").currency)

    def test_percentage_returns_ratio(self) -> None:
        c = parse_unique("12.5%", locale="en-US")
        self.assertEqual(c.value, Decimal("0.125"))
        self.assertEqual(c.kind, NumberKind.PERCENT)
        self.assertIsNone(c.currency)

    def test_errors_are_structured(self) -> None:
        for text, options, code in [
            ("", {}, ErrorCode.EMPTY_INPUT),
            ("NaN", {}, ErrorCode.INVALID_SYNTAX),
            ("1٢", {}, ErrorCode.MIXED_DIGIT_SYSTEMS),
            ("١", {"locale": "en-US"}, ErrorCode.UNSUPPORTED_DIGIT_SYSTEM),
            ("EUR 1", {"currency": "USD"}, ErrorCode.CURRENCY_CONFLICT),
            ("1" * 257, {}, ErrorCode.LIMIT_EXCEEDED),
            ("1", {"locale": "not-a-locale"}, ErrorCode.UNSUPPORTED_LOCALE),
            ("1", {"currency": "ZZZ"}, ErrorCode.UNSUPPORTED_CURRENCY),
        ]:
            with self.subTest(code=code):
                with self.assertRaises(ParseError) as exc:
                    parse(text, **options)
                self.assertEqual(exc.exception.code, code)
                self.assertTrue(str(exc.exception))

    def test_candidates_and_outcome_are_immutable(self) -> None:
        outcome = parse("123")
        self.assertFalse(outcome.is_ambiguous)
        self.assertIsInstance(outcome.candidates, tuple)
        with self.assertRaises(FrozenInstanceError):
            setattr(outcome, "candidates", ())
        with self.assertRaises(FrozenInstanceError):
            setattr(outcome.candidates[0], "value", Decimal(0))

    def test_wrong_input_types_are_not_coerced(self) -> None:
        for value in (123, 1.2, None, b"123"):
            with self.subTest(value=value):
                with self.assertRaises(TypeError):
                    parse(value)  # type: ignore[arg-type]
        with self.assertRaises(TypeError):
            parse("1", locale=123)  # type: ignore[arg-type]
        with self.assertRaises(TypeError):
            parse("1", currency=123)  # type: ignore[arg-type]

    def test_unicode_surrogate_is_rejected(self) -> None:
        with self.assertRaises(ParseError) as exc:
            parse("\ud800")
        self.assertEqual(exc.exception.code, ErrorCode.INVALID_SYNTAX)

    def test_oversized_input_is_rejected_before_unicode_conversion(self) -> None:
        with self.assertRaises(ParseError) as exc:
            parse(" " * 4096 + "\ud800")
        self.assertEqual(exc.exception.code, ErrorCode.LIMIT_EXCEEDED)


if __name__ == "__main__":
    unittest.main()
