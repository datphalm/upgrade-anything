"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");
const { execFileSync } = require("node:child_process");
const { assetName, targets } = require("../npm/lib/platform.js");
const { releaseUrl } = require("../npm/lib/install.js");

function validate(cargo, npm, tag, repository, pyproject) {
  if (cargo.name !== npm.name || cargo.version !== npm.version || tag !== `v${cargo.version}`) {
    throw new Error("Release tag, Cargo package, and npm package versions/names must match.");
  }
  if (cargo.license !== "MIT OR Apache-2.0" || cargo.license !== npm.license) {
    throw new Error("Cargo and npm packages must carry the dual MIT OR Apache-2.0 license.");
  }
  const url = `https://github.com/${repository}`;
  if (cargo.repository !== url || npm.repository?.url !== url) {
    throw new Error("Set both repository URLs to the release repository before tagging.");
  }
  if (pyproject !== undefined) {
    const name = /^name = "([^"]+)"$/m.exec(pyproject)?.[1];
    const pythonUrl = /^Repository = "([^"]+)"$/m.exec(pyproject)?.[1];
    if (name !== cargo.name || pythonUrl !== url) {
      throw new Error("Set the pyproject.toml name and Repository URL to match the release.");
    }
  }
  releaseUrl(npm);
}

function stage(target, input, directory) {
  const asset = assetName(target);
  if (fs.statSync(input).size === 0) throw new Error(`Empty release binary: ${input}`);
  fs.mkdirSync(directory, { recursive: true });
  const destination = path.join(directory, asset);
  fs.copyFileSync(input, destination);
  fs.chmodSync(destination, 0o755);
  return destination;
}

function checksums(directory) {
  const expected = targets.map(assetName).sort();
  const actual = fs.readdirSync(directory).filter((name) => name !== "SHA256SUMS").sort();
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error("Release must contain exactly one binary for each of the five supported targets.");
  }
  const lines = expected.map((name) => {
    const binary = fs.readFileSync(path.join(directory, name));
    if (!binary.length) throw new Error(`Empty release binary: ${name}`);
    return `${createHash("sha256").update(binary).digest("hex")}  ${name}\n`;
  });
  fs.writeFileSync(path.join(directory, "SHA256SUMS"), lines.join(""));
}

function main([command, ...args]) {
  if (command === "validate" && args.length === 2) {
    const root = path.join(__dirname, "..");
    const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--locked", "--no-deps",
      "--format-version", "1"], { cwd: root, encoding: "utf8" }));
    const cargo = metadata.packages.find((item) => item.name === "upgrade-anything");
    const pyproject = fs.readFileSync(path.join(root, "pyproject.toml"), "utf8");
    return validate(cargo, require("../npm/package.json"), ...args, pyproject);
  }
  if (command === "stage" && args.length === 3) return stage(...args);
  if (command === "checksums" && args.length === 1) return checksums(...args);
  throw new Error("Usage: release.cjs validate <tag> <owner/repo> | stage <target> <binary> <dir> | checksums <dir>");
}

if (require.main === module) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

module.exports = { validate, stage, checksums };
