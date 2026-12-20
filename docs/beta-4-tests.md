# youtube-rs 0.5.0-beta.4 test checklist

Make one copy per platform and package. Start with the smoke checks. Use a test profile and a test playlist for changes that sync. Back up existing data before upgrading. Mark each line Pass, Fail, Blocked or N/A. Record the build, OS, GPU, display scale, package, sign-in state, and whether hardware decoding was enabled.

## Smoke checks

- [ ] S01 Verify the archive against SHA256SUMS.txt before extracting. The full hash matches.
- [ ] S02 Launch a clean copy. About shows 0.5.0-beta.4, the crab icon appears and the home feed loads.
- [ ] S03 Search for a regular video. Play it with sound, pause and resume. Audio and video stay in sync.
- [ ] S04 Open Shorts and advance five times. Each video matches its title and only one audio track plays.
- [ ] S05 Open comments, then the speed selector. Both remain usable without obscuring each other.
- [ ] S06 Narrow the window. The channel name, Subscribe button and title remain outside the video.
- [ ] S07 Click a truncated title. The full description opens and closes without restarting playback.
- [ ] S08 Pause a fullscreen video, leave the mouse still for three seconds and move it again. Controls hide and return.
- [ ] S09 Switch to Music and back. Both feeds load and playback does not overlap.
- [ ] S10 Quit fully and relaunch. The app exits cleanly, restores preferences and has no stale player window.

## Installation, upgrades and removal

- [ ] I01 Upgrade a backed-up beta.3 profile manually. Preferences, downloads and the intended account remain accessible.
- [ ] I02 Check for updates on the latest build. Expect no downgrade or install loop. Record a private-repository access error separately.
- [ ] I03 When a newer build is available, verify its platform, architecture, version and checksum before accepting an update. Confirm restart launches the new version.
- [ ] I04 Interrupt a download. An incomplete installer must never run. A subsequent download can complete.
- [ ] I05 Windows installer — install in a path containing spaces. Check Start menu, icon, installed version and uninstaller.
- [ ] I06 Windows ZIP — extract to a writable folder. Confirm portable.txt, the exe and DLL are adjacent and data stays in the portable folder.
- [ ] I07 macOS Apple silicon — check DMG and ZIP separately. Confirm the app bundle and icon. Record any Gatekeeper block without disabling protections.
- [ ] I08 Debian package — install with apt on a supported machine. Confirm dependencies resolve and the launcher starts the app.
- [ ] I09 Linux AppImage — mark executable, launch and check audio, video, menu and window icon.
- [ ] I10 Linux tarball — extract into a path containing spaces. Launch with libmpv installed and check for missing library errors.
- [ ] I11 Remove a disposable installation. Verify shortcuts and application files are gone and personal downloads remain.
- [ ] I12 Reinstall after removal. Confirm no duplicated shortcuts, settings corruption or orphaned running copy.

## Shorts and menus

