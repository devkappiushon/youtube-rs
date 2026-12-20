import { signup } from "./signup.js";
export { SitePresence } from './presence.js';

const REPO = 'manish0467/youtube-rs';
const CACHE_SECONDS = 600;

const TARGETS = {
  windows: 'youtube-rs-setup-x86_64.exe',
  'windows-zip': 'youtube-rs-windows-x86_64.zip',
  macos: 'youtube-rs-macos-arm64.dmg',
  'macos-zip': 'youtube-rs-macos-arm64.zip',
  linux: 'youtube-rs-linux-x86_64.AppImage',
  'linux-deb': 'youtube-rs-linux-x86_64.deb',
  'linux-tar': 'youtube-rs-linux-x86_64.tar.gz',
  checksums: 'SHA256SUMS.txt',
};

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    if (request.method === "POST" && ["/api/activity", "/api/signup"].includes(url.pathname)) {
      const size = Number(request.headers.get("Content-Length"));
      if (!size || size > 1024) return new Response(null, {status: 413});
      try {
        if (url.pathname === "/api/signup") return await signup(request, env);
        if (request.headers.has("Origin") || request.headers.get("X-App-Activity") !== "1")
          return new Response(null, {status: 403});
        if (!(await env.APP_LIMIT.limit({key: request.headers.get("CF-Connecting-IP") || "local"})).success)
          return new Response(null, {status: 429});
        const id = await request.text();
        if (!/^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/.test(id))
          return new Response(null, {status: 400});
        return env.PRESENCE.getByName("desktop").fetch(request.url, {method: "POST", body: id});
      } catch {
        return new Response(null, {status: 503});
      }
    }
    if (request.method !== "GET" && request.method !== "HEAD")
      return new Response("Method not allowed", {status: 405});
    if (url.pathname === "/api/presence")
      return env.PRESENCE.getByName("desktop").fetch(request.url);
    if (url.pathname === "/api/signup" || url.pathname === "/api/activity")
      return new Response(null, {status: 405});
    // Do not expose draft or private releases through a public endpoint.
    if (env.COMING_SOON !== 'false') {
      if (url.pathname === '/api/latest') return Response.json(null);
      if (/^\/download(?:\/|$)/.test(url.pathname)) return Response.redirect(url.origin + '/#release', 302);
    }
    try {
      if (url.pathname === '/api/latest') return await latestJson(env, ctx);
      const m = url.pathname.match(/^\/download(?:\/(windows|windows-zip|macos|macos-zip|linux|linux-deb|linux-tar|checksums))?\/?$/);
      if (m) return await streamAsset(m[1] || detectOs(request), request, env, ctx);
    } catch (err) {
      console.error(`${url.pathname}: ${err}`);
      return new Response('The download is not available right now. Try again in a few minutes.', {
        status: 503,
        headers: { 'content-type': 'text/plain; charset=utf-8', 'retry-after': '120' },
      });
    }
    return env.ASSETS.fetch(request);
  },
};

function detectOs(request) {
  const ua = (request.headers.get('user-agent') || '').toLowerCase();
  if (ua.includes('mac os') || ua.includes('macintosh')) return 'macos';
  if (ua.includes('linux') && !ua.includes('android')) return 'linux';
  return 'windows';
}

function ghHeaders(env) {
  const h = {
    accept: 'application/vnd.github+json',
    'user-agent': 'youtube-rs-site',
  };
  // Optional GITHUB_TOKEN secret lets the Worker serve releases even while the repo is private.
  if (env && env.GITHUB_TOKEN) {
    h.authorization = `Bearer ${env.GITHUB_TOKEN}`;
  }
  return h;
}

async function latest(env, ctx) {
  const cache = caches.default;
  const key = new Request('https://cache.internal/youtube-rs/latest-release-v1');
  const hit = await cache.match(key);
  if (hit) return hit.json();

  const res = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=1`, {
    headers: ghHeaders(env),
  });
  if (!res.ok) {
    if (res.status === 404) return null;
    throw new Error(`GitHub API returned ${res.status}`);
  }
  const list = await res.json();
  const rel = Array.isArray(list) ? list[0] : null;
  if (!rel || !rel.tag_name) return null;

  const assets = {};
  for (const [keyName, fileName] of Object.entries(TARGETS)) {
    const found = (rel.assets || []).find((a) => a.name === fileName);
    if (found) {
      assets[keyName] = {
        name: found.name,
        size: found.size || null,
        apiUrl: found.url,
        browserUrl: found.browser_download_url,
      };
    }
  }

  const data = {
    tag: rel.tag_name,
    version: rel.tag_name.replace(/^v/, ''),
    published: rel.published_at || null,
    prerelease: Boolean(rel.prerelease),
    notes: plainNotes(rel.body),
    assets,
  };

  ctx.waitUntil(
    cache.put(
      key,
      new Response(JSON.stringify(data), {
        headers: { 'content-type': 'application/json', 'cache-control': `max-age=${CACHE_SECONDS}` },
      })
    )
  );
  return data;
}

function plainNotes(body) {
  return String(body || '')
    .split('\n')
    .map((line) =>
      line
        .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
        .replace(/https?:\/\/\S+/g, '')
        .replace(/\bby @[\w-]+ in\s*$/i, '')
        .replace(/[*_`#>]/g, '')
        .trim()
    )
    .filter((line) => line && !/^(full changelog|new contributors|what's changed)\b:?/i.test(line) && !/^[-–:]+$/.test(line));
}

async function latestJson(env, ctx) {
  const rel = await latest(env, ctx);
  const body = rel
    ? {
        version: rel.version,
        published: rel.published,
        prerelease: rel.prerelease,
        notes: rel.notes,
        sizes: {
          windows: rel.assets.windows?.size || null,
          macos: rel.assets.macos?.size || null,
          linux: rel.assets.linux?.size || null,
        },
      }
    : null;
  return new Response(JSON.stringify(body), {
    headers: { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'public, max-age=300' },
  });
}

async function streamAsset(target, request, env, ctx) {
  const rel = await latest(env, ctx);
  const asset = rel?.assets?.[target];
  if (!asset) {
    return new Response(`No ${target} build is published yet.`, {
      status: 404,
      headers: { 'content-type': 'text/plain; charset=utf-8' },
    });
  }

  const headers = ghHeaders(env);
  if (env && env.GITHUB_TOKEN) {
    headers.accept = 'application/octet-stream';
  }
  const upstreamUrl = env && env.GITHUB_TOKEN ? asset.apiUrl : asset.browserUrl;
  const upstream = await fetch(upstreamUrl, {
    method: request.method,
    redirect: 'follow',
    headers,
  });
  if (!upstream.ok) {
    throw new Error(`Asset fetch failed (${upstream.status})`);
  }

  const outHeaders = new Headers();
  outHeaders.set('content-type', target === 'checksums' ? 'text/plain; charset=utf-8' : 'application/octet-stream');
  outHeaders.set('content-disposition', `attachment; filename="${asset.name}"`);
  const len = upstream.headers.get('content-length');
  if (len) outHeaders.set('content-length', len);
  outHeaders.set('cache-control', 'public, max-age=3600');
  return new Response(upstream.body, { status: 200, headers: outHeaders });
}
