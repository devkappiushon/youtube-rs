-- youtube-rs Neon schema: Google sign-in directory + live online user presence.
-- Apply to your Neon project ("tarane", database neondb) served by Neon Data API + Neon Auth.
-- Prefixed with youtube_rs_ so it safely shares the same database alongside tarane_.

create table if not exists public.youtube_rs_sign_ups (
    email text primary key check (length(email) <= 320 and email ~ '^[^@\s]+@[^@\s]+$'),
    name text check (length(name) <= 200),
    handle text check (length(handle) <= 100),
    app_version text check (length(app_version) <= 40),
    os text check (length(os) <= 40),
    first_signed_in timestamptz not null default now(),
    last_signed_in timestamptz not null default now(),
    sign_ins integer not null default 1
);

alter table public.youtube_rs_sign_ups enable row level security;
revoke all on public.youtube_rs_sign_ups from public;

create or replace function public.youtube_rs_record_sign_in(
    p_email text, p_name text, p_handle text, p_app_version text, p_os text
) returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
    insert into public.youtube_rs_sign_ups as s (email, name, handle, app_version, os)
    values (lower(trim(p_email)), left(p_name, 200), left(p_handle, 100), left(p_app_version, 40), left(p_os, 40))
    on conflict (email) do update set
        name = coalesce(excluded.name, s.name),
        handle = coalesce(excluded.handle, s.handle),
        app_version = coalesce(excluded.app_version, s.app_version),
        os = coalesce(excluded.os, s.os),
        last_signed_in = now(),
        sign_ins = s.sign_ins + 1;
end;
$$;

revoke execute on function public.youtube_rs_record_sign_in(text, text, text, text, text) from public;
grant usage on schema public to anonymous;
grant execute on function public.youtube_rs_record_sign_in(text, text, text, text, text) to anonymous;

-- Live online user presence: ephemeral random session UUIDs (no PII), pruned after 3 minutes.
create table if not exists public.youtube_rs_presence (
    session_id text primary key check (length(session_id) between 16 and 64),
    app_version text check (length(app_version) <= 40),
    os text check (length(os) <= 40),
    last_seen timestamptz not null default now()
);

alter table public.youtube_rs_presence enable row level security;
revoke all on public.youtube_rs_presence from public;

create or replace function public.youtube_rs_heartbeat(
    p_session_id text, p_app_version text, p_os text
) returns integer
language plpgsql
security definer
set search_path = ''
as $$
declare
    live_count integer;
begin
    insert into public.youtube_rs_presence (session_id, app_version, os, last_seen)
    values (left(trim(p_session_id), 64), left(p_app_version, 40), left(p_os, 40), now())
    on conflict (session_id) do update set
        app_version = excluded.app_version,
        os = excluded.os,
        last_seen = now();

    delete from public.youtube_rs_presence
    where last_seen < now() - interval '3 minutes';

    select count(*)::integer into live_count
    from public.youtube_rs_presence;

    return greatest(live_count, 1);
end;
$$;

create or replace function public.youtube_rs_leave(p_session_id text) returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
    delete from public.youtube_rs_presence where session_id = left(trim(p_session_id), 64);
end;
$$;

revoke execute on function public.youtube_rs_heartbeat(text, text, text) from public;
revoke execute on function public.youtube_rs_leave(text) from public;
grant execute on function public.youtube_rs_heartbeat(text, text, text) to anonymous;
grant execute on function public.youtube_rs_leave(text) to anonymous;
