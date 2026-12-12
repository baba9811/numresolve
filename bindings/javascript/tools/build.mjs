import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const adapter = fileURLToPath(new URL("../", import.meta.url));
const root = fileURLToPath(new URL("../../../", import.meta.url));
const target = join(adapter, "target");
const generated = join(adapter, "generated");

function run(command, args) {
  execFileSync(command, args, { cwd: adapter, stdio: "inherit" });
}

run("cargo", [
  "build",
  "--locked",
  "--release",
  "--target",
  "wasm32-unknown-unknown",
  "--target-dir",
  target,
]);
rmSync(generated, { recursive: true, force: true });
mkdirSync(generated, { recursive: true });
run("wasm-bindgen", [
  join(target, "wasm32-unknown-unknown", "release", "numresolve_wasm.wasm"),
  "--target",
  "web",
  "--out-dir",
  generated,
  "--out-name",
  "core",
]);
run(process.execPath, [
  join(adapter, "node_modules/typescript/bin/tsc"),
  "-p",
  "tsconfig.json",
]);
for (const name of [
  "LICENSE-MIT",
  "LICENSE-APACHE",
  "LICENSE-UNICODE",
  "README.md",
]) {
  copyFileSync(join(root, name), join(adapter, name));
}

copyFileSync(
  join(root, "licenses/RUST-STDLIB.html"),
  join(generated, "RUST-STDLIB.html"),
);
