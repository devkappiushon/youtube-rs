// Match the unquoted ASCII mailboxes supported by notify.py.
function supportedEmail(email) {
  if (email.length > 254) return false;
  const [local, domain, extra] = email.split("@");
  if (!domain || extra !== undefined || local.length > 64 ||
      !local.split(".").every(part => /^[a-z0-9!#$%&'*+/=?^_`{|}~-]+$/.test(part)))
    return false;
  const labels = domain.split(".");
  return labels.length >= 2 && !/^\d+$/.test(labels.at(-1)) &&
    labels.every(label => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(label));
}

export async function signup(request, env) {
  if (request.headers.get("Origin") !== new URL(request.url).origin)
    return new Response(null, {status: 403});
  if (request.headers.get("Content-Type")?.split(";")[0].trim().toLowerCase() !== "application/json")
    return new Response(null, {status: 415});
  if (!(await env.SIGNUP_LIMIT.limit({key: request.headers.get("CF-Connecting-IP") || "local"})).success)
    return new Response(null, {status: 429});
  const data = await request.json().catch(() => null);
  const email = typeof data?.email === "string" ? data.email.trim().toLowerCase() : "";
  if (!supportedEmail(email) ||
      typeof data.beta !== "boolean" || typeof data.launch !== "boolean" ||
      !(data.beta || data.launch))
    return new Response(null, {status: 400});
  // Submitting again can add a preference, never expose or remove another signup.
  await env.WAITLIST.prepare(`INSERT INTO waitlist(email,beta,launch) VALUES(?,?,?)
    ON CONFLICT(email) DO UPDATE SET beta=max(beta,excluded.beta), launch=max(launch,excluded.launch)`)
    .bind(email, Number(data.beta), Number(data.launch)).run();
  return new Response(null, {status: 204});
}
