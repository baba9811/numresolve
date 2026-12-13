import { verifyContract } from "./contract.mjs";
import {
  AmbiguousError,
  ParseError,
  init,
  parse,
  parseUnique,
} from "numresolve/browser";

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

function expectError(action, predicate, message) {
  try {
    action();
  } catch (error) {
    assert(predicate(error), message);
    return;
  }
  throw new Error(message);
}

try {
  expectError(
    () => parse("123"),
    (error) =>
      error instanceof Error && error.message.includes("not initialized"),
    "initialization must be explicit",
  );
  let rejected = false;
  try {
    await init("/missing.wasm");
  } catch {
    rejected = true;
  }
  assert(rejected, "failed initialization must reject");

  const first = init();
  assert(first === init(), "concurrent calls must share initialization");
  await first;
  await init();

  const exact = parseUnique("123456789012345678901234567890.123456789", {
    locale: "en-US",
  });
  assert(
    exact.value === "123456789012345678901234567890.123456789",
    "decimal precision changed",
  );
  assert(
    Object.isFrozen(exact) && Object.isFrozen(exact.locales),
    "candidate not immutable",
  );
  expectError(
    () => parseUnique("1,234"),
    (error) => error instanceof AmbiguousError && error.candidates.length === 2,
    "ambiguity was lost",
  );
  expectError(
    () => parse("\ud800"),
    (error) => error instanceof ParseError && error.code === "invalid_syntax",
    "malformed UTF-16 was accepted",
  );

  let count = 0;
  const fixture = await (await fetch("/fixtures.tsv")).text();
  for (const line of fixture.split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [locale, kind, expected, input] = line.split("\t");
    const value = parseUnique(input, { locale });
    const expectedKind =
      kind === "number" || kind === "percent" ? kind : "money";
    assert(value.value === expected && value.kind === expectedKind, input);
    assert(value.currency === (expectedKind === "money" ? kind : null), input);
    assert(
      parse(input).candidates.some(
        (candidate) =>
          candidate.value === value.value &&
          candidate.kind === value.kind &&
          candidate.currency === value.currency &&
          candidate.locales.includes(locale),
      ),
      input,
    );
    count++;
  }
  assert(count >= 2500, "fixture corpus is incomplete");
  const contracts = verifyContract(
    await (await fetch("/contracts.tsv")).text(),
    { parse, parseUnique, ParseError, AmbiguousError },
  );
  document.body.dataset.result = "passed";
  document.body.textContent = `Browser passed ${count} reference inputs, ${contracts} contract cases and initialization/error checks.`;
} catch (error) {
  document.body.dataset.result = "failed";
  document.body.textContent = String(error?.stack ?? error);
}
