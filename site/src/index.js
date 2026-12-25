import { releases } from "./releases.js";
import { signup } from "./signup.js";
export { SitePresence } from './presence.js';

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
    if (["/api/latest", "/api/downloads.svg"].includes(url.pathname) || /^\/download(?:\/|$)/.test(url.pathname))
      return releases(request, env, ctx);
    return env.ASSETS.fetch(request);
  },
};
