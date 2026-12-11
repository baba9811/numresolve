import {
  AmbiguousError,
  ParseError,
  parse,
  parseUnique,
  type Candidate,
  type ErrorCode,
} from "numresolve";
import { init as browserInit, parse as browserParse } from "numresolve/browser";

const result: Candidate = parseUnique("1,234", { locale: "en-US" });
const exact: string = result.value;
if (result.kind === "money") {
  const currency: string = result.currency;
  void currency;
} else {
  const currency: null = result.currency;
  void currency;
}
const candidates: readonly Candidate[] = parse(exact).candidates;
void candidates;

try {
  parseUnique("1,234");
} catch (error: unknown) {
  if (error instanceof AmbiguousError) {
    const code: ErrorCode = error.code;
    const alternatives: readonly Candidate[] = error.candidates;
    void [code, alternatives];
  } else if (error instanceof ParseError) {
    const code: ErrorCode = error.code;
    void code;
  }
}

async function inBrowser() {
  await browserInit(new URL("https://example.com/core.wasm"));
  return browserParse("123");
}
void inBrowser;

// @ts-expect-error precision must not be coerced to Number
const rounded: number = result.value;
void rounded;
// @ts-expect-error candidates are immutable
result.value = "0";
// @ts-expect-error only strings can be parsed
parseUnique(123);
// @ts-expect-error option names are checked
parse("1", { locle: "en-US" });
