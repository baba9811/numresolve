import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdtempSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const adapter = fileURLToPath(new URL("../", import.meta.url));
const root = fileURLToPath(new URL("../../../", import.meta.url));
const fixtures = join(root, "tests/fixtures/intl-conformance.tsv");
const contracts = join(root, "tests/fixtures/parse-contract.tsv");
const work = mkdtempSync(join(tmpdir(), "numresolve-npm-"));
const npmCli = process.env.npm_execpath;
assert.ok(npmCli, "run this check with npm run test:package");

function run(command, args, cwd = work, env = process.env) {
  execFileSync(command, args, { cwd, env, stdio: "inherit" });
}

async function testBrowser(installed, files) {
  const candidates = [
    process.env.CHROME_BIN,
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
  ];
  const chrome = candidates.find((path) => path && existsSync(path));
  assert.ok(chrome, "set CHROME_BIN to a Chromium or Chrome executable");

  const routes = new Map([
    [
      "/",
      [
        "text/html; charset=utf-8",
        '<!doctype html><meta charset="utf-8"><script type="importmap">{"imports":{"numresolve/browser":"/package/dist/browser.js"}}</script><body data-result="pending"><script type="module" src="/browser.mjs"></script></body>',
      ],
    ],
    [
      "/browser.mjs",
      [
        "text/javascript; charset=utf-8",
        readFileSync(join(adapter, "tests/browser.mjs")),
      ],
    ],
    ["/fixtures.tsv", ["text/plain; charset=utf-8", readFileSync(fixtures)]],
  ]);
  routes.set("/contract.mjs", [
    "text/javascript; charset=utf-8",
    readFileSync(join(adapter, "tests/contract.mjs")),
  ]);
  routes.set("/contracts.tsv", [
    "text/plain; charset=utf-8",
    readFileSync(contracts),
  ]);
  for (const file of files) {
    if (file.endsWith(".js") || file.endsWith(".wasm")) {
      routes.set("/package/" + file, [
        file.endsWith(".wasm")
          ? "application/wasm"
          : "text/javascript; charset=utf-8",
        readFileSync(join(installed, file)),
      ]);
    }
  }

  const server = createServer((request, response) => {
    const route = routes.get(request.url);
    if (route) {
      response.writeHead(200, { "Content-Type": route[0] });
      response.end(route[1]);
    } else {
      response.writeHead(404);
      response.end("not found");
    }
  });
  try {
    await new Promise((resolve, reject) => {
      server.once("error", reject);
      server.listen(0, "127.0.0.1", resolve);
    });
    const { stdout } = await promisify(execFile)(
      chrome,
      [
        "--headless",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-background-networking",
        "--user-data-dir=" + join(work, "chrome-profile"),
        "--dump-dom",
        "--virtual-time-budget=15000",
        `http://127.0.0.1:${server.address().port}/`,
      ],
      { timeout: 45000, maxBuffer: 2 * 1024 * 1024 },
    );
    assert.match(stdout, /data-result="passed"/, stdout);
    console.log(stdout.trim());
  } finally {
    server.closeAllConnections();
    await new Promise((resolve) => server.close(resolve));
  }
}

try {
  const packed = JSON.parse(
    execFileSync(
      process.execPath,
      [
        npmCli,
        "pack",
        "--json",
        "--ignore-scripts",
        "--pack-destination",
        work,
      ],
      { cwd: adapter, encoding: "utf8" },
    ),
  );
  const [{ filename, size, files }] = packed;
  const paths = files.map((file) => file.path);
  for (const name of [
    "dist/node.js",
    "dist/node.d.ts",
    "dist/browser.js",
    "dist/browser.d.ts",
    "dist/api.js",
    "dist/api.d.ts",
    "generated/core.js",
    "generated/core.d.ts",
    "generated/core_bg.wasm",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "LICENSE-UNICODE",
    "THIRD-PARTY-NOTICES.txt",
    "generated/RUST-STDLIB.html",
    "README.md",
    "package.json",
  ]) {
    assert.ok(paths.includes(name), `missing ${name}`);
  }
  assert.ok(
    paths.every((path) =>
      /^(dist\/[^/]+\.(js|d\.ts)|generated\/[^/]+\.(js|wasm|d\.ts)|LICENSE-[A-Z]+|THIRD-PARTY-NOTICES\.txt|generated\/RUST-STDLIB\.html|README\.md|package\.json)$/.test(
        path,
      ),
    ),
    paths.join("\n"),
  );
  writeFileSync(
    join(work, "package.json"),
    JSON.stringify({ private: true, type: "module" }),
  );
  run(process.execPath, [
    npmCli,
    "install",
    "--no-save",
    "--ignore-scripts",
    "--offline",
    "--no-audit",
    "--no-fund",
    join(work, filename),
  ]);
  const installed = join(work, "node_modules/numresolve");
  const metadata = JSON.parse(
    readFileSync(join(installed, "package.json"), "utf8"),
  );
  assert.equal(metadata.name, "numresolve");
  assert.equal(
    metadata.version,
    JSON.parse(readFileSync(join(adapter, "package.json"), "utf8")).version,
  );
  assert.deepEqual(metadata.dependencies ?? {}, {});
  assert.deepEqual(metadata.optionalDependencies ?? {}, {});
  for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "LICENSE-UNICODE"]) {
    assert.deepEqual(
      readFileSync(join(installed, name)),
      readFileSync(join(root, name)),
    );
  }
  assert.deepEqual(
    readFileSync(join(installed, "THIRD-PARTY-NOTICES.txt")),
    readFileSync(join(adapter, "THIRD-PARTY-NOTICES.txt")),
  );
  assert.deepEqual(
    readFileSync(join(installed, "generated/RUST-STDLIB.html")),
    readFileSync(join(root, "licenses/RUST-STDLIB.html")),
  );
  copyFileSync(join(adapter, "tests/api.test.mjs"), join(work, "api.test.mjs"));
  copyFileSync(join(adapter, "tests/contract.mjs"), join(work, "contract.mjs"));
  copyFileSync(join(adapter, "tests/consumer.ts"), join(work, "consumer.ts"));
  copyFileSync(
    join(adapter, "tests/tsconfig.json"),
    join(work, "tsconfig.json"),
  );
  run(process.execPath, ["--test", "api.test.mjs"], work, {
    ...process.env,
    NUMRESOLVE_FIXTURES: fixtures,
    NUMRESOLVE_CONTRACTS: contracts,
  });
  run(process.execPath, [
    join(adapter, "node_modules/typescript/bin/tsc"),
    "-p",
    "tsconfig.json",
  ]);
  if (!process.argv.includes("--skip-browser"))
    await testBrowser(installed, paths);
  const output = process.env.NUMRESOLVE_PACKAGE_OUT;
  if (output) {
    mkdirSync(output, { recursive: true });
    copyFileSync(join(work, filename), join(output, filename));
  }
  console.log(
    `Packed npm tarball: ${size} bytes; installed API, types and package contents verified.`,
  );
} finally {
  rmSync(work, { recursive: true, force: true });
}
