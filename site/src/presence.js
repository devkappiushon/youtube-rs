import { savePeak } from "./usage.js";
import { DurableObject } from "cloudflare:workers";

// A heartbeat renews one random app session. Readers never join the count.
export class SitePresence extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.peak = 0;
    this.sql.exec("CREATE TABLE IF NOT EXISTS active (session TEXT PRIMARY KEY, expires INTEGER NOT NULL)");
  }

  async fetch(request) {
    const now = Date.now();
    if (request.method === "POST") {
      const id = await request.text();
      const expires = now + 100000;
      this.sql.exec("INSERT OR REPLACE INTO active VALUES (?, ?)", id, expires);
      if (await this.ctx.storage.getAlarm() === null) await this.ctx.storage.setAlarm(expires);
      // Only write new peaks to D1. A cold start can repeat a smaller
      // sample, which the database merges with max().
      const day = new Date(now).toISOString().slice(0, 10);
      if (day !== this.day) {
        this.day = day;
        this.peak = 0;
      }
      const count = this.count(now);
      if (count > this.peak) {
        this.peak = count;
        this.ctx.waitUntil(savePeak(this.env.WAITLIST, day, count).catch(() => {
          if (this.day === day && this.peak === count) this.peak = 0;
        }));
      }
      return new Response(null, {status: 204});
    }
    const count = this.count(now);
    return Response.json({count}, {headers: {"Cache-Control": "no-store"}});
  }

  count(now) {
    return this.sql.exec("SELECT COUNT(*) AS count FROM active WHERE expires > ?", now).one().count;
  }

  async alarm() {
    this.sql.exec("DELETE FROM active WHERE expires <= ?", Date.now());
    const {next} = this.sql.exec("SELECT MIN(expires) AS next FROM active").one();
    if (next !== null) await this.ctx.storage.setAlarm(next);
  }
}
