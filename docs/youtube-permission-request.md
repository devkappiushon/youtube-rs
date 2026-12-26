# Rsht service permission request

**Prepared for maintainer review. Unsent. No authorization confirmed.**

## First contact

Send this once, manually, to [@TeamYouTube](https://x.com/TeamYouTube) or use [YouTube support](https://www.youtube.com/t/contact_us). Ask for a private review channel. [TeamYouTube is a support account](https://support.google.com/youtube/answer/13646088?hl=en). A referral alone does not authorize distribution.

> @TeamYouTube I maintain Rsht, an independent desktop client for YouTube and YouTube Music. Which team handles written permission requests for undocumented endpoints and native playback? Is there a private channel for a technical summary?

The [audit and quota form](https://support.google.com/youtube/contact/yt_api_form) currently offers quota increases and requested re-audits. Neither describes this request. Use it only if YouTube directs you there and the information you can provide is accurate.

## Private message for the reviewing team

**Subject — Written permission request for Rsht desktop playback and distribution**

Hello YouTube team,

I maintain Rsht, an independent Rust desktop client for Windows, macOS and Linux. I distributed beta builds under the earlier name youtube-rs, including v0.5.0-beta.5. I am preparing Rsht 0.5.0 and would like a written decision before wider distribution or promotion.

Can YouTube authorize the uses below? Please identify any features that require a separate agreement, must change or must be removed. If permission is unavailable, I would appreciate guidance on supported alternatives and how to handle existing beta copies.

1. **Access and interaction.** The app uses undocumented YouTube and YouTube Music endpoints for browsing, search, Shorts, playlists and account actions. It processes player scripts and can use yt-dlp to resolve media streams.
2. **Sign-in.** An embedded web session supplies cookies for authenticated requests. The client uses local operating-system credential storage. A playback helper can receive a temporary cookie file. A crash can leave that file behind. Which authentication and retention practices would you require?
3. **Playback.** Native players render video and audio outside the YouTube embedded player. The app can select separate streams, play audio in the background and show a floating player with custom controls. It does not reproduce the full YouTube advertising experience. Optional SponsorBlock integration can skip marked segments.
4. **Caching and downloads.** The app can prefetch up to six upcoming Shorts and normally clears temporary media on leaving Shorts or quitting. Users can separately save media for offline playback. Please address temporary buffering, prefetching and persistent downloads individually.
5. **Data and third parties.** The app can send video IDs or related metadata to services for lyrics, dislike estimates and segment information. Earlier builds could report account details and session activity to a maintainer database. That reporting stopped with beta.4. Please advise on any obligations for historical data and current integrations.
6. **Brand and distribution.** Rsht uses a crab mascot. The interface names YouTube and YouTube Music, and earlier builds and package identifiers use youtube-rs. Please specify permitted attribution, artwork, screenshots, links and references in public posts. Would authorization cover GitHub source and binaries, Linux packages and promotion on social media?

Please specify which versions, platforms and uses any authorization covers, its conditions and duration, and whether third-party rights or further approvals are required. I can provide a private source snapshot, a data-flow summary and a demonstration using cleared content. If another team handles this, please forward this request or direct me to that team.

Thank you,
Rsht maintainer (manish0467)
alenboshdev@gmail.com

## Review record

Keep the correspondence and any case number private. Record the date, decision, scope, conditions, expiration and required changes for each item. Do not include cookies, private logs, subscriber lists or credentials. Verify access before sharing repository links. An unanswered request or a quota decision does not grant permission.

Review the [YouTube Terms of Service](https://www.youtube.com/static?template=terms), especially Permissions and Restrictions, and [API Developer Policies](https://developers.google.com/youtube/terms/developer-policies), especially undocumented services and audiovisual content. See the [release review](release-review.md) for remaining decisions.
