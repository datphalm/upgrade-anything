'use strict';

function github(token, base = 'https://api.github.com') {
  if (!token) throw new Error('A GitHub token is required');
  const origin = new URL(base);
  if (origin.href !== 'https://api.github.com/' &&
      !(origin.protocol === 'http:' && origin.hostname === '127.0.0.1' && origin.pathname === '/')) {
    throw new Error('Unsupported API origin');
  }
  return async (method, resource, body) => {
    if (!resource.startsWith('/repos/') || resource.includes('..')) throw new Error('Invalid API resource');
    const response = await fetch(new URL(resource, origin), {
      method, redirect: 'error', signal: AbortSignal.timeout(15000),
      headers: {authorization: `Bearer ${token}`, accept: 'application/vnd.github+json',
        'content-type': 'application/json', 'x-github-api-version': '2022-11-28'},
      ...(body ? {body: JSON.stringify(body)} : {}),
    });
    if (!response.ok) {
      await response.body?.cancel();
      throw new Error(`GitHub API ${method} failed (${response.status})`);
    }
    const chunks = [];
    let size = 0;
    for await (const chunk of response.body) {
      size += chunk.length;
      if (size > 2 * 1024 * 1024) throw new Error('GitHub API response too large');
      chunks.push(chunk);
    }
    return JSON.parse(Buffer.concat(chunks).toString('utf8'));
  };
}

async function pages(api, resource, key) {
  const entries = [];
  for (let page = 1; page <= 20; page++) {
    const response = await api('GET', `${resource}?per_page=100&page=${page}`);
    const items = key ? response[key] : response;
    if (!Array.isArray(items) || items.length > 100) throw new Error('Invalid GitHub API page');
    entries.push(...items);
    if (items.length < 100) return entries;
  }
  throw new Error('GitHub API pagination limit reached');
}

module.exports = {github, pages};
