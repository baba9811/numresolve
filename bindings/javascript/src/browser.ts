import initialize, { type InitInput } from "../generated/core.js";
import { createApi } from "./api.js";

let pending: Promise<void> | undefined;
let ready = false;

/** Load the bundled WASM, or an explicitly supplied URL or WebAssembly module. */
export function init(source?: InitInput): Promise<void> {
  if (pending === undefined) {
    const loading =
      source === undefined
        ? initialize()
        : initialize({ module_or_path: source });
    pending = loading.then(
      () => {
        ready = true;
      },
      (error: unknown) => {
        pending = undefined;
        throw error;
      },
    );
  }
  return pending;
}

export const { parse, parseUnique } = createApi(() => {
  if (!ready)
    throw new Error("NumResolve is not initialized; call and await init()");
});
export { AmbiguousError, ParseError } from "./api.js";
export type {
  Candidate,
  ErrorCode,
  NumberKind,
  ParseOptions,
  ParseOutcome,
} from "./api.js";
