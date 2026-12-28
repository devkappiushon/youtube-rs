# From private beta to public release

Read the [release review](release-review.md) before using the [announcement drafts](announcements.md).

## Before inviting the public

1. **Prove playback on Windows.** Use the exact installer and portable ZIP on a clean machine. Try the previously failing trailer and two unrelated regular videos, signed out and signed in. Check sound, seek, reconnect and retry, then a Short and a Music track. Record the version and failure stage. Use the [beta test sheet](beta-4-tests.md) for the rest. Keep a platform in preview if playback fails.
2. **Check desktop behavior.** On each advertised OS, compare the keyboard shortcuts with clicking the corresponding controls. Toggle the Watch drawer, pin and restore from maximized, switch to Music and back, and try typing in search. Test window stacking with another app, particularly under Wayland. Check clean install, upgrade, uninstall and retained data.
3. **Review the name and service access.** Review the [branding guidance](https://developers.google.com/youtube/terms/branding-guidelines) before investing in logos. It restricts YouTube and YT in API client names. Check Rsht and its new crab icon for conflicts in each target market. Check the [service terms](https://www.youtube.com/static?template=terms) against the unofficial client, sign-in, automated access, media extraction, downloading and playback features. Resolve permission questions before promoting those uses. A disclaimer alone cannot clear them.
4. **Ship a reproducible source snapshot.** Follow [release instructions](releasing.md). For each artifact retain the exact source, patches, build scripts, dependency versions, native library configurations and notices. Review the exceptions in each generated THIRD_PARTY.txt. A missing top-level notice needs investigation and does not by itself prove a licensing problem. Provide recipients equivalent access to the corresponding source alongside downloads under [GPLv3 section 6](https://spdx.org/licenses/GPL-3.0-only.html). Check the links as a recipient, including after changing repository visibility.
5. **Prepare support.** Enable and test private vulnerability reporting or publish a monitored private contact. Check the [privacy description](../PRIVACY.md) against the packaged build and production site. Review historical presence data and retention separately. Only add a funding link after confirming its recipient.
6. **Rehearse the handoff.** Verify downloads, checksums, [signing disclosures](../CODE_SIGNING.md) and rollback to the previous version. Test GitHub access from a logged-out session. Deploy the Worker before publishing the README badge. Keep the repository public for as long as users need the downloads. For a temporary pause, set COMING_SOON to "true" and redeploy. Test desktop and mobile again.

## Screenshot brief

Use one clean demo profile and consistent theme. Capture PNGs at 1920 × 1080 or higher, plus one narrow window. Use your own or permission-cleared media, thumbnails, names and comments. Hide account details, paths, notifications and private history. Keep text legible at half size. Save originals privately and review crops before publishing.

| Order | Screen | Composition and caption |
| --- | --- | --- |
| 1 | Watch | Pick a vivid frame with the timeline visible and a short Up Next list. “Watch with the controls in reach.” |
| 2 | Music | Use the same window size with synchronized lyrics and the queue. “Switch to Music with Ctrl+Shift+Y.” |
| 3 | Pinned window | Place a small video over the empty corner of an editor with a demo project. “Keep a tutorial above your work.” |
| 4 | Shorts | Pair a wide comments view with a narrow view of the same clip. Keep Subscribe and the title visible. “Read comments while the clip plays.” |
| 5 | Home | Hover a preview halfway through with the seek bar visible. “Preview before opening.” |
| 6 | Shortcuts | Show the guide over a quiet background. “Find the keyboard controls with ?.” |

Lead the website with Watch. Use the first three images for the release post. Record a 15-second muted clip of pin, restore and switch with readable key labels. Add descriptive alt text and mark the platform and build.

## Policy decisions

Reviewed the local [BitChord](https://github.com/manish0467/BitChord) checkout at 9edd3093 and [Tarane](https://github.com/manish0467/tarane) at 9867685. These are reference projects. The code here derives from [ytm-rs](https://github.com/grapedjuice/ytm-rs).

| Reference | Applied here | Kept separate |
| --- | --- | --- |
| BitChord | Contributor conduct, dependency review, attribution and evidence for performance claims | Android packaging rules, funding links and project-specific promises |
| Tarane | Modification notice, trademark guidance, local data and external services, private security reporting | Tarane's GPL “or later” language, support address and telemetry arrangements |

Keep this project's [GPL-3.0-only terms](../LICENSE), [NOTICE](../NOTICE), [third-party inventory](../THIRD_PARTY.md) and [artwork review](../TRADEMARK.md) together. Recheck each release. This checklist is a technical review, not legal clearance.

## Free promotion plan

- **Private beta** — Share the [preview](https://youtube-rs.gettarane.workers.dev/) and clip with your existing audience or Tarane community where permitted. Disclose that you built it. Recruit a few testers across Windows, Linux and Apple silicon. Ask which step failed and what OS and package they used.
- **Public beta** — Publish the tagged GitHub release, source, checksums and known issues. Pin one feedback thread. Post a short native-player engineering write-up on a Rust forum that permits project posts. Share the clip on Mastodon or Bluesky, linking to the same release.
- **After the first fixes** — Share a Wayland or packaging case study with Linux communities where relevant. Use [Show HN](https://news.ycombinator.com/showhn.html) once anyone can try the app. Avoid launch teasers there and never request votes.
- **Follow up** — Track successful first plays per platform from voluntary reports, reproducible failures and time to fix. The counter estimates opted-in app sessions, including Music. It cannot measure unique people or installs.

Example invitation

> I’m building a Rust desktop player that switches between video and music. I’m looking for beta testers to try a regular video, pin it over another window, and switch to Music. Which OS and package did you use, and where did you get stuck? Please leave out account details.


## Website release checks

From the repository root run `node --test site/*.test.mjs` and `python3 -B -m unittest discover -s site`. From `site/`, run `wrangler deploy --dry-run` before a production `wrangler deploy`. Cloudflare is the only deployment target. GitHub Pages is no longer used.

- The Worker checks anonymous GitHub releases and caches results for ten minutes. A private repository falls back to signup. An API failure shows a GitHub link. Only available assets with a release checksum file appear.
- Check `/api/latest`, `/api/latest?channel=beta`, `/api/latest?channel=stable` and `/api/downloads.svg`. Counts cover recognized binary packages on public stable and preview releases. The badge displays offline if the feed is unavailable.
- Check `/download/windows`, `/download/macos`, `/download/linux` and `/download/checksums`. These prefer stable, then beta. Append `?channel=beta` to request a preview explicitly. Also verify Linux DEB, Arch, RPM and tarball links. Compare the checksum with the same tag.
- The launch signup form closes once a stable build appears. Email delivery is a separate operator action.

## Manage the waitlist

In the Cloudflare dashboard, open D1 → youtube-rs-waitlist → Console. The Worker accepts signups only. No public endpoint lists addresses. To check totals without showing addresses, run

```sql
SELECT COUNT(*) AS addresses, SUM(beta) AS beta_invitations, SUM(launch) AS release_updates FROM waitlist;
```

Use `SELECT email FROM waitlist WHERE beta = 1` for invitations or `SELECT email FROM waitlist WHERE launch = 1` for the release. The choices are independent. Keep exports private and out of source control. The form records interest only. It does not confirm address ownership, send messages or trigger a mailing from GitHub releases. Before mailing, review recipients, provide a removal option and send individually so recipients cannot see one another. Honor removal requests in D1 and any exports. Use the D1 data editor to delete the requested row or turn off one choice if the other remains selected.

### Send a one-time notification

Use the same trusted computer and OS account for every run. Install Python 3 and authenticate Wrangler with access to the correct D1 account. Set `WRANGLER` to the executable path if needed. If Wrangler is absent from PATH, the sender can use an offline npm cache of Wrangler 4.173.1. Review opt-ins and process outstanding removal requests first. The following previews query only counts in D1. A person who selected both topics counts once in each preview.

```sh
python3 site/notify.py beta
python3 site/notify.py launch
```

The counts include previously contacted addresses and older entries with unsupported email formats. In send mode, the script reports how many unsupported addresses it excludes before you confirm. Review these privately in D1. Never guess a correction or send to a different address without consent.

Run `python3 site/notify.py beta --check-smtp` to check the TLS connection and authentication support without credentials, D1 or mail delivery. A successful probe does not verify the mailbox.

The default sender is `alenboshdev@gmail.com` through `smtp.gmail.com` on TLS port 465. For an optional real inbox check, run `python3 site/notify.py beta --test-self`. This sends one message to the maintainer without querying D1. Use a dedicated [Gmail app password](https://support.google.com/accounts/answer/185833) if the account supports it with two-step verification. Create a 16-character password named Rsht at [Google App Passwords](https://myaccount.google.com/apppasswords). Enter it only at the private prompt. Never share it in chat or put it in shell history. Check the inbox and spam folder for the subject beginning with [Test]. Revoke it after use. Keep subscriber delivery disabled until the inbox and reply path are verified.

For an approved mailing, use the defaults or override `SMTP_HOST` and `SMTP_FROM` for another TLS mailbox. Set `SMTP_USER` if different from the sender. Use a monitored reply address. Run `python3 site/notify.py beta --send TAG` for beta invitations or `python3 site/notify.py launch --send TAG` for the public launch, replacing TAG with the exact public tag including v. Check the preview and confirm the tag. The tool prompts privately for the SMTP password. It does not send from GitHub Actions or the public Worker.

Keep `~/.local/state/youtube-rs-mail/receipts.sqlite3` private. It records a SHA-256 email hash, topic, tag and delivery state. A repeated run skips both sent and pending recipients for that topic, even across versions. Check the sender's delivery history before clearing a pending receipt after an interruption. Do not run from a second machine without transferring this file. Remove related receipts when honoring deletion requests and retire the ledger once mailings are complete.

The app count uses a separate Durable Object. It receives a fresh random ID per participating app session and counts the last 100 seconds. The client endpoint is rate limited but unauthenticated. Treat the count as an estimate.

## Private usage report

At the final release, before deploying the Worker, run `npx wrangler d1 execute youtube-rs-waitlist --remote --file schema.sql` from `site/` on the authenticated maintainer account. The schema adds two tables and an index without modifying signup rows. Deploy the Worker with its daily cleanup schedule before distributing the desktop client. No new public reporting endpoint is needed.

Run `python3 site/usage.py --live` for the current public session count without Wrangler. Before rollout the full report shows this count and explains that history is pending. From the repository root, run `python3 site/usage.py` to combine the live [session count](https://youtube-rs.gettarane.workers.dev/api/presence) and aggregate D1 statistics. Use a logged-in Wrangler installation, set WRANGLER to its path or let npx fetch Wrangler 4.173.1. You can also paste [usage.sql](../site/usage.sql) into the Cloudflare D1 console for youtube-rs-waitlist. The script never selects installation hashes or waitlist rows.

- Live sessions use the separate online-count switch. A session expires after 100 seconds without a heartbeat. Peak is the highest count sampled at a heartbeat. There is no historical peak data for earlier versions.
- Total installations counts first observations, including new IDs after a reset or a 90-day lapse. Active today counts distinct IDs since midnight UTC. Returning today counts previously seen IDs active today. The 30-day window includes today and the preceding 29 UTC dates. OS and version use the most recent report in that window. Dates without data can be absent.
- Treat totals as estimates. Different people can share an installation and one person can have several. The endpoints are rate limited, but synthetic traffic is possible. A person can enable either setting independently. Earlier versions cannot contribute installation statistics.
