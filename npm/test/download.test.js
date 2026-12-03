"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { download } = require("../lib/download.js");

test("follows relative and cross-host HTTPS asset redirects", async () => {
  const requests = [];
  const fetcher = async (url) => {
    requests.push(url);
    if (requests.length === 1) return new Response(null, { status: 302, headers: { location: "/asset" } });
    if (requests.length === 2) return new Response(null,
      { status: 307, headers: { location: "https://assets.example.test/binary" } });
    return new Response("payload");
  };
  assert.equal((await download("https://example.test/start", 7, fetcher)).toString(), "payload");
  assert.deepEqual(requests, ["https://example.test/start", "https://example.test/asset",
    "https://assets.example.test/binary"]);
});

test("rejects HTTP URLs and HTTPS downgrades before contacting the insecure host", async () => {
  await assert.rejects(download("http://example.test", 10, () => assert.fail("must require HTTPS")), /HTTPS/);
  let requests = 0;
  await assert.rejects(download("https://example.test", 10, async () => {
    requests += 1;
    return new Response(null, { status: 302, headers: { location: "http://example.test/binary" } });
  }), /HTTPS/);
  assert.equal(requests, 1);
});

test("rejects redirect loops, missing locations, HTTP errors, and oversized bodies", async () => {
  let requests = 0;
  await assert.rejects(download("https://example.test", 10, async () => {
    requests += 1;
    return new Response(null, { status: 302, headers: { location: "/loop" } });
  }), /Too many.*redirects/);
  assert.equal(requests, 6);
  await assert.rejects(download("https://example.test", 10, async () => new Response(null, { status: 302 })),
    /no location/);
  await assert.rejects(download("https://example.test", 10, async () => new Response("error", { status: 503 })),
    /HTTP 503/);
  await assert.rejects(download("https://example.test", 3, async () => new Response("too big")), /size limit/);
  await assert.rejects(download("https://example.test", 3, async () => new Response(null)), /no body/);
});
