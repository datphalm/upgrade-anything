"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const test = require("node:test");
const { temporary } = require("./support.js");
const { binaryName } = require("../lib/platform.js");

function launcher(t, withBinary) {
  const directory = path.join(temporary(t), "package with spaces;literal");
  fs.mkdirSync(directory);
  for (const name of ["bin", "lib"]) {
    fs.cpSync(path.join(__dirname, "..", name), path.join(directory, name), { recursive: true });
  }
  if (withBinary) {
    fs.mkdirSync(path.join(directory, "vendor"));
    fs.copyFileSync(process.execPath, path.join(directory, "vendor", binaryName()));
    fs.chmodSync(path.join(directory, "vendor", binaryName()), 0o755);
  }
  return path.join(directory, "bin", "upgrade-anything.js");
}

test("launcher forwards literal arguments, output, and nonzero exit codes", (t) => {
  const command = launcher(t, true);
  const args = ["path with spaces", "semi;colon", 'a"quote', "$(literal)"];
  const output = spawnSync(process.execPath, [command, "-e",
    "process.stdout.write(JSON.stringify(process.argv.slice(1))); process.stderr.write('diagnostic'); process.exit(17)",
    "--", ...args], { encoding: "utf8" });
  assert.equal(output.status, 17);
  assert.deepEqual(JSON.parse(output.stdout), args);
  assert.equal(output.stderr, "diagnostic");
  const success = spawnSync(process.execPath, [command, "-e", "process.exit(0)"]);
  assert.equal(success.status, 0);
});

test("launcher explains a missing postinstall binary and exits nonzero", (t) => {
  const output = spawnSync(process.execPath, [launcher(t, false), "--version"], { encoding: "utf8" });
  assert.equal(output.status, 1);
  assert.equal(output.stdout, "");
  assert.match(output.stderr, /could not run the native binary/);
  assert.match(output.stderr, /lifecycle scripts enabled/);
});

test("launcher propagates native process termination", { skip: process.platform === "win32"
  ? "Windows does not expose POSIX signal exit status" : false }, (t) => {
  const output = spawnSync(process.execPath, [launcher(t, true), "-e",
    "process.kill(process.pid, 'SIGTERM')"]);
  assert.equal(output.status, null);
  assert.equal(output.signal, "SIGTERM");
});
