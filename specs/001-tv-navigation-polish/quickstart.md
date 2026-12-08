# Croma remote test matrix

Use the Croma with the factory remote and a signed APK that upgrades Build 27. Use remote input through ADB to repeat the same navigation sequence and collect timing where available. Start with the same TV display and app theme settings for both builds.

| Check | Action | Expected |
| --- | --- | --- |
| R1 | Move Left and Right across a music shelf | One stop per card, including artist and title |
| R2 | Go Down from a full shelf into a shorter shelf, then Up | Nearest aligned card is visible in both directions |
| R3 | Hold Down and go past the initial screen | Shelves scroll under the top player, with visible focus throughout |
| R4 | Open a playlist and press Back | The originating card is restored |
| R5 | Open Lyrics from Browse and press Back | Browse focus is restored. Lyrics has its own controls and active tab. |
| R6 | Focus Queue on the Lyrics tab. Press OK, then focus Play/Pause. | Active tab and focus are distinct in dark, light, and artwork-tinted themes |
| R7 | Open TV Home on a clean signed-out profile and press OK on the first card | A public recommendation plays. Recently played explains its empty state and Trending shows charts when available. |
| R8 | Play A, then B, then A again. Open Home. Refresh a shelf with a focused card. | A appears first and only once, B follows, and the first recommendation uses the latest eligible play. Focus stays on the same card if present and has a visible fallback if removed. |
| R9 | Relaunch the app signed out, then clear local listening history while a song is playing | History persists across relaunch. Clearing it returns recommendations to public picks and leaves history empty until the next song starts. |
| R10 | Simulate a failed chart request, then retry after recovery | The Trending shelf uses a genuine trending fallback or shows a reachable Retry. The other shelves stay usable. |
| R11 | Allow a late chart response while focused on Recently played. Open moods in Explore. | Focus stays on the same card. All three Home sections retain their order and mood filters are reachable in Explore. |

## Additional Croma checks

| Check | Area | Procedure and expected result |
| --- | --- | --- |
| R12 | Player bar | Switch between Home, Explore, and Lyrics in all three theme cases. Verify transport order, full-screen Lyrics, and return focus. |
| R13 | Card typography and spacing | Inspect long Hindi and English titles on the Croma at 720p. Check the leftmost and rightmost cards and the bottom visible row for clipped text or outlines. |
| R14 | Lyrics | Play a timed Hindi track and an English track, seek, scroll manually, and resume. Compare typography to Build 27 at the same viewport. Confirm movement while paused, after switching themes, with old flat-background settings, and before artwork loads. Check the top player is hidden and animation work stops after leaving Lyrics. |
| R15 | Themes | Preview, apply, and reopen a dark, light, and album-colored theme. Verify that the selected theme persists and the remote highlights the action OK will trigger. |
| R16 | TV Settings | Change a lyric option, return to the same category, open About, and exit using only the factory remote. |
| R17 | Song menu and queue | From a signed-out shelf, add two songs, reorder them, and remove one. Current playback continues and the resulting queue order matches the remote actions. |
| R18 | Search and session resume | Repeat and clear a search with the D-pad. Relaunch during a saved queue and verify the displayed song, queue order, and position for tracks where resume is supported. |
| R19 | Long listening | Set and cancel a timer, test end-of-song sleep, and enter and leave the dim view. Check actual playback during the TV screensaver on the Croma. |
| R20 | Recovery | Disconnect and restore Wi-Fi, try a track without synced lyrics, and exit a verification prompt. Confirm recovery preserves the current queue and focus. |
| R21 | Release and installation | Install as an update, verify retained settings, and follow the README download path to the same APK. Publish measurements and compatibility for the devices actually tested. |
| R22 | Hindi lyrics | Compare a reported track at the failing timestamp with its raw provider text and a known-good rendering. Exercise plain, line-timed, and syllable-timed Hindi, a split conjunct, a long wrapped line, and mixed English/Hindi. Check default and alternate themes, romanization on/off, and missing system font fallback at the existing size. |

## Performance comparison

For performance, sample matched 15-second navigation and synchronized-lyrics runs three times per build if the device tools allow it. Use the same song, theme, viewport, and input rhythm. Save median and p95 frame interval and p95 input-to-visible-focus time where available. If a metric cannot be collected, label it unverified and report the observed behavior. Run the existing Rust checks and test sustained playback through the navigation sequence.
