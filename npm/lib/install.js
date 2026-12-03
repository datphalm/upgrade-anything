"use strict";

const { createHash } = require("node:crypto");
const fs = require("node:fs/promises");
const path = require("node:path");
const { download } = require("./download.js");
const { assetName, binaryName, targetFor } = require("./platform.js");

function releaseUrl(metadata) {
  const repository = metadata.repository?.url;
  if (!/^https:\/\/github\.com\/[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repository)) {
    throw new Error("Package repository must be an HTTPS GitHub repository URL.");
  }
  if (repository.split("/")[3] === "OWNER") {
    throw new Error("Replace the OWNER repository placeholder before releasing upgrade-anything.");
  }
  if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(metadata.version)) {
    throw new Error("Invalid package release version.");
  }
  return `${repository}/releases/download/v${metadata.version}`;
}

function expectedChecksum(manifest, asset) {
  const matches = manifest.split(/\r?\n/).filter((line) => line.endsWith(`  ${asset}`));
  if (matches.length !== 1 || !/^[a-f0-9]{64}  \S+$/.test(matches[0])) {
    throw new Error(`Missing, invalid, or duplicate SHA-256 checksum for ${asset}.`);
  }
  return matches[0].slice(0, 64);
}

async function install({ metadata, directory, platform = process.platform,
  arch = process.arch, fetcher = fetch, binaryPath }) {
  const target = targetFor(platform, arch);
  const name = binaryName(platform);
  if (binaryPath) return installLocalBinary(binaryPath, directory, name);
  const asset = assetName(target);
  const base = releaseUrl(metadata);
  const checksums = await download(`${base}/SHA256SUMS`, 16 * 1024, fetcher);
  const expected = expectedChecksum(checksums.toString("utf8"), asset);
  const binary = await download(`${base}/${asset}`, 256 * 1024 * 1024, fetcher);
  const actual = createHash("sha256").update(binary).digest("hex");
  if (actual !== expected) throw new Error(`SHA-256 checksum mismatch for ${asset}.`);
  if (binary.length === 0) throw new Error(`Release binary is empty: ${asset}.`);
  return saveBinary(directory, name, binary);
}

async function installLocalBinary(source, directory, name) {
  const details = await fs.stat(source);
  if (!details.isFile() || details.size === 0) {
    throw new Error("UPGRADE_ANYTHING_BINARY must name a non-empty regular file.");
  }
  return stageBinary(directory, name, staged => fs.copyFile(source, staged));
}

async function saveBinary(directory, name, binary) {
  return stageBinary(directory, name, staged => fs.writeFile(staged, binary, { mode: 0o755 }));
}

async function stageBinary(directory, name, write) {
  await fs.mkdir(directory, { recursive: true });
  const temporary = await fs.mkdtemp(path.join(directory, ".install-"));
  const destination = path.join(directory, name);
  try {
    const staged = path.join(temporary, name);
    await write(staged);
    await fs.chmod(staged, 0o755);
    await fs.rename(staged, destination);
    return destination;
  } finally {
    await fs.rm(temporary, { recursive: true, force: true });
  }
}

module.exports = { install, expectedChecksum, releaseUrl };
