# Rsht service permission request

**Prepared for maintainer review. Unsent. No authorization confirmed.**

## Email routing

Use [YouTube Support](https://support.google.com/youtube/troubleshooter/13572679?hl=en) while signed in. If your account offers email, use the short message below. [Creator Support](https://support.google.com/youtube/answer/6249136) is eligibility-based. If only chat is available, ask for an email referral or a written case response. The [contact page](https://www.youtube.com/t/contact_us) does not identify a dedicated public inbox for this request. Do not guess an address or send credentials.

The [audit and quota form](https://support.google.com/youtube/contact/yt_api_form) lists additional quota and requested re-audits. Neither describes this project. A referral, quota decision or absence of a reply does not authorize distribution.

## Initial email

**Subject — Who reviews native YouTube playback and advertising integrations?**

Hello YouTube Support,

I maintain Rsht, an independent open-source desktop client for YouTube and YouTube Music. I’m seeking written guidance before wider distribution. Our beta uses undocumented endpoints and native playback outside YouTube’s player. It does not currently reproduce YouTube’s advertising experience.

I’m willing to move to an approved player, preserve YouTube’s ad delivery and use only YouTube-verified subscription benefits. Could you route this request to the team responsible for playback integrations and distribution permissions, or provide a private email address or case channel for a technical review?

Thank you,

Manish (manish0467)

alenboshdev@gmail.com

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

**Proposed changes for review**

These are commitments for a revised release. The current beta does not enforce them. It infers Premium status from a logo or tooltip for some Music decisions. I would remove that inference as a basis for granting benefits.

- **Advertising and creator compensation.** I would preserve all advertising YouTube serves, including on videos, Shorts and Music, without blocking, obscuring, substituting or automatically skipping it. YouTube would control eligibility, placement, measurement and monetization. What player and reporting requirements apply? Please address optional skipping of creator-sponsored segments separately.
- **Native playback.** Can YouTube authorize libmpv playback through a supported SDK, API or partner agreement that preserves advertising and content restrictions? If not, I would use an approved YouTube player with its controls intact or open YouTube directly where embedding is unavailable. Please clarify which custom controls, media keys and floating-window features could remain.
- **Subscription benefits.** Does YouTube offer an approved way to verify each benefit for the account, plan, content, region and platform? Please address ad-free viewing, background audio and offline playback separately, including Music Premium and Premium Lite. I would defer to YouTube for ad delivery and use approved expiration and revocation controls for offline media. A subscription alone would never be treated as authorization for native access.
- **Unverified eligibility.** For signed-out users, failed verification, account changes or expired benefits, I would leave any unverified client-side benefit disabled and defer to the approved player. I would not infer eligibility from branding or cookies.

Please specify which versions, platforms and uses any authorization covers, its conditions and duration, and whether third-party rights or further approvals are required. I can provide a private source snapshot, a data-flow summary and a demonstration using cleared content. If another team handles this, please forward this request or direct me to that team.

Thank you,
Rsht maintainer (manish0467)
alenboshdev@gmail.com

## Review record

Keep the correspondence and any case number private. Record the date, decision, scope, conditions, expiration and required changes for each item. Do not include cookies, private logs, subscriber lists or credentials. Verify access before sharing repository links. An unanswered request or a quota decision does not grant permission.

Review the [YouTube Terms of Service](https://www.youtube.com/static?template=terms), especially Permissions and Restrictions, and [API Developer Policies](https://developers.google.com/youtube/terms/developer-policies), especially undocumented services and audiovisual content. See the [release review](release-review.md) for remaining decisions.
