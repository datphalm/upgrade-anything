"use strict";

async function download(url, limit, fetcher = fetch) {
  for (let redirects = 0; redirects <= 5; redirects += 1) {
    if (new URL(url).protocol !== "https:") {
      throw new Error("Release downloads require HTTPS.");
    }
    const response = await fetcher(url, {
      redirect: "manual",
      signal: AbortSignal.timeout(60_000),
      headers: { "User-Agent": "upgrade-anything-npm" },
    });
    if ([301, 302, 303, 307, 308].includes(response.status)) {
      const location = response.headers.get("location");
      await response.body?.cancel();
      if (!location) throw new Error("Release redirect has no location.");
      url = new URL(location, url).href;
      continue;
    }
    if (!response.ok) {
      await response.body?.cancel();
      throw new Error(`Release download returned HTTP ${response.status}: ${url}`);
    }
    return readBody(response, limit);
  }
  throw new Error("Too many release download redirects.");
}

async function readBody(response, limit) {
  const chunks = [];
  let size = 0;
  if (!response.body) throw new Error("Release download has no body.");
  for await (const chunk of response.body) {
    size += chunk.length;
    if (size > limit) throw new Error("Release download exceeds the size limit.");
    chunks.push(chunk);
  }
  return Buffer.concat(chunks);
}

module.exports = { download };
