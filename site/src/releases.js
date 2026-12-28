const REPO = 'manish0467/youtube-rs';
const CACHE_SECONDS = 600;

const TARGETS = {
  source: "rsht-source.tar.gz",
  "mac-notices": "rsht-macos-additional-notices.tar.gz",
  "checksums-mac": "rsht-macos-additional-notices.tar.gz.sha256",
  windows: 'youtube-rs-setup-x86_64.exe',
  'windows-zip': 'youtube-rs-windows-x86_64.zip',
  macos: 'youtube-rs-macos-arm64.dmg',
  'macos-zip': 'youtube-rs-macos-arm64.zip',
  linux: 'youtube-rs-linux-x86_64.AppImage',
  'linux-deb': 'youtube-rs-linux-x86_64.deb',
  'linux-tar': 'youtube-rs-linux-x86_64.tar.gz',
  'checksums-extra': 'SHA256SUMS-linux-extra.txt',
  checksums: 'SHA256SUMS.txt',
};

function detectOs(request) {
  const ua = (request.headers.get('user-agent') || '').toLowerCase();
  if (ua.includes('mac os') || ua.includes('macintosh')) return 'macos';
  if (ua.includes('linux') && !ua.includes('android')) return 'linux';
  return 'windows';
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

// Only public GitHub assets are eligible. Never attach repository credentials.
function isPackage(key) {
  return key !== "source" && key !== "mac-notices" && !key.startsWith("checksums");
}

export function catalog(rows) {
  const result = {stable: null, beta: null, downloads: 0};
  for (const row of rows) {
    const tag = row.tag_name;
    if (row.draft || !/^v\d+\.\d+\.\d+(?:-(?:beta|rc)\.\d+(?:\.playback\.\d+)?)?$/.test(tag)) continue;
    const channel = row.prerelease ? "beta" : "stable";
    if (row.prerelease !== tag.includes("-")) continue;
    const version = tag.slice(1);
    const targets = {...TARGETS,
      "linux-arch": `youtube-rs-bin-${version.replace("-", "")}-1-x86_64.pkg.tar.zst`,
      "linux-rpm": `youtube-rs-${version.replace("-", ".")}-1.x86_64.rpm`,
    };
    const assets = {};
    for (const [target, name] of Object.entries(targets)) {
      const file = row.assets?.find(a => a.name === name && a.state === "uploaded" && a.size > 0);
      if (!file) continue;
      assets[target] = {name, size: file.size, url: `https://github.com/${REPO}/releases/download/${tag}/${name}`};
      if (isPackage(target)) result.downloads += file.download_count || 0;
    }
    if (!assets.checksums || !Object.keys(assets).some(isPackage)) continue;
    const previous = result[channel];
    if (!previous || row.published_at > previous.published) {
      result[channel] = {tag, version, published: row.published_at, prerelease: row.prerelease,
        notes: plainNotes(row.body), assets};
    }
  }
  return result;
}

async function publicCatalog(origin, ctx) {
  const key = new Request(origin + "/api/release-cache-v3");
  const cached = await caches.default.match(key);
  if (cached) return cached.json();
  const rows = [];
  for (let page = 1; ; page++) {
    const response = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=100&page=${page}`, {
      headers: {"User-Agent": "youtube-rs-site", Accept: "application/vnd.github+json"},
      signal: AbortSignal.timeout(8000),
    });
    if (response.status === 404) break;
    if (!response.ok) throw new Error("Release feed unavailable");
    const list = await response.json();
    rows.push(...list);
    if (list.length < 100) break;
  }
  const data = catalog(rows);
  ctx.waitUntil(caches.default.put(key, Response.json(data, {headers: {"Cache-Control": `public, max-age=${CACHE_SECONDS}`}})));
  return data;
}

function badge(count) {
  const label = count == null ? "offline" : count.toLocaleString("en-US");
  const width = Math.max(56, label.length * 8 + 14);
  return new Response(`<svg xmlns="http://www.w3.org/2000/svg" width="${84+width}" height="22" role="img" aria-label="Downloads ${label}">
    <rect width="100%" height="22" rx="4" fill="#30343b"/><path fill="#b7351c" d="M84 0h${width-4}q4 0 4 4v14q0 4-4 4H84Z"/>
    <g fill="white" font-family="Verdana,sans-serif" font-size="11" text-anchor="middle"><text x="42" y="15">downloads</text><text x="${84+width/2}" y="15">${label}</text></g></svg>`,
    {headers: {"Content-Type": "image/svg+xml", "Cache-Control": "public, max-age=300"}});
}

export async function releases(request, env, ctx) {
  const url = new URL(request.url);
  let data = null;
  if (env.COMING_SOON === "false") {
    try { data = await publicCatalog(url.origin, ctx); }
    catch {
      if (url.pathname === "/api/downloads.svg") return badge(null);
      return new Response("Release information temporarily unavailable.", {status: 503, headers: {"Retry-After":"120"}});
    }
  }
  const channel = url.searchParams.get("channel") || "latest";
  if (!["latest", "stable", "beta"].includes(channel)) return new Response(null, {status: 400});
  const rel = channel === "latest" ? data?.stable || data?.beta : data?.[channel];
  if (url.pathname === "/api/downloads.svg") return badge(rel ? data.downloads : null);
  if (url.pathname === "/api/latest") {
    const sizes = Object.fromEntries(["windows","macos","linux"].map(k => [k, rel?.assets[k]?.size ?? null]));
    return Response.json(rel ? {...rel, sizes, ...data} : null);
  }
  if (!data?.stable && !data?.beta) return Response.redirect(url.origin + "/#release", 302);
  const target = url.pathname.split("/")[2] || detectOs(request);
  if (!/^\/download(?:\/[a-z-]+)?\/?$/.test(url.pathname) || !rel || !Object.hasOwn(rel.assets, target))
    return new Response("Build unavailable for this channel.", {status: 404});
  return Response.redirect(rel.assets[target].url, 302);
}