- [ ] R01 Open Shorts on a cold start. Expect a portrait placeholder and action rail instead of a Home grid.
- [ ] R02 Try a long channel name, emoji, Arabic and mixed-language titles. Text truncates without pushing Subscribe into the player.
- [ ] R03 Test portrait, square and landscape clips. Aspect ratio stays correct and controls are reachable.
- [ ] R04 Open the three-dot menu near each screen edge. It stays onscreen and dismisses on outside click.
- [ ] R05 Open Save with many playlists and very long names. Scrolling stays in the picker and does not change Shorts.
- [ ] R06 Open comments at full width. Panel edges align with the video and action buttons remain accessible.
- [ ] R07 Resize with comments open. The panel stacks when needed and scrolls independently without covering the video.
- [ ] R08 Scroll a long thread, expand available replies and switch clips. No replies or scroll offset leak from the last clip.
- [ ] R09 Open Description from both the menu and title. Compare title, channel, available likes, views, date, hashtags and line breaks.
- [ ] R10 Alternate comments and description. Only one panel stays open. Close with X or Escape.
- [ ] R11 Drag the speed slider. Verify the readout matches playback and moves smoothly.
- [ ] R12 Try minus and plus at both limits. Steps are 0.05× and remain within 0.25× to 4×.
- [ ] R13 Try all five speed presets. Return to 1× and confirm normal playback.
- [ ] R14 With comments open, try speed, quality and caption menus at narrow and wide widths. The panel stays readable.
- [ ] R15 Enable captions, select a language and turn them off. Check a clip without captions too.
- [ ] R16 Change the audio track when offered. Only the selected track plays.
- [ ] R17 Toggle ambient mode. The background changes without interrupting playback.
- [ ] R18 Try wheel, arrow keys and navigation buttons. Each deliberate action changes one clip. The first clip cannot move backward.
- [ ] R19 Press C, M, Space and K. Check comments, mute and pause. Shortcuts must not fire while typing.
- [ ] R20 Seek using the progress bar, arrows and J/L. Check thumbnails or time fallback and directional feedback.
- [ ] R21 Let a Short finish with a regular video queue present. The Short loops without starting the queue.
- [ ] R22 Scroll rapidly across a feed page boundary. More clips load without duplicated audio, stale titles or blank frames.
- [ ] R23 Try Like, Dislike, Subscribe, Save and Share using a test account. Confirm target, state and copied link. Undo test changes.

## Preloading, connectivity and recovery

- [ ] N01 Observe the app data folder shorts-temp on a fast connection. No more than six upcoming clips plus the active clip are retained.
- [ ] N02 Verify a cached clip uses at most 32 MiB of combined media. Oversized or incomplete media falls back to streaming.
- [ ] N03 Select a prefetched clip before its download completes. Playback starts without showing partial or corrupted media.
- [ ] N04 Reduce bandwidth, then restore it. Preloading decreases and recovers. Auto quality adjusts after sustained changes.
- [ ] N05 Try Auto on Watch and Shorts. Check position, speed and captions survive a resolution change without repeated switching.
- [ ] N06 Set manual quality and change bandwidth. The selected quality stays fixed where available.
- [ ] N07 Enable Data saver. Confirm no new speculative clips and Auto targets at most 480p where available. Restart and verify the preference persists.
- [ ] N08 Disconnect during playback, wait for buffering and reconnect. Recovery uses fresh URLs and resumes near the last position.
- [ ] N09 Stay disconnected through three automatic retries. Check for a bounded failure state. Reconnect and click Try again.
- [ ] N10 Start offline. Open Shorts, then reconnect and retry. No endless loader or app crash.
- [ ] N11 Open an unavailable video and immediately switch to a working one. Late errors must not replace the new player.
- [ ] N12 Leave Shorts while downloads are active. Upcoming downloads stop and temporary files are released. A still-playing clip may remain until playback stops.
- [ ] N13 Quit fully during preloading. Verify temporary media disappears, including partial files. Minimize-to-tray is not an exit.
- [ ] N14 In a disposable profile, simulate an abnormal exit and relaunch. Abandoned clips are cleaned up and active session files remain untouched.
- [ ] N15 Change accounts or enter Incognito during preloading. Prior session cache entries must not be reused.

## Regular player and controls

