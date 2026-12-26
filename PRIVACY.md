# Privacy

Rsht (formerly youtube-rs) has no accounts of its own. Starting with 0.5.0-beta.4, the app no longer sends account details or online status to Neon. Earlier builds could send your email, name, channel handle, app version and operating system on sign-in and a random session ID for the online count. Updating stops future reporting. It does not erase previous reports.

Shorts can request up to six upcoming videos from YouTube. Temporary media is removed when you leave Shorts or quit normally. Enable Data saver to disable preloading.

## Local data and external services

Settings, thumbnails, logs, playlist snapshots, downloads and resume positions can remain on disk. Signed-in activity can update your YouTube account. Incognito does not hide your network address from service providers. A playback helper can receive a temporary cookie file. It is normally removed after use, but a crash can leave files behind. Never send a profile folder or unredacted logs.

The app uses the following services:

- **YouTube Music and Google** (`music.youtube.com`, `youtube.com`, `youtubei.googleapis.com`, `googlevideo.com`, `googleusercontent.com`, `accounts.google.com`) for browsing, playback, likes, playlists, uploads and sign-in. Your sign-in cookie stays on your PC, in Credential Manager, Keychain or your keyring.
- **Lyrics cache** (`ytm-rs-lyrics.grapedjuice.workers.dev`, a Cloudflare Worker run by the upstream maintainer) is asked first for Better Lyrics' lyrics, and passes the request on to Better Lyrics (below) when it doesn't have them. It receives the song's YouTube ID, title, artist, album and length, and Cloudflare sees your IP address, which the cache uses only to limit requests. It keeps the lyrics it gets per song, not per user, and logs no IP addresses and no song names. If it can't be reached, there are no Better Lyrics for that song, and the app doesn't contact Better Lyrics' server itself (nor open a verification window) unless you set `YTM_LYRICS_DIRECT=1`.
- **Better Lyrics** (`lyrics.api.dacubeking.com`, which the lyrics cache asks for you, and `unison.betterlyrics.org`, which the app asks itself) receives the song's YouTube ID, title, artist, album and length to find synced lyrics, and the lyric lines when you turn on translation or romanization.
- **Google Translate** (`translate.googleapis.com`, `clients5.google.com`) receives lyric lines that Better Lyrics couldn't translate or romanize.
- **SponsorBlock** (`sponsor.ajay.app`) receives the first four characters of a hash of the video's ID, to find non-music parts of music videos to skip. DeArrow title requests also use a four-character hash prefix.
- **Return YouTube Dislike** (`returnyoutubedislikeapi.com`) receives the video ID to fetch estimated dislike counts when a video opens.
- **LRCLIB** and, when enabled, **NetEase Cloud Music** receive track search information such as title and artist to look up lyrics.
- **Last.fm** (`ws.audioscrobbler.com`), only after you connect your Last.fm account, receives the songs you play (title, artist, album and when you played them).
- **ListenBrainz** (`api.listenbrainz.org`, or the server you enter), only after you connect your ListenBrainz account, receives the songs you play (title, artist, album, length, YouTube Music link and when you played them).
- **Spotify** (`spotify.com`), only when you use **Transfer from Spotify**, to read the playlists you pick. Your Spotify sign-in stays on your PC. The transfer also downloads a public file from `code.thetadev.de` that it needs to read from Spotify.
- **Listen together** relay (`ytm-rs-jam.grapedjuice.workers.dev`, run on Cloudflare), only while you're in a room, receives the room code, the name you show in the room, the queue and the play state. No audio and no account details go through it. Room data is deleted when the room ends. The relay counts rooms and how many people are in each, with no names.
- **Shazam** (`amp.shazam.com`, run by Apple), only when you use **Recognize song** (experimental), receives a fingerprint of up to 12 seconds of what your computer is playing (the peaks of its sound, which can't be played back), with a random ID and a fixed placeholder location, not yours. The recording itself never leaves your computer. What Shazam names is then looked up on YouTube Music in a signed-out search, and opened as a search in the app, which is signed in like any other search you make.
- **GitHub** (`github.com`, `api.github.com`) to check for and download app updates (you can turn this off in **Settings › About › Updates**), and to fetch playback helpers such as yt-dlp, QuickJS and FFmpeg when needed. The app can also request a Node.js runtime from nodejs.org.
- **Discord**, through the Discord app on your PC, when **Show what I'm playing on Discord** is on.
- **AirPlay speakers on your local network**, only when **Settings › Playback › Find speakers on your network** is on: the app looks for them (mDNS), and the one you pick in Play on receives the music you play, the app's name and your PC's network address. Nothing leaves your local network.

The desktop counter is optional and off by default. Under Settings → Privacy, “Include me in the website’s online count” sends a temporary random session ID to the youtube-rs Cloudflare Worker every 45 seconds. The app stops sending it in Incognito, when hidden in the tray, when disabled or on exit. The ID changes when participation resumes. The server stops counting it after 100 seconds without an update and schedules expired records for deletion. The counter does not receive your account, email, searches or viewing history. No crash reports are sent. The service retains the highest concurrent session count observed each UTC day.

**Share app usage statistics** is a separate opt-in in Settings → Privacy. It defaults to off, including for people already using the live counter. Enabling it creates a random installation ID in local settings. When the app is visible outside Incognito, it sends that ID, OS family and app version to the same Cloudflare Worker on startup and on a new UTC day. Failed reports retry after five minutes while active. The service hashes the ID before storing it in D1 with the latest UTC day, OS and version. The ID is pseudonymous and separate from the live session ID. The analytics tables contain no signup addresses, account data or media history. Cloudflare can see the requesting IP address.

Turning sharing off clears the local installation ID and stops future reports. Already submitted reports remain subject to the daily cleanup of records inactive for 90 UTC days. Aggregate daily counts are retained without an expiration date. Re-enabling sharing creates a fresh ID. The maintainer can see aggregate statistics for new, returning and active installations, OS, version and peak sessions. Website visitors see only the current session estimate.


## Website

The [waitlist](https://youtube-rs.gettarane.workers.dev/#release) stores your email address, signup time and selected interests (beta invitations, public release or both) in Cloudflare D1. Submitting the same address adds selections. For each requested notice, the sender’s email provider processes the address. The maintainer keeps a local hash of the address with the topic, release and delivery state to prevent duplicates until the mailings are complete. To change your choices or remove the entry, [email the maintainer](mailto:alenboshdev@gmail.com) from the address you registered.

The public counter shows an estimated number of active, opted-in desktop sessions. Two devices may count twice. Website visits never increase it. The website does not use tracking cookies or link session IDs to waitlist addresses.

[Cloudflare](https://www.cloudflare.com/privacypolicy/) delivers the page and handles network requests, including IP addresses. The site serves its own fonts and scripts. External links are subject to the destination service's policies.

For privacy questions or to request removal of an older Neon report, contact the [maintainer](mailto:alenboshdev@gmail.com) privately. Do not post your email address, account history or session details in an issue.
