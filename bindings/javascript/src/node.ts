import { readFileSync } from "node:fs";
import { initSync } from "../generated/core.js";
import { createApi } from "./api.js";

initSync({
  module: readFileSync(new URL("../generated/core_bg.wasm", import.meta.url)),
});

/** The Node.js entry point is already initialized on import. */
export function init(): Promise<void> {
  return Promise.resolve();
}

export const { parse, parseUnique } = createApi(() => {});
export { AmbiguousError, ParseError } from "./api.js";
export type {
  Candidate,
  ErrorCode,
  NumberKind,
  ParseOptions,
  ParseOutcome,
} from "./api.js";
