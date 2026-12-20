import { DurableObject } from "cloudflare:workers";

// A heartbeat renews one random app session. Readers never join the count.
export class SitePresence extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec("CREATE TABLE IF NOT EXISTS active (session TEXT PRIMARY KEY, expires INTEGER NOT NULL)");
  }

  async fetch(request) {
    const now = Date.now();
    if (request.method === "POST") {
      const id = await request.text();
      const expires = now + 100000;
      this.sql.exec("INSERT OR REPLACE INTO active VALUES (?, ?)", id, expires);
      if (await this.ctx.storage.getAlarm() === null) await this.ctx.storage.setAlarm(expires);
      return new Response(null, {status: 204});
    }
    const {count} = this.sql.exec("SELECT COUNT(*) AS count FROM active WHERE expires > ?", now).one();
    return Response.json({count}, {headers: {"Cache-Control": "no-store"}});
  }

  async alarm() {
    this.sql.exec("DELETE FROM active WHERE expires <= ?", Date.now());
    const {next} = this.sql.exec("SELECT MIN(expires) AS next FROM active").one();
    if (next !== null) await this.ctx.storage.setAlarm(next);
  }
}
