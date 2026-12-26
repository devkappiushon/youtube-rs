-- Run as the table owner on the historical Neon branch in neondb.
-- Check the catalog results first. Skip the last query if either table is absent.
BEGIN READ ONLY;
SELECT current_database(), current_user, to_regclass('public.youtube_rs_sign_ups'),
       to_regclass('public.youtube_rs_presence');

SELECT p.oid::regprocedure AS routine, p.prosecdef AS security_definer,
       has_function_privilege(r.oid, p.oid, 'EXECUTE') AS anonymous_can_execute
FROM pg_proc p
LEFT JOIN pg_roles r ON r.rolname = 'anonymous'
WHERE p.pronamespace = 'public'::regnamespace
  AND p.proname IN ('youtube_rs_record_sign_in', 'youtube_rs_heartbeat', 'youtube_rs_leave');

SELECT 'sign-ins' AS dataset, count(*) AS rows, min(first_signed_in) AS earliest,
       max(last_signed_in) AS latest, count(*) FILTER
       (WHERE last_signed_in < now() - interval '30 days') AS older_than_30_days
FROM public.youtube_rs_sign_ups
UNION ALL
SELECT 'sessions', count(*), min(last_seen), max(last_seen),
       count(*) FILTER (WHERE last_seen < now() - interval '30 days')
FROM public.youtube_rs_presence;
ROLLBACK;
