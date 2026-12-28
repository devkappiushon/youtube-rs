import {test} from "node:test";
import assert from "node:assert/strict";
import {catalog, releases} from "./src/releases.js";

const asset = name => ({name, size: 900, state: "uploaded", download_count: 3});
function release(tag, day) {
  return {tag_name:tag, prerelease:tag.includes("-"), published_at:"2026-12-" + String(day).padStart(2,"0") + "T12:00:00Z",
    assets:[asset("youtube-rs-setup-x86_64.exe"), asset("SHA256SUMS.txt")]};
}
const stable = release("v0.5.0", 10);
const beta = release("v0.5.1-beta.4.playback.5", 15);
beta.assets.push(asset("youtube-rs-bin-0.5.1beta.4.playback.5-1-x86_64.pkg.tar.zst"),
                 asset("youtube-rs-0.5.1.beta.4.playback.5-1.x86_64.rpm"));

test("exclude drafts, incomplete releases and unrelated tags, count packages only", () => {
  const data = catalog([beta, {...stable, draft:true}, release("v1.0.0-nightly.12", 22),
    {...release("v1.0.0",22), assets:[]}, stable, release("v0.4.0", 9)]);
  assert.equal(data.downloads,15);
  assert.equal(data.stable.tag,stable.tag_name);
  assert.equal(data.beta.tag,beta.tag_name);
  assert.ok(data.beta.assets["linux-arch"]);
  assert.ok(data.beta.assets["linux-rpm"]);
});

test("preview routes, no private token, stable default and readable fallback", async t => {
  const previous = globalThis.caches;
  globalThis.caches = {default:{match:async()=>null,put:async()=>{}}};
  t.after(()=>{globalThis.caches = previous});
  let rows = [stable,beta];
  t.mock.method(globalThis,"fetch", async (url, options)=>{
    assert.equal(new Headers(options.headers).has("Authorization"),false);
    return rows ? Response.json(rows) : new Response(null,{status:404});
  });
  const get = (path,flag="false")=>releases(new Request("https://example.org"+path),
    {COMING_SOON:flag,GITHUB_TOKEN:"unused"}, {waitUntil(){}});
  assert.equal((await (await get("/api/latest")).json()).tag,stable.tag_name);
  assert.equal((await get("/download/linux-rpm")).status,404);
  assert.match((await get("/download/linux-rpm?channel=beta")).headers.get("location"),/playback\.5-1.x86_64.rpm$/);
  assert.match(await (await get("/api/downloads.svg")).text(),/Downloads 12/);
  assert.equal(await (await get("/api/latest","true")).json(),null);
  rows=[beta];
  assert.equal((await (await get("/api/latest")).json()).tag,beta.tag_name);
  rows=null;
  assert.equal((await get("/download")).headers.get("location"),"https://example.org/#release");
  assert.equal(await (await get("/api/latest")).json(),null);
});

test("source is available alongside packages but never counts as an install", () => {
  const row = release("v0.6.0", 14);
  row.assets.push(asset("rsht-source.tar.gz"), asset("rsht-macos-additional-notices.tar.gz"),
    asset("rsht-macos-additional-notices.tar.gz.sha256"));
  const data = catalog([row]);
  assert.equal(data.downloads, 3);
  assert.ok(data.stable.assets.source.url.endsWith("/v0.6.0/rsht-source.tar.gz"));
  assert.ok(data.stable.assets["mac-notices"].url.endsWith("/rsht-macos-additional-notices.tar.gz"));
  assert.ok(data.stable.assets["checksums-mac"].url.endsWith(".tar.gz.sha256"));
  row.assets.shift();
  assert.equal(catalog([row]).stable, null);
});

import {trailer} from "./src/trailer.js";

test("trailer range fallback lets viewers jump to scenes", async () => {
  const assets = {fetch: async () => new Response("abcde", {headers: {"Content-Length":"5"}})};
  for (const [range,status,expected,body] of [
    ["bytes=0-",206,"bytes 0-4/5","abcde"],
    ["bytes=2-3",206,"bytes 2-3/5","cd"],
    ["bytes=-2",206,"bytes 3-4/5","de"],
    ["bytes=3-99",206,"bytes 3-4/5","de"],
    ["bytes=5-",416,"bytes */5",""],
    ["bytes=1-2,3-4",200,null,"abcde"],
  ]) {
    const response = await trailer(new Request("https://example.org/", {headers:{range}}), assets);
    assert.equal(response.status,status);
    assert.equal(response.headers.get("Content-Range"),expected);
    assert.equal(await response.text(),body);
  }
});
