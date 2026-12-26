WITH recent AS (
  SELECT os, version FROM usage_installations WHERE last_day >= date('now','-29 days')
), today AS (
  SELECT * FROM usage_daily WHERE day = date('now')
)
SELECT 'Summary' AS section, key AS metric, value
FROM json_each(json_object(
  'Total installations observed', (SELECT coalesce(sum(new_installs),0) FROM usage_daily),
  'Active today', (SELECT coalesce(sum(new_installs+returning_installs),0) FROM today),
  'New today', (SELECT coalesce(sum(new_installs),0) FROM today),
  'Returning today', (SELECT coalesce(sum(returning_installs),0) FROM today),
  'Active in last 30 days', (SELECT count(*) FROM recent),
  'Peak sessions today', (SELECT coalesce(max(peak_sessions),0) FROM today),
  'Peak sessions ever', (SELECT coalesce(max(peak_sessions),0) FROM usage_daily)
))
UNION ALL SELECT 'OS · 30 days', os, count(*) FROM recent GROUP BY os
UNION ALL SELECT 'Version · 30 days', version, count(*) FROM recent GROUP BY version
UNION ALL SELECT 'Daily active · UTC', day, new_installs + returning_installs
FROM (SELECT * FROM usage_daily WHERE day >= date('now','-29 days') ORDER BY day DESC);
