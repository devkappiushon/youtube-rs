# From private beta to public release

## Before inviting the public

1. **Prove playback on Windows.** Use the exact installer and portable ZIP on a clean machine. Try the previously failing trailer and two unrelated regular videos, signed out and signed in. Check sound, seek, reconnect and retry, then a Short and a Music track. Record the version and failure stage. Use the [beta test sheet](beta-4-tests.md) for the rest. Keep a platform in preview if playback fails.
2. **Check desktop behavior.** On each advertised OS, compare the keyboard shortcuts with clicking the corresponding controls. Toggle the Watch drawer, pin and restore from maximized, switch to Music and back, and try typing in search. Test window stacking with another app, particularly under Wayland. Check clean install, upgrade, uninstall and retained data.
3. **Review the name and service access.** Review the [branding guidance](https://developers.google.com/youtube/terms/branding-guidelines) before investing in logos. It restricts YouTube and YT in API client names. Consider an original name and icon. Check the [service terms](https://www.youtube.com/static?template=terms) against the unofficial client, sign-in, automated access, media extraction, downloading and playback features. Resolve permission questions before promoting those uses. A disclaimer alone cannot clear them.
4. **Ship a reproducible source snapshot.** Follow [release instructions](releasing.md). For each artifact retain the exact source, patches, build scripts, dependency versions, native library configurations and notices. Review the exceptions in each generated THIRD_PARTY.txt. A missing top-level notice needs investigation and does not by itself prove a licensing problem. Provide recipients equivalent access to the corresponding source alongside downloads under [GPLv3 section 6](https://spdx.org/licenses/GPL-3.0-only.html). Check the links as a recipient, including after changing repository visibility.
5. **Prepare support.** Enable and test private vulnerability reporting or publish a monitored private contact. Check the [privacy description](../PRIVACY.md) against the packaged build and production site. Review historical presence data and retention separately. Confirm the intended recipient in .github/FUNDING.yml before promoting sponsorship.
6. **Rehearse the handoff.** Verify downloads, checksums, [signing disclosures](../CODE_SIGNING.md) and rollback to the previous version. Test GitHub access from a logged-out session. Keep the site in coming-soon mode until the links work. Update the landing page copy and links, review the Worker download routes and credentials, then change COMING_SOON and redeploy. Test desktop and mobile again.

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


## Manage the waitlist

In the Cloudflare dashboard, open D1 → youtube-rs-waitlist → Console. The Worker accepts signups only. No public endpoint lists addresses. To check totals without showing addresses, run

```sql
SELECT COUNT(*) AS addresses, SUM(beta) AS beta_invitations, SUM(launch) AS release_updates FROM waitlist;
```

Use `SELECT email FROM waitlist WHERE beta = 1` for invitations or `SELECT email FROM waitlist WHERE launch = 1` for the release. The choices are independent. Keep exports private and out of source control. The form records interest only. It does not confirm address ownership, send messages or trigger a mailing from GitHub releases. Before mailing, review recipients, provide a removal option and send individually so recipients cannot see one another. Honor removal requests in D1 and any exports. Use the D1 data editor to delete the requested row or turn off one choice if the other remains selected.

The app count uses a separate Durable Object. It receives a fresh random ID per participating app session and counts the last 100 seconds. The client endpoint is rate limited but unauthenticated. Treat the count as an estimate.
