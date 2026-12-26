export const sessionId = /^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/;
const version = /^\d{1,4}\.\d{1,4}\.\d{1,4}(?:-(?:beta|rc)\.\d{1,4}(?:\.playback\.\d{1,4})?)?$/;
const utcDay = now => new Date(now).toISOString().slice(0, 10);

export async function recordUsage(request, db) {
  const data = await request.json().catch(() => null);
  if (!data || Object.keys(data).length !== 3 ||
      typeof data.id !== "string" || !sessionId.test(data.id) ||
      !["linux", "macos", "windows"].includes(data.os) ||
      typeof data.version !== "string" || !version.test(data.version))
    return new Response(null, {status: 400});

  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode("rsht-install:" + data.id));
  const digest = Array.from(new Uint8Array(hash), b => b.toString(16).padStart(2, "0")).join("");
  const day = utcDay(Date.now());
  // D1 batches commit atomically. Count before updating last_day so restarts
  // and retries have no effect on the daily totals.
  await db.batch([
    db.prepare(`INSERT INTO usage_daily(day, new_installs, returning_installs)
      SELECT ?1, i.digest IS NULL, i.digest IS NOT NULL
      FROM (SELECT 1) LEFT JOIN usage_installations i ON i.digest=?2
      WHERE i.last_day IS NULL OR i.last_day < ?1
      ON CONFLICT(day) DO UPDATE SET new_installs=new_installs+excluded.new_installs,
        returning_installs=returning_installs+excluded.returning_installs`).bind(day, digest),
    db.prepare(`INSERT INTO usage_installations(digest, last_day, os, version) VALUES (?,?,?,?)
      ON CONFLICT(digest) DO UPDATE SET last_day=excluded.last_day, os=excluded.os, version=excluded.version
      WHERE last_day <= excluded.last_day`).bind(digest, day, data.os, data.version),
  ]);
  return new Response(null, {status: 204});
}

export function expireUsage(db) {
  return db.prepare("DELETE FROM usage_installations WHERE last_day <= date('now','-90 days')").run();
}

export function savePeak(db, day, count) {
  return db.prepare(`INSERT INTO usage_daily(day, peak_sessions) VALUES (?,?)
    ON CONFLICT(day) DO UPDATE SET peak_sessions=max(peak_sessions,excluded.peak_sessions)`)
    .bind(day, count).run();
}
