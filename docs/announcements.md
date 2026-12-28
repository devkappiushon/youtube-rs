# Rsht announcement drafts

Hold these drafts until the [release review](release-review.md) is resolved. Confirm the site, screenshots, support links and release availability before posting. Use a single relevant community at a time and check its self-promotion rules.

## Grok brief for a prelaunch feedback post

Paste only this brief into Grok. Keep the [private permission request](youtube-permission-request.md) out of the prompt.

> Draft one standalone X post under 280 characters in the developer’s first-person voice. Rsht is an independent Rust desktop project in development for Windows, macOS and Linux. Lead with keeping a mini-player visible while working or switching to Music with Ctrl+Shift+Y. End with one concrete question about desktop controls. Say the project is unofficial. Avoid download links, launch promises, endorsements, automatic replies, unsolicited tags and DMs. Return text for my review without posting.

**Suggested post**

> I’m building Rsht, an unofficial Rust desktop app for YouTube and YouTube Music. I can keep a video in a mini-player while I work, then switch to Music with Ctrl+Shift+Y. Which desktop shortcut would you use every day?

Use this only for feedback on the design. Hold download promotion until the [release review](release-review.md) is complete. If using X, review [its automation rules](https://help.x.com/en/rules-and-policies/x-automation) before enabling any bot.

## Sharing kit

Use the [1200 × 630 social card](../site/public/share.png) for link previews. Its [layout](../site/share.svg) references the [crab](../site/public/mark.svg). Rebuild with `rsvg-convert site/share.svg -o site/public/share.png` using Liberation Sans. Suggested alt text is “Rsht crab on an orange record. Video and music for Windows, macOS and Linux.” The preview appears after deployment. The [30-second trailer](../site/public/rsht-Wide.mp4) mixes beta footage, animation and original music. Review visible third-party media before promotion. Use the [square version](../site/public/rsht-Square.mp4) for social feeds.

## Beta feedback request for desktop communities

**Can you help test Rsht on Windows, macOS or Linux?**

I’m building Rsht, an independent desktop client for YouTube, Shorts and YouTube Music. I’d love feedback on one thing that’s hard to reproduce on my own machine.

Play a video, disconnect Wi-Fi for ten seconds, then reconnect. Did the spinner disappear and playback resume on its own? If you have time, try the same thing in Shorts.

[Get beta.5 and check the package details](https://github.com/manish0467/youtube-rs/releases/tag/v0.5.0-beta.5). This build still says youtube-rs. Windows packages are unsigned and the Mac build is for Apple silicon without notarization.

[Report results](https://github.com/manish0467/youtube-rs/issues) with your OS, package type, and how many seconds recovery took. Please leave out account details, cookies and private links.

## Show HN

**Show HN: Rsht, a Rust desktop client for video, Shorts and music**

I built Rsht because I wanted to keep a video playing in a small window while browsing for something else. I used egui for the interface and libmpv for playback, building on the open-source ytm-rs project.

Try the mini-player with I, then switch between video and Music with Ctrl+Shift+Y. I’d like to hear how the keyboard controls and window behavior feel on your desktop.

[Demo and downloads](https://youtube-rs.gettarane.workers.dev/) · [Source and known issues](https://github.com/manish0467/youtube-rs)

## Short beta post

I’m testing Rsht, an independent desktop app for YouTube, Shorts and Music. Watch the [30-second beta trailer](https://youtube-rs.gettarane.workers.dev/#demo) and try the beta on Windows, Apple silicon or Linux. The installer still uses the old name, youtube-rs.

## Stable launch email

**Subject — Rsht is available**

You asked for a one-time launch update for youtube-rs. The project is now called Rsht. [Choose your desktop download](https://youtube-rs.gettarane.workers.dev/#release) and check the installation notes and checksums before opening it.

Thank you for following the project. Reply to this email for help or to request removal of your signup.

Use the [notification tool](launch.md#send-a-one-time-notification) for delivery. Its plain-text template includes the verified release tag and removal instructions. Only send to the matching opt-in group.
