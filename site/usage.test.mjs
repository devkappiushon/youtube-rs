import {test} from "node:test";
import assert from "node:assert/strict";
import {DatabaseSync} from "node:sqlite";
import {readFileSync} from "node:fs";
import {recordUsage, expireUsage, savePeak} from "./src/usage.js";

const sql = file => readFileSync(new URL(file, import.meta.url), "utf8");
const first = {id:crypto.randomUUID(), os:"windows", version:"0.5.0-beta.5"};
const submit = (db, data) => recordUsage({json:async()=>data}, db);

function fixture(t) {
  const conn = new DatabaseSync(":memory:");
  t.after(() => conn.close());
  conn.exec(sql("./schema.sql"));
  return {
    conn,
    prepare(query) {
      const stmt = conn.prepare(query);
      return {run:()=>stmt.run(), bind:(...args)=>({run:()=>stmt.run(...args)})};
    },
    batch(statements) {
      conn.exec("BEGIN");
      try {
        for (const stmt of statements) stmt.run();
        conn.exec("COMMIT");
      } catch (error) {
        conn.exec("ROLLBACK");
        throw error;
      }
    },
    report() {
      return Object.fromEntries(conn.prepare(sql("./usage.sql")).all().map(row=>[row.metric,row.value]));
    }
  };
}

test("no extra data, invalid IDs or arbitrary labels", async t => {
  const db = fixture(t);
  for (const bad of [null, {}, {...first,email:"private@example.org"}, {...first,os:"other"},
    {...first,id:"person"}, {...first,version:"private"}])
    assert.equal((await submit(db, bad)).status,400);
  assert.equal(db.report()["Active today"],0);
});

test("count installations once a day, including updates and returning users", async t=>{
  const db = fixture(t);
  const now = Date.now();
  const clock = t.mock.method(Date, "now", ()=>now - 86400000);
  await submit(db, first);
  clock.mock.mockImplementation(()=>now);
  for (const version of ["0.5.0","0.5.1","0.5.1"])
    assert.equal((await submit(db,{...first,version})).status,204);
  await submit(db,{...first,id:crypto.randomUUID(),os:"macos"});
  const report = db.report();
  assert.equal(report["Total installations observed"],2);
  assert.equal(report["Active today"],2);
  assert.equal(report["New today"],1);
  assert.equal(report["Returning today"],1);
  assert.equal(report["Active in last 30 days"],2);
  assert.equal(report.windows,1);
  assert.equal(report.macos,1);
  assert.equal(report["0.5.1"],1);
  const row = db.conn.prepare("SELECT * FROM usage_installations WHERE os='windows'").get();
  assert.match(row.digest,/^[0-9a-f]{64}$/);
  assert.ok(!JSON.stringify(row).includes(first.id));
});

test("peak never decreases and old digests expire without losing totals",async t=>{
  const db = fixture(t);
  const now=Date.now(), day=new Date(now).toISOString().slice(0,10);
  for (const count of [2,9,3]) await savePeak(db,day,count);
  t.mock.method(Date,"now",()=>now-90*86400000);
  await submit(db,first);
  assert.equal(db.report()["Active in last 30 days"],0);
  await expireUsage(db);
  assert.equal(db.conn.prepare("SELECT count(*) n FROM usage_installations").get().n,0);
  assert.equal(db.report()["Total installations observed"],1);
  assert.equal(db.report()["Peak sessions ever"],9);
});
