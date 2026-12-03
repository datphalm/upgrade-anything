#!/usr/bin/env node
"use strict";

const path = require("node:path");
const { spawnSync } = require("node:child_process");
const { binaryName } = require("../lib/platform.js");

const binary = path.join(__dirname, "..", "vendor", binaryName());
const result = spawnSync(binary, process.argv.slice(2), { stdio: "inherit" });
if (result.error) {
  console.error(`upgrade-anything: could not run the native binary: ${result.error.message}`);
  console.error("Reinstall upgrade-anything with npm lifecycle scripts enabled.");
  process.exit(1);
}
if (result.signal) process.kill(process.pid, result.signal);
else process.exit(result.status ?? 1);