- [ ] P01 Try 360p, 720p, 1080p and 4K where available. Check motion, sound and resolution labels.
- [ ] P02 Try hardware decoding on and off. Check for black frames, artifacts and sound drift.
- [ ] P03 Toggle normal, theater, fullscreen, corner mini-player and always-on-top PiP. Check window size, focus, position and single audio playback.
- [ ] P04 Pause and play in each mode. Controls hide when idle and stay visible while interacting with a menu or scrubber.
- [ ] P05 Use left and right arrows once, repeatedly and in opposite directions. Check five-second increments, correct animation side and reset.
- [ ] P06 Try J/L, 0–9, Home and frame stepping while paused. Check boundary behavior near the start and end.
- [ ] P07 Hover and drag across the timeline, including both edges at minimum width. Check preview frame, timestamp and fallback when no storyboard exists.
- [ ] P08 Change volume, mute and restore sound. Check the slider, key controls and displayed level agree.
- [ ] P09 Switch speed, captions, audio and quality together. Check sync and selected states after a stream refresh.
- [ ] P10 Watch more than five seconds, stop well before the end and restart. Reopen the video and verify saved position.
- [ ] P11 Finish a video and reopen it. Expect a fresh start. Check Shorts and live streams do not resume at a saved regular-video position.
- [ ] P12 Try queued playback, next, previous and autoplay disabled. Verify the expected item starts exactly once.
- [ ] P13 Open a live stream. Check live playback, available chat and behavior when seeking is unavailable.
- [ ] P14 Check chapters, clickable timestamps and SponsorBlock behavior with skipping enabled and disabled.
- [ ] P15 Open a downloaded video offline and seek through it. Remote recovery should not replace the local file.

## Accounts, privacy and feature regressions

- [ ] A01 Browse Home, Search, Shorts and channels signed out. Account-only actions prompt appropriately.
- [ ] A02 Sign in, switch accounts or channels, sign out and restart. Check that libraries and resume history remain isolated.
- [ ] A03 Use Incognito to watch a new video. Confirm it does not appear in saved local resume history or the signed-in watch history.
- [ ] A04 Pause watch history and restart. Verify history stays paused and watched positions are not recorded.
- [ ] A05 Clear local resume history and restart. Old positions stay cleared.
- [ ] A06 Observe connection destinations during startup, sign-in and idle time. No Neon sign-in reports or presence heartbeats should occur.
- [ ] A07 Verify the online counter is gone and settings, update notices and About show youtube-rs branding.
- [ ] A08 Search, open a channel, go back, go forward and refresh. Navigation and scroll position remain coherent.
- [ ] A09 Check subscriptions, Watch later, Liked videos, playlists and notifications. Confirm changes sync after refresh.
- [ ] A10 Start a download, cancel it and retry. Check progress, output file and playback.
- [ ] A11 In Music, check Home loads immediately and scrolling loads additional shelves. Play a track, open lyrics and switch back to video.
- [ ] A12 Open keyboard help and type search text containing shortcut letters. Playback stays unchanged during text entry.

## Display and endurance

- [ ] E01 Repeat S04–S08 at 100%, 125%, 150%, 175% and 200% scaling where supported. Check sidebar expanded and collapsed.
- [ ] E02 Resize continuously between the smallest allowed size and maximized. Move across displays with different scaling if available.
- [ ] E03 Watch continuously for two hours. Record memory, CPU, audio sync and dropped frames at start, 30, 60 and 120 minutes.
- [ ] E04 Scroll through 200 Shorts. Record memory and temporary storage every 25 clips. Check that use stabilizes and cleanup works after exit.
- [ ] E05 Repeat fullscreen, PiP and panel toggles 20 times. Check input responsiveness and resource use.
- [ ] E06 Sleep and wake the computer during playback. Verify playback resumes or presents a working retry action.

## Reporting

For each failure, record its ID, exact steps, expected and actual result, reproducibility, and a redacted screenshot or relevant log excerpt. Do not share tokens, cookies, account emails or private URLs. Report crashes, unexpected data sharing, data loss or installation failures first.

## Next development build — keyboard regression checks

