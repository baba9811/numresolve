"""Exact, locale-aware numeric parsing powered by the NumResolve Rust core."""

from dataclasses import dataclass
from decimal import Decimal
from enum import StrEnum

from . import _native

__all__ = [
    "AmbiguousError",
    "Candidate",
    "ErrorCode",
    "NumberKind",
    "ParseError",
    "ParseOutcome",
    "parse",
    "parse_unique",
]


class NumberKind(StrEnum):
    """Semantic meaning of an exact numeric value."""

    NUMBER = "number"
    PERCENT = "percent"
    MONEY = "money"


class ErrorCode(StrEnum):
    """Machine-readable reason that a numeric input could not be resolved."""

    EMPTY_INPUT = "empty_input"
    INVALID_SYNTAX = "invalid_syntax"
    MIXED_DIGIT_SYSTEMS = "mixed_digit_systems"
    UNSUPPORTED_DIGIT_SYSTEM = "unsupported_digit_system"
    CURRENCY_CONFLICT = "currency_conflict"
    LIMIT_EXCEEDED = "limit_exceeded"
    UNSUPPORTED_LOCALE = "unsupported_locale"
    UNSUPPORTED_CURRENCY = "unsupported_currency"
    AMBIGUOUS = "ambiguous"
    UNKNOWN = "unknown"


@dataclass(frozen=True, slots=True)
class Candidate:
    """A distinct exact interpretation, with its compatible locales."""

    value: Decimal
    kind: NumberKind
    currency: str | None
    locales: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class ParseOutcome:
    """Every valid interpretation of a complete input."""

    candidates: tuple[Candidate, ...]

    @property
    def is_ambiguous(self) -> bool:
        """Whether distinct interpretations remain."""
        return len(self.candidates) > 1


class ParseError(ValueError):
    """A parsing or configuration failure with a stable error code."""

    def __init__(self, code: ErrorCode, message: str) -> None:
        self.code = code
        super().__init__(message)


class AmbiguousError(ParseError):
    """A unique interpretation was required, but multiple candidates remain."""

    def __init__(self, candidates: tuple[Candidate, ...]) -> None:
        self.candidates = candidates
        super().__init__(
            ErrorCode.AMBIGUOUS,
            f"ambiguous numeric input ({len(candidates)} candidates)",
        )


def parse(
    text: str, *, locale: str | None = None, currency: str | None = None
) -> ParseOutcome:
    """Interpret an entire input without guessing between numeric or currency candidates.

    Locale and currency options restrict possible interpretations. A currency
    preference does not assign a currency to an unmarked number.
    Raises ParseError for invalid input or unsupported options.
    """
    try:
        rows = _native.parse_candidates(text, locale=locale, currency=currency)
    except _native.ParseFailure as exc:
        code, message = exc.args
        raise ParseError(ErrorCode(code), message) from None
    except UnicodeEncodeError:
        # Python strings may contain isolated surrogates, unlike Rust strings.
        raise ParseError(
            ErrorCode.INVALID_SYNTAX, "input is not valid Unicode"
        ) from None

    return ParseOutcome(
        tuple(
            Candidate(Decimal(value), NumberKind(kind), code, tuple(locales))
            for value, kind, code, locales in rows
        )
    )


def parse_unique(
    text: str, *, locale: str | None = None, currency: str | None = None
) -> Candidate:
    """Require exactly one candidate; raise AmbiguousError without losing alternatives."""
    outcome = parse(text, locale=locale, currency=currency)
    if outcome.is_ambiguous:
        raise AmbiguousError(outcome.candidates)
    return outcome.candidates[0]
