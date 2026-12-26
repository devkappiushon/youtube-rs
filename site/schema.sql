CREATE TABLE IF NOT EXISTS waitlist (
  email TEXT PRIMARY KEY COLLATE NOCASE,
  beta INTEGER NOT NULL CHECK (beta IN (0,1)),
  launch INTEGER NOT NULL CHECK (launch IN (0,1)),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CHECK (beta OR launch)
);

-- No account, session, signup or media identifiers in these tables.
CREATE TABLE IF NOT EXISTS usage_installations (
  digest TEXT PRIMARY KEY,
  last_day TEXT NOT NULL,
  os TEXT NOT NULL,
  version TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS usage_last_day ON usage_installations(last_day);
CREATE TABLE IF NOT EXISTS usage_daily (
  day TEXT PRIMARY KEY,
  new_installs INTEGER NOT NULL DEFAULT 0,
  returning_installs INTEGER NOT NULL DEFAULT 0,
  peak_sessions INTEGER NOT NULL DEFAULT 0
);
