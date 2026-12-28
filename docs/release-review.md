# Rsht release review

**Hold the stable launch and broad promotion.** Resolve service permissions and distribution rights first. Review the already distributed beta as well. This is an engineering assessment, not legal clearance.

Read the [permission request and submission notes](youtube-permission-request.md). The request is unsent. The proposed playback changes are conditional. See the [draft security audit](preflight-0.5.0.md).

## Service access and brand

- **Name and art.** Rsht and the [crab mark](../site/public/mark.svg) replace the previous display name and play-button artwork. The [branding guidelines](https://developers.google.com/youtube/terms/branding-guidelines) restrict YouTube and YT in API client names. Check the remaining repository, download names, installation paths and older builds separately. Search relevant trademark registers and app stores before committing to Rsht. Keep the [independence statement](../TRADEMARK.md). Recapture the demo and stills with cleared media and a clean test profile before promotion. The current recording shows the earlier beta, personal recommendations and third-party imagery.
- **Access and playback.** [Client requests](../src/ytm.rs), [player script handling](../src/jsc.rs) and [external extraction](../src/ytdlp.rs) rely on unofficial mechanisms. The [YouTube Terms](https://www.youtube.com/static?template=terms) restrict automated access and use of content. Check the scope of the [API agreement](https://developers.google.com/youtube/terms/api-services-terms-of-service) separately. Where applicable, [developer policies](https://developers.google.com/youtube/terms/developer-policies) require express permission for undocumented APIs and restrict changes to playback and separation of media components. No permission was established in this review. Obtain written authorization or redesign around permitted documented access and supported playback before shipping.
- **Downloads and Music.** Review [offline saving](../src/downloads.rs), caching, background audio, ad handling and alternative playback against both service and content rights. Disable unsupported uses in distributed builds. Removing a marketing claim alone leaves the behavior in place.
- **Login.** [Sign-in](../src/login.rs) uses a web session and cookies. Document the exact data flow, consent, storage and logout behavior. Confirm that session reuse is authorized. If adopting Google OAuth, use a registered native client and external browser under [Google OAuth policies](https://developers.google.com/identity/protocols/oauth2/policies). An OAuth grant does not authorize undocumented endpoints.

## Redistribution

Preserve [upstream attribution](../NOTICE), change notices and the [GPL-3.0-only license](../LICENSE). For downloads using [GPLv3 section 6(d)](https://www.gnu.org/licenses/gpl-3.0.en.html#section6), provide equivalent access to corresponding source at no further charge. Link it beside each binary, including mirrors, and test as a signed-out recipient. Keep access independent of future repository visibility. The [beta.5 tag](https://github.com/manish0467/youtube-rs/tree/v0.5.0-beta.5) identifies the app source. It alone does not establish completeness for the native bundles.

1. Archive exact source, lockfile, patches, build and installation scripts, native build options, and required notices by artifact. Compare against the actual packaged contents.
2. The [three target inventories](notice-review.md) now include supplemental notices for 81 package versions. Confirm inferred attributions and native components. The new workflow adds a desktop source archive and locked Rust crate sources to future releases. It does not change the published beta.
3. Check [native dependencies and artwork](../THIRD_PARTY.md), especially Windows libmpv SDK 20261210, macOS Homebrew libraries, AppImage libraries and FFmpeg. Record actual versions, codecs, patches, license compatibility and sources. Include bundled fonts and JavaScript. Review optional downloaded tools separately.

## Historical data

The [historical migration](../neon/migrations/20261214000000_youtube_rs_telemetry.sql) targets the shared tarane project, database neondb. Do not reapply it. It stores email, name, handle, OS, version, timestamps and sign-in counts indefinitely. Presence records include session ID, version, OS and last seen. Heartbeats prune sessions after three minutes of inactivity. If heartbeats stop and the client never leaves, records can persist. Both tables use row security but the migration grants anonymous execution on privileged functions.

**Production status unknown.** No authenticated Neon connection was available. Run the [read-only audit](../neon/audit.sql) as owner on each relevant branch. Record counts, dates and effective permissions only. Check recent writes from old clients, Data API exposure, exports and [branch restore history](https://neon.com/docs/introduction/branching). If a role is missing, verify catalog grants directly.

Proposed retirement after owner approval

1. Disable legacy writes by revoking access to the three identified routines after checking dependencies and inherited grants. Leave unrelated Tarane objects alone.
2. Purge stale presence and historical sign-in records once any required retention is established. Verify zero rows and no new writes. Record when remaining backups expire and reapply deletions after restores.
3. Keep sign-in data out of mailings. Only use explicit opt-ins in the separate Cloudflare D1 waitlist. Its aggregate check returned zero rows during review. The optional app counter is separate. Follow the [privacy policy](../PRIVACY.md) for removal requests.
