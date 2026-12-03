"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const { install, expectedChecksum, releaseUrl } = require("../lib/install.js");
const { assetName, binaryName, targetFor } = require("../lib/platform.js");
const { temporary, checksum, metadata } = require("./support.js");

test("installs the exact version and checksum-verified asset for all five platforms", async (t) => {
  if (process.platform !== "win32") {
    const previous = process.umask(0o077);
    t.after(() => process.umask(previous));
  }
  for (const [platform, arch, target] of [
    ["linux", "x64", "x86_64-unknown-linux-gnu"],
    ["linux", "arm64", "aarch64-unknown-linux-gnu"],
    ["darwin", "x64", "x86_64-apple-darwin"],
    ["darwin", "arm64", "aarch64-apple-darwin"],
    ["win32", "x64", "x86_64-pc-windows-msvc"],
  ]) {
    await t.test(`${platform}/${arch}`, async (t) => {
      assert.equal(targetFor(platform, arch), target);
      const directory = path.join(temporary(t), "vendor with spaces");
      const binary = Buffer.from(`native binary fixture ${target}`);
      const asset = assetName(target);
      const requests = [];
      const fetcher = async (url, options) => {
        requests.push(url);
        assert.equal(options.redirect, "manual");
        assert.ok(options.signal instanceof AbortSignal);
        return new Response(url.endsWith("/SHA256SUMS")
          ? `${checksum(binary)}  ${asset}\r\n` : binary);
      };
      const installed = await install({ metadata, directory, platform, arch, fetcher });
      const base = "https://github.com/example/upgrade-anything/releases/download/v0.1.0";
      assert.deepEqual(requests, [`${base}/SHA256SUMS`, `${base}/${asset}`]);
      assert.deepEqual(fs.readFileSync(installed), binary);
      assert.equal(path.basename(installed), binaryName(platform));
      assert.deepEqual(fs.readdirSync(directory), [binaryName(platform)]);
      if (process.platform !== "win32") assert.equal(fs.statSync(installed).mode & 0o777, 0o755);
    });
  }
});

test("installs an explicitly selected local binary without requesting a release", async (t) => {
  const parent = temporary(t);
  const source = path.join(parent, "local upgrade-anything");
  const directory = path.join(parent, "vendor");
  const binary = Buffer.from("trusted local binary");
  fs.writeFileSync(source, binary);
  const installed = await install({
    metadata: { ...metadata, repository: { url: "https://github.com/OWNER/upgrade-anything" } },
    directory,
    binaryPath: source,
    fetcher: () => assert.fail("local installation must not request a release"),
  });
  assert.equal(installed, path.join(directory, binaryName()));
  assert.deepEqual(fs.readFileSync(installed), binary);
  assert.deepEqual(fs.readdirSync(directory), [binaryName()]);
  if (process.platform !== "win32") assert.equal(fs.statSync(installed).mode & 0o777, 0o755);
});

test("a local binary must be a non-empty regular file", async (t) => {
  const parent = temporary(t);
  const empty = path.join(parent, "empty");
  fs.writeFileSync(empty, "");
  await assert.rejects(install({ metadata, directory: path.join(parent, "vendor"), binaryPath: empty }),
    /non-empty regular file/);
  await assert.rejects(install({ metadata, directory: path.join(parent, "vendor"),
    binaryPath: path.join(parent, "missing") }));
  assert.equal(fs.existsSync(path.join(parent, "vendor")), false);
});

test("checksum mismatch fails without replacing an existing binary", async (t) => {
  const directory = temporary(t);
  const destination = path.join(directory, "upgrade-anything");
  fs.writeFileSync(destination, "previous verified binary");
  const asset = assetName(targetFor("linux", "x64"));
  const fetcher = async (url) => new Response(url.endsWith("/SHA256SUMS")
    ? `${checksum("original")}  ${asset}\n` : "tampered");
  await assert.rejects(install({ metadata, directory, platform: "linux", arch: "x64", fetcher }),
    /SHA-256 checksum mismatch/);
  assert.equal(fs.readFileSync(destination, "utf8"), "previous verified binary");
  assert.deepEqual(fs.readdirSync(directory), ["upgrade-anything"]);
});

test("a missing or duplicate checksum fails before the binary is downloaded", async (t) => {
  const directory = path.join(temporary(t), "vendor");
  for (const manifest of ["", "bad checksum", `${"a".repeat(64)}  other-binary\n`]) {
    let requests = 0;
    const fetcher = async () => { requests += 1; return new Response(manifest); };
    await assert.rejects(install({ metadata, directory, platform: "linux", arch: "x64", fetcher }),
      /Missing, invalid, or duplicate/);
    assert.equal(requests, 1);
    assert.equal(fs.existsSync(directory), false);
  }
  const entry = `${"a".repeat(64)}  app`;
  assert.throws(() => expectedChecksum(`${entry}\n${entry}\n`, "app"), /duplicate/);
  assert.throws(() => expectedChecksum(`${"x".repeat(64)}  app`, "app"), /invalid/);
});

test("unsupported platforms and invalid release metadata fail before any network request", async (t) => {
  const directory = temporary(t);
  const fetcher = () => assert.fail("must not fetch an unsupported release");
  for (const [platform, arch] of [["win32", "arm64"], ["linux", "ia32"], ["freebsd", "x64"]]) {
    await assert.rejects(install({ metadata, directory, platform, arch, fetcher }), /Unsupported platform/);
  }
  assert.throws(() => assetName("../../escape"), /Unsupported release target/);
  assert.throws(() => releaseUrl({ ...metadata, version: "../latest" }), /Invalid package release version/);
  assert.throws(() => releaseUrl({ ...metadata, repository: { url: "https://github.com/OWNER/upgrade-anything" } }),
    /placeholder/);
  assert.throws(() => releaseUrl({ ...metadata, repository: { url: "http://example.test/repo" } }), /HTTPS GitHub/);
  assert.deepEqual(fs.readdirSync(directory), []);
});

test("download failures and empty assets never leave an executable", async (t) => {
  const directory = path.join(temporary(t), "vendor");
  const asset = assetName(targetFor("linux", "x64"));
  const options = { metadata, directory, platform: "linux", arch: "x64" };
  await assert.rejects(install({ ...options, fetcher: async () => new Response("missing", { status: 404 }) }),
    /HTTP 404/);
  await assert.rejects(install({ ...options, fetcher: async (url) => new Response(url.endsWith("/SHA256SUMS")
    ? `${checksum("")}  ${asset}\n` : "") }), /binary is empty/);
  await assert.rejects(install({ ...options, fetcher: async () => { throw new Error("connection failed"); } }),
    /connection failed/);
  assert.equal(fs.existsSync(directory), false);
});
