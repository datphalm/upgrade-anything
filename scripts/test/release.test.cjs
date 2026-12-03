"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const { validate, stage, checksums } = require("../release.cjs");
const { assetName, targets, targetFor } = require("../../npm/lib/platform.js");
const { install } = require("../../npm/lib/install.js");
const { temporary, checksum, metadata } = require("../../npm/test/support.js");

test("release validation requires matching tag, Cargo/npm versions, license and repository", () => {
  const cargo = { ...metadata, repository: metadata.repository.url };
  assert.doesNotThrow(() => validate(cargo, metadata, "v0.1.0", "example/upgrade-anything"));
  for (const [modified, tag, repository] of [
    [{ ...cargo, version: "0.2.0" }, "v0.1.0", "example/upgrade-anything"],
    [{ ...cargo, name: "other" }, "v0.1.0", "example/upgrade-anything"],
    [cargo, "v0.2.0", "example/upgrade-anything"],
    [cargo, "v0.1.0", "other/upgrade-anything"],
    [{ ...cargo, license: "MIT" }, "v0.1.0", "example/upgrade-anything"],
  ]) assert.throws(() => validate(modified, metadata, tag, repository));
  const placeholder = { ...metadata, repository: { url: "https://github.com/OWNER/upgrade-anything" } };
  assert.throws(() => validate({ ...cargo, repository: placeholder.repository.url }, placeholder,
    "v0.1.0", "OWNER/upgrade-anything"), /placeholder/);
});

test("release validation checks the Python wheel's name and repository URL", () => {
  const cargo = { ...metadata, repository: metadata.repository.url };
  const pyproject = (name, owner) =>
    `[project]
name = "${name}"

[project.urls]
Repository = "https://github.com/${owner}/upgrade-anything"
`;
  assert.doesNotThrow(() => validate(cargo, metadata, "v0.1.0", "example/upgrade-anything",
    pyproject("upgrade-anything", "example")));
  assert.throws(() => validate(cargo, metadata, "v0.1.0", "example/upgrade-anything",
    pyproject("upgrade-anything", "OWNER")), /pyproject/);
  assert.throws(() => validate(cargo, metadata, "v0.1.0", "example/upgrade-anything",
    pyproject("other", "example")), /pyproject/);
});

test("five release assets produce a deterministic manifest accepted by the npm installer", async (t) => {
  const root = temporary(t);
  const directory = path.join(root, "dist");
  const input = path.join(root, "binary");
  for (const target of [...targets].reverse()) {
    fs.writeFileSync(input, `binary fixture ${target}`);
    assert.equal(path.basename(stage(target, input, directory)), assetName(target));
  }
  checksums(directory);
  const manifest = fs.readFileSync(path.join(directory, "SHA256SUMS"), "utf8");
  const names = targets.map(assetName).sort();
  assert.equal(manifest, names.map((name) =>
    `${checksum(fs.readFileSync(path.join(directory, name)))}  ${name}\n`).join(""));
  checksums(directory);
  assert.equal(fs.readFileSync(path.join(directory, "SHA256SUMS"), "utf8"), manifest);
  const target = targetFor("linux", "x64");
  const installed = await install({ metadata, directory: path.join(root, "vendor"),
    platform: "linux", arch: "x64", fetcher: async (url) =>
      new Response(fs.readFileSync(path.join(directory, new URL(url).pathname.split("/").pop()))) });
  assert.deepEqual(fs.readFileSync(installed), fs.readFileSync(path.join(directory, assetName(target))));
});

test("release checks reject missing, extra and empty binaries", (t) => {
  const directory = temporary(t);
  assert.throws(() => checksums(directory), /exactly one binary/);
  for (const target of targets) fs.writeFileSync(path.join(directory, assetName(target)), "binary");
  fs.writeFileSync(path.join(directory, "unexpected"), "extra");
  assert.throws(() => checksums(directory), /exactly one binary/);
  fs.unlinkSync(path.join(directory, "unexpected"));
  fs.writeFileSync(path.join(directory, assetName(targets[0])), "");
  assert.throws(() => checksums(directory), /Empty release binary/);
  assert.equal(fs.existsSync(path.join(directory, "SHA256SUMS")), false);
  const empty = path.join(directory, "empty");
  fs.writeFileSync(empty, "");
  assert.throws(() => stage(targets[0], empty, path.join(directory, "out")), /Empty release binary/);
});
