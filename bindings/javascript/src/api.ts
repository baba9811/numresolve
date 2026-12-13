import { max_input_bytes, parse_candidates } from "../generated/core.js";

/** Semantic meaning of an exact canonical decimal string. */
export type NumberKind = "number" | "percent" | "money";

/** All supported configuration options restrict interpretations. */
export interface ParseOptions {
  readonly locale?: string;
  readonly currency?: string;
}

export type Candidate = Readonly<
  {
    value: string;
    locales: readonly string[];
  } & (
    | { kind: "number" | "percent"; currency: null }
    | { kind: "money"; currency: string }
  )
>;

export interface ParseOutcome {
  readonly candidates: readonly Candidate[];
  readonly isAmbiguous: boolean;
}

export type ErrorCode =
  | "empty_input"
  | "invalid_syntax"
  | "mixed_digit_systems"
  | "unsupported_digit_system"
  | "currency_conflict"
  | "limit_exceeded"
  | "unsupported_locale"
  | "unsupported_currency"
  | "ambiguous"
  | "unknown";

export class ParseError extends Error {
  constructor(
    public readonly code: ErrorCode,
    message: string,
  ) {
    super(message);
    this.name = "ParseError";
  }
}

export class AmbiguousError extends ParseError {
  constructor(public readonly candidates: readonly Candidate[]) {
    super(
      "ambiguous",
      `ambiguous numeric input (${candidates.length} candidates)`,
    );
    this.name = "AmbiguousError";
  }
}

function requireString(value: unknown, label: string): asserts value is string {
  if (typeof value !== "string") {
    throw new TypeError(`${label} must be a string`);
  }
}

// wasm-bindgen's UTF-8 conversion can replace lone surrogates silently.
function checkUnicode(value: string): void {
  for (let i = 0; i < value.length; i++) {
    const unit = value.charCodeAt(i);
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = value.charCodeAt(++i);
      if (!(next >= 0xdc00 && next <= 0xdfff)) {
        throw new ParseError("invalid_syntax", "input is not valid Unicode");
      }
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      throw new ParseError("invalid_syntax", "input is not valid Unicode");
    }
  }
}

type CandidateRow = readonly [
  string,
  NumberKind,
  string | null,
  readonly string[],
];

function decodeCandidate(row: CandidateRow): Candidate {
  const [value, kind, currency, locales] = row;
  const provenance = Object.freeze([...locales]);
  if (kind === "money" && currency !== null) {
    return Object.freeze({ value, kind, currency, locales: provenance });
  }
  if ((kind === "number" || kind === "percent") && currency === null) {
    return Object.freeze({ value, kind, currency, locales: provenance });
  }
  throw new Error("invalid candidate returned by the Rust core");
}

export function createApi(requireReady: () => void) {
  /** Parse the complete input and preserve every distinct interpretation. */
  function parse(text: string, options: ParseOptions = {}): ParseOutcome {
    requireReady();
    requireString(text, "text");
    if (
      options === null ||
      typeof options !== "object" ||
      ![Object.prototype, null].includes(Object.getPrototypeOf(options))
    ) {
      throw new TypeError("options must be a plain object");
    }
    for (const key of Reflect.ownKeys(options)) {
      if (key !== "locale" && key !== "currency") {
        throw new TypeError("unsupported option: " + String(key));
      }
      const descriptor = Object.getOwnPropertyDescriptor(options, key);
      if (descriptor === undefined || !Object.hasOwn(descriptor, "value")) {
        throw new TypeError("options must contain data properties");
      }
    }
    // Never inherit a locale or currency preference from Object.prototype.
    const locale: unknown = Object.getOwnPropertyDescriptor(
      options,
      "locale",
    )?.value;
    const currency: unknown = Object.getOwnPropertyDescriptor(
      options,
      "currency",
    )?.value;
    if (locale !== undefined) requireString(locale, "locale");
    if (currency !== undefined) requireString(currency, "currency");

    // Each UTF-16 code unit needs at least one UTF-8 byte. Avoid transferring
    // obviously oversized inputs before the core enforces its exact byte bound.
    if (text.length > max_input_bytes()) {
      throw new ParseError(
        "limit_exceeded",
        "numeric parsing resource limit exceeded",
      );
    }
    checkUnicode(text);
    if (locale !== undefined) checkUnicode(locale);
    if (currency !== undefined) checkUnicode(currency);

    let rows: readonly CandidateRow[];
    try {
      rows = parse_candidates(
        text,
        locale,
        currency,
      ) as unknown as readonly CandidateRow[];
    } catch (error) {
      if (
        Array.isArray(error) &&
        error.length === 2 &&
        typeof error[0] === "string" &&
        typeof error[1] === "string"
      ) {
        throw new ParseError(error[0] as ErrorCode, error[1]);
      }
      throw error;
    }
    const candidates = Object.freeze(rows.map(decodeCandidate));
    if (candidates.length === 0)
      throw new Error("empty outcome returned by the Rust core");
    return Object.freeze({ candidates, isAmbiguous: candidates.length > 1 });
  }

  /** Require exactly one interpretation; ambiguity preserves every candidate. */
  function parseUnique(text: string, options: ParseOptions = {}): Candidate {
    const outcome = parse(text, options);
    if (outcome.isAmbiguous) throw new AmbiguousError(outcome.candidates);
    return outcome.candidates[0]!;
  }

  return { parse, parseUnique };
}
