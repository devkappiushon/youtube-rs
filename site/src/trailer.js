// Some static asset servers ignore Range. Limit the fallback to the two small
// packaged videos, and pass through any native partial response unchanged.
export async function trailer(request, assets) {
  const file = await assets.fetch(request);
  if (file.status !== 200) return file;
  const headers = new Headers(file.headers);
  headers.set("Accept-Ranges", "bytes");
  const size = Number(headers.get("Content-Length"));
  const range = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get("Range") || "");
  if (request.method !== "GET" || !size || !range || !(range[1] || range[2]) ||
      (request.headers.has("If-Range") && request.headers.get("If-Range") !== headers.get("ETag")))
    return new Response(file.body, {headers});

  const start = range[1] ? Number(range[1]) : Math.max(0, size - Number(range[2]));
  const end = range[1] && range[2] ? Math.min(size - 1, Number(range[2])) : size - 1;
  if (start > end) {
    await file.body?.cancel();
    return new Response(null, {status: 416, headers: {"Content-Range": "bytes */" + size}});
  }
  headers.set("Content-Range", `bytes ${start}-${end}/${size}`);
  headers.set("Content-Length", String(end - start + 1));
  const body = start === 0 && end === size - 1
    ? file.body
    : (await file.arrayBuffer()).slice(start, end + 1);
  return new Response(body, {status: 206, headers});
}
