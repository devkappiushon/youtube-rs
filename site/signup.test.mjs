import {test} from "node:test";
import assert from "node:assert/strict";
import {DatabaseSync} from "node:sqlite";
import {readFileSync} from "node:fs";
import {signup} from "./src/signup.js";

const read = path => readFileSync(new URL(path, import.meta.url), "utf8");
const origin = "https://site.example";
const beta = {email: "test@example.org", beta: true, launch: false};

function fixture(t) {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  db.exec(read("./schema.sql"));
  const env = {
    WAITLIST: {prepare: sql => ({
      bind: (...args) => ({run: () => db.prepare(sql).run(...args)}),
    })},
    SIGNUP_LIMIT: {limit: () => ({success: true})},
  };
  async function submit(data, headers = {}) {
    const request = new Request(origin + "/api/signup", {
      method: "POST", headers: {Origin: origin, "Content-Type": "application/json", ...headers},
      body: JSON.stringify(data),
    });
    const response = await signup(request, env);
    assert.equal(await response.text(), "");
    return response.status;
  }
  return {env, submit, rows: () => db.prepare("SELECT email,beta,launch FROM waitlist").all().map(r => ({...r}))};
}

test("signups add preferences once without exposing prior membership", async t => {
  const {submit, rows} = fixture(t);
  const launch = {email:"  TEST@example.org ", beta:false, launch:true};
  assert.equal(await submit(launch), 204);
  assert.deepEqual(rows(), [{email:beta.email, beta:0, launch:1}]);
  assert.equal(await submit(beta), 204);
  assert.equal(await submit(beta), 204);
  assert.deepEqual(rows(), [{email:beta.email, beta:1, launch:1}]);
});

test("the Worker and the sender support the same mailboxes", async t => {
  const {submit, rows} = fixture(t);
  const cases = JSON.parse(read("./signup-cases.json"));
  for (const [email, valid] of Object.entries(cases))
    assert.equal(await submit({...beta, email, launch:true}), valid ? 204 : 400, email);
  assert.equal(rows().length, Object.values(cases).filter(Boolean).length);
});

test("invalid, cross-origin and throttled submissions leave no rows", async t => {
  const {env, submit, rows} = fixture(t);
  for (const body of [null, {}, {...beta,beta:false}, {...beta,launch:1}, {...beta,beta:"true"},
    {...beta,email:"x".repeat(65)+"@example.org"}, {...beta,email:"x@"+"a".repeat(64)+".org"}])
    assert.equal(await submit(body), 400);
  assert.equal(await submit(beta, {Origin:"https://other.example"}), 403);
  assert.equal(await submit(beta, {"Content-Type":"application/jsonp"}), 415);
  env.SIGNUP_LIMIT.limit = () => ({success:false});
  assert.equal(await submit(beta), 429);
  assert.deepEqual(rows(), []);
});
