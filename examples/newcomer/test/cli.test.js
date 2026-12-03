import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const cliPath = fileURLToPath(new URL("../cli.js", import.meta.url));

test("the CLI greets its first argument", () => {
  const result = spawnSync(process.execPath, [cliPath, "Ada"], { encoding: "utf8" });

  assert.equal(result.status, 0);
  assert.equal(result.stdout, "hello Ada\n");
  assert.equal(result.stderr, "");
});
