import { trailer } from "./trailer.js";
import { expireUsage, recordUsage, sessionId } from "./usage.js";
import { releases } from "./releases.js";
import { signup } from "./signup.js";
export { SitePresence } from './presence.js';

export default {
  async scheduled(_event, env) {
    await expireUsage(env.WAITLIST);
  },
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    if (request.method === "POST" && ["/api/activity", "/api/signup", "/api/usage"].includes(url.pathname)) {
      const size = Number(request.headers.get("Content-Length"));
      if (!size || size > 1024) return new Response(null, {status: 413});
      try {
        if (url.pathname === "/api/signup") return await signup(request, env);
        if (request.headers.has("Origin") || request.headers.get("X-App-Activity") !== "1")
          return new Response(null, {status: 403});
        if (!(await env.APP_LIMIT.limit({key: request.headers.get("CF-Connecting-IP") || "local"})).success)
          return new Response(null, {status: 429});
        if (url.pathname === "/api/usage") return await recordUsage(request, env.WAITLIST);
        const id = await request.text();
        if (!sessionId.test(id))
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
    if (["/api/signup", "/api/activity", "/api/usage"].includes(url.pathname))
      return new Response(null, {status: 405});
    if (["/api/latest", "/api/downloads.svg"].includes(url.pathname) || /^\/download(?:\/|$)/.test(url.pathname))
      return releases(request, env, ctx);
    if (["/rsht-Wide.mp4", "/rsht-Square.mp4"].includes(url.pathname))
      return trailer(request, env.ASSETS);
    return env.ASSETS.fetch(request);
  },
};
