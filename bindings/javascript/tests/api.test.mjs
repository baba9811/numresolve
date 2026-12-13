import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { verifyContract } from "./contract.mjs";
import {
  AmbiguousError,
  ParseError,
  init,
  parse,
  parseUnique,
} from "numresolve";

test("exact decimal, kind, currency, locale and immutable results", () => {
  const value = parseUnique("1억 2,500만 원", { locale: "ko-KR" });
  assert.deepEqual(value, {
    value: "125000000",
    kind: "money",
    currency: "KRW",
    locales: ["ko-KR"],
  });
  assert.ok(Object.isFrozen(value));
  assert.ok(Object.isFrozen(value.locales));
  assert.equal(
    parseUnique("123456789012345678901234567890.123456789", { locale: "en-US" })
      .value,
    "123456789012345678901234567890.123456789",
  );
  assert.equal(parseUnique("12.5%", { locale: "en-US" }).value, "0.125");
  assert.equal(
    parseUnique("1e-256", { locale: "en-US" }).value,
    "0." + "0".repeat(255) + "1",
  );
  assert.equal(parseUnique(" ".repeat(4095) + "1").value, "1");
  assert.throws(
    () => parse(" ".repeat(4096) + "1"),
    (error) => error instanceof ParseError && error.code === "limit_exceeded",
  );
});

test("ambiguity is explicit, with complete immutable candidates", () => {
  const outcome = parse("1,234");
  assert.equal(outcome.isAmbiguous, true);
  assert.deepEqual(
    new Set(outcome.candidates.map((c) => c.value)),
    new Set(["1.234", "1234"]),
  );
  assert.ok(Object.isFrozen(outcome));
  assert.ok(Object.isFrozen(outcome.candidates));
  assert.throws(
    () => parseUnique("1,234"),
    (error) => {
      assert.ok(error instanceof AmbiguousError);
      assert.ok(error instanceof ParseError);
      assert.equal(error.code, "ambiguous");
      assert.deepEqual(error.candidates, outcome.candidates);
      return true;
    },
  );
  const dollars = parse("$100", { locale: "en-US" });
  assert.ok(dollars.isAmbiguous);
  assert.ok(dollars.candidates.some((c) => c.currency === "CAD"));
  assert.equal(
    parseUnique("$100", { locale: "en-US", currency: "USD" }).currency,
    "USD",
  );
  assert.equal(parseUnique("100", { currency: "USD" }).currency, null);
});

test("parse and configuration errors have stable codes", () => {
  for (const [input, options, code] of [
    ["", {}, "empty_input"],
    ["NaN", {}, "invalid_syntax"],
    ["1٢", {}, "mixed_digit_systems"],
    ["١", { locale: "en-US" }, "unsupported_digit_system"],
    ["EUR 1", { currency: "USD" }, "currency_conflict"],
    ["1".repeat(257), {}, "limit_exceeded"],
    ["1", { locale: "not-a-locale" }, "unsupported_locale"],
    ["1", { currency: "ZZZ" }, "unsupported_currency"],
    ["\ud800", {}, "invalid_syntax"],
    ["1\udc00", {}, "invalid_syntax"],
  ]) {
    assert.throws(
      () => parse(input, options),
      (error) => error instanceof ParseError && error.code === code,
      code,
    );
  }
});

test("no implicit coercion or silently ignored options", () => {
  for (const value of [123, 1.2, null, undefined, [], {}, new String("123")]) {
    assert.throws(() => parse(value), TypeError);
  }
  for (const options of [
    null,
    [],
    1,
    { locale: 1 },
    { currency: null },
    { locle: "en-US" },
  ]) {
    assert.throws(() => parse("1", options), TypeError);
  }
});

test("Node initialization is idempotent", async () => {
  await Promise.all([init(), init()]);
  assert.equal(parseUnique("123").value, "123");
});

test("all independent formatter cases round trip", () => {
  const source =
    process.env.NUMRESOLVE_FIXTURES ??
    new URL("../../../tests/fixtures/intl-conformance.tsv", import.meta.url);
  let count = 0;
  for (const line of readFileSync(source, "utf8").split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [locale, kind, expected, input] = line.split("\t");
    const value = parseUnique(input, { locale });
    const expectedKind =
      kind === "number" || kind === "percent" ? kind : "money";
    assert.equal(value.value, expected, input);
    assert.equal(value.kind, expectedKind);
    assert.equal(value.currency, expectedKind === "money" ? kind : null);
    assert.ok(
      parse(input).candidates.some(
        (c) =>
          c.value === value.value &&
          c.kind === value.kind &&
          c.currency === value.currency &&
          c.locales.includes(locale),
      ),
      input,
    );
    count++;
  }
  assert.ok(count >= 2500);
});

test("options cannot silently select a locale through the prototype or an accessor", () => {
  assert.throws(
    () => parse("1,234", Object.create({ locale: "en-US" })),
    TypeError,
  );
  assert.throws(
    () => parse("1", Object.defineProperty({}, "typo", { value: true })),
    TypeError,
  );
  assert.throws(() => parse("1", { [Symbol("unknown")]: true }), TypeError);
  let invoked = false;
  assert.throws(
    () =>
      parse("1,234", {
        get locale() {
          invoked = true;
          return "en-US";
        },
      }),
    TypeError,
  );
  assert.equal(invoked, false);
  const options = Object.create(null);
  options.locale = "en-US";
  assert.equal(parseUnique("1,234", options).value, "1234");
  Object.defineProperty(Object.prototype, "locale", {
    value: "en-US",
    configurable: true,
  });
  try {
    assert.ok(parse("1,234").isAmbiguous);
  } finally {
    delete Object.prototype.locale;
  }
});

test("shared hand-specified parsing contract", () => {
  const source =
    process.env.NUMRESOLVE_CONTRACTS ??
    new URL("../../../tests/fixtures/parse-contract.tsv", import.meta.url);
  const count = verifyContract(readFileSync(source, "utf8"), {
    parse,
    parseUnique,
    ParseError,
    AmbiguousError,
  });
  assert.ok(count >= 60);
});
