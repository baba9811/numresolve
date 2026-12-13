export function verifyContract(text, api) {
  function assert(condition, label) {
    if (!condition) throw new Error(label);
  }

  function key(candidate) {
    return `${candidate.kind}:${candidate.currency ?? "-"}:${candidate.value}`;
  }

  function expectError(action, expected, label) {
    try {
      action();
    } catch (error) {
      assert(
        error instanceof api.ParseError && error.code === expected,
        `${label}: expected ${expected}, got ${String(error)}`,
      );
      return error;
    }
    throw new Error(`${label}: expected error ${expected}`);
  }

  let count = 0;
  for (const row of text.split(/\r?\n/)) {
    if (!row || row.startsWith("#")) continue;
    const [label, locale, currency, raw, expected] = row.split("\t");
    const input = raw.startsWith("hex:")
      ? new TextDecoder("utf-8", { fatal: true }).decode(
          Uint8Array.from(raw.slice(4).match(/../g) ?? [], (pair) =>
            Number.parseInt(pair, 16),
          ),
        )
      : raw;
    const options = {};
    if (locale !== "-") options.locale = locale;
    if (currency !== "-") options.currency = currency;
    if (expected.startsWith("error:")) {
      for (const action of [api.parse, api.parseUnique])
        expectError(() => action(input, options), expected.slice(6), label);
    } else {
      const result = api.parse(input, options);
      assert(
        JSON.stringify(result.candidates.map(key).sort()) ===
          JSON.stringify(expected.split(";").sort()),
        `${label}: candidate set differs`,
      );
      if (result.isAmbiguous) {
        const error = expectError(
          () => api.parseUnique(input, options),
          "ambiguous",
          label,
        );
        assert(
          error instanceof api.AmbiguousError &&
            JSON.stringify(error.candidates) ===
              JSON.stringify(result.candidates),
          `${label}: unique resolution lost candidates`,
        );
      } else {
        assert(
          JSON.stringify(api.parseUnique(input, options)) ===
            JSON.stringify(result.candidates[0]),
          `${label}: unique resolution differs`,
        );
      }
    }
    count++;
  }
  assert(count >= 60, "Incomplete shared parsing contract");
  return count;
}
