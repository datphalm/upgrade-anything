"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");

function temporary(t) {
  const parent = path.join(__dirname, "..", "..", "target");
  fs.mkdirSync(parent, { recursive: true });
  const directory = fs.mkdtempSync(path.join(parent, "packaging test-"));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  return directory;
}

function checksum(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

const metadata = {
  name: "upgrade-anything", version: "0.1.0", license: "MIT OR Apache-2.0",
  repository: { type: "git", url: "https://github.com/example/upgrade-anything" },
};

module.exports = { temporary, checksum, metadata };