- Focus the app outside a text field. Press Ctrl+B twice on Home and again on Watch. Check that the sidebar collapses and returns on Home and the overlay drawer opens and closes on Watch.
- Press Ctrl+Shift+Y twice. Check that Music opens, video playback stops and video Home returns without overlapping audio. Use Command instead of Ctrl on macOS.
- Open a regular video and press Alt+P (Option+P on macOS). Focus another window and check that the compact player stays above it. Focus the player again and repeat the shortcut to restore. Test Escape, maximized and fullscreen entry separately.
- Record original and restored dimensions and display scaling. A headless native Wayland test restored the Watch view at a smaller size. Verify the actual compositor and X11 separately. Window stacking depends on compositor support.
- Repeat with a search field or dialog active. Window shortcuts should leave the current task alone.

## Next development build — Windows Watch regression

- [ ] W01 Start from a fully closed app. Open the previously failing Bandai Namco Filmworks trailer directly, before visiting Shorts or hovering over a preview. Verify the first frame, audio and advancing timeline for 60 seconds.
- [ ] W02 Repeat after playing a Short. Compare startup with W01. Repeat signed out and signed in, then try a second unrelated video.
- [ ] W03 Open a previously downloaded local video immediately after launch. Confirm a visible image and advancing playback. Repeat with hardware decoding disabled.
- [ ] W04 Interrupt the connection long enough to drain the buffer. Reconnect and check that the current title, position, speed and audio remain correct. If the failure message appears, check that Try again resumes without requiring a restart.
- [ ] W05 Switch videos during recovery. Verify the previous stream never replaces the new one and audio never overlaps. Check that a live broadcast still opens and manual quality selection still works.

For failures, record package type, OS, GPU, renderer, hardware decoding, time to failure and whether the problem occurs before or after Shorts. Share only redacted retry messages. Exclude cookies, signed URLs and profile files.

## Windows regression checks after playback.3

- [ ] W06 With the same five-minute display timeout, play a regular video for seven minutes without touching the mouse or keyboard. Repeat with a live stream. Picture and audio should continue. Pause and verify the normal idle timeout applies again.
- [ ] W07 Pause live playback for 30 seconds. Resume and check that the estimated delay remains visible unless playback caught up. Select Go live and compare with a fresh stream. Repeat in fullscreen and the mini-player.
- [ ] W08 Hover over the mini-player, then pause it. Check for one set of controls. Try expand, fullscreen, mute, play and close.
- [ ] W09 With Data saver off, advance through 20 Shorts at a steady pace, then repeat rapidly. Count waits longer than one second. Check titles and channels against the playing clip, including 4:5 clips. Open the full description on a few clips.
- [ ] W10 Briefly interrupt the network after several clips preload. Check whether already prepared clips still start. Reconnect, then leave Shorts and check temporary files are released.
- [ ] W11 Change volume, mute and playback speed, then advance one clip at a time. Check for silence from the upcoming clip and verify the settings after each transition. Skip several clips quickly and scroll back. Verify that the title, comments and audio match the visible clip.
- [ ] W12 Compare a stream with DVR and one without. On a non-DVR stream, interrupt the network briefly while watching live and check for recovery. Repeat after an intentional pause. Resuming a DVR stream should preserve the delay until you select Go live.
- [ ] W13 Turn Data saver on while scrolling. Verify that upcoming downloads stop and the current clip continues. Check the temporary folder after leaving Shorts. Return with Data saver off and verify preloading resumes.
- [ ] W14 Play a regular video, note the time, and disconnect Wi-Fi for ten seconds. If the buffer lasts longer, repeat until playback stops. Check for a centered spinner with no background or text. Reconnect without pressing Try again. Verify playback continues near the stopped position and the loader disappears. Repeat in fullscreen.
- [ ] W15 Repeat W14 on a streaming Short with Data saver enabled to avoid preloaded clips. Check that a mid-clip interruption does not restart the loop. Verify a completed Short still loops. Repeat while switching to another Short before reconnecting. Only the selected clip should resume.
- [ ] W16 Pause while buffering, reconnect, and wait ten seconds. Verify playback stays paused until you press Play. Repeat with captions and a custom speed and verify both survive recovery. Try a longer outage. If automatic retries fail, check the Try again button.
