"use strict";

const platforms = Object.freeze({
  "linux-x64": "x86_64-unknown-linux-gnu",
  "linux-arm64": "aarch64-unknown-linux-gnu",
  "darwin-x64": "x86_64-apple-darwin",
  "darwin-arm64": "aarch64-apple-darwin",
  "win32-x64": "x86_64-pc-windows-msvc",
});

function targetFor(platform = process.platform, arch = process.arch) {
  const target = platforms[`${platform}-${arch}`];
  if (!target) {
    throw new Error(`Unsupported platform: ${platform}/${arch}; build from source with Cargo.`);
  }
  return target;
}

function assetName(target) {
  if (!Object.values(platforms).includes(target)) {
    throw new Error(`Unsupported release target: ${target}`);
  }
  return `upgrade-anything-${target}${target.includes("windows") ? ".exe" : ""}`;
}

function binaryName(platform = process.platform) {
  return `upgrade-anything${platform === "win32" ? ".exe" : ""}`;
}

module.exports = { targetFor, assetName, binaryName, targets: Object.values(platforms).sort() };
