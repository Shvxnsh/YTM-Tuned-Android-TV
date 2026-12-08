# YTM Tuned for Android TV — next build roadmap

Build 27 is the baseline on the Croma SWTV-22AE-FHD running Android 11 with the ARM32 APK. The next build focuses on readable Lyrics, predictable remote navigation, and a useful signed-out Home. After those core changes pass on the Croma, prioritize QR phone search. Validate playlist import and adaptive transitions separately.

## Build 30 preview status

The preview includes the three-device companion with TV media volume, curated TV Home, local listening and search history, Hindi shaping and a bundled fallback font, animated Lyrics while paused, TV queue controls and playback settings, an opt-in dim screen, Spotify export matching from the companion, and album-aware gapless and crossfade selection.

The next release checks cover repeated wake from the Croma screensaver, expanded Hindi and mixed-script samples, complete settings and queue focus traversal, and a matched performance comparison. Beat-matched transitions, theme previews, and Pin to Home are follow-up work.

## Release order

| Order | Scope | Ready when |
| --- | --- | --- |
| 1 | Hindi lyrics, animated artwork colors, D-pad and Settings, signed-out Home, and playback polish. | Build 27 comparison and the physical-remote checks pass. |
| 2 | QR phone search and queue control, with the original YTM Tuned TV and mobile layout. | Phone search and playback stay in sync with the TV, including reconnects and D-pad actions. |
| 3 | Spotify playlist import and adaptive song transitions. | Imported playlists preserve order and flag uncertain matches. Transitions pass the Croma audio and Lyrics checks. |

Phases 1 and 2 are the next-build target. Include playlist import and adaptive transitions if their device checks pass. Live Spotify account integration depends on a supported playlist transfer workflow.

## 1. Lyrics rendering and performance

- Capture an affected Hindi song and timestamp. Compare the provider text and timings with the rendered line. The current karaoke path can shape fragments independently and split overlong words by Unicode scalar. Preserve whole shaping clusters across timing and wrapping so matras, conjuncts, and nukta stay attached. Check Android font selection and supply a licensed Devanagari fallback where system coverage is missing.
- Keep the current lyric text size and the full-screen layout with artwork and transport controls on one side and lyrics on the other. Hide the browse Now Playing bar in Lyrics. Preserve synced highlighting, manual scrolling, Resume autoscroll, and independent romanization and translation controls when available.
- Keep the album-color backdrop moving whenever TV Lyrics is visible, including while paused, switching themes, or waiting for artwork. Use a moving fallback palette until the cover colors are ready. Lyrics has fixed motion behavior and uses the existing text size, so its settings can focus on lyric content.
- Reuse the cached gradient and stop scheduling its animation when Lyrics closes. Compare input response and scrolling with Build 27, including during playback, seeking, and track changes. Test timed and plain Hindi, mixed Hindi and English, alternate themes, and missing font coverage. [Source review](../specs/001-tv-navigation-polish/review.md)

## 2. Home, Now Playing, and D-pad

- Replace the promotional lead shelf with **Recommendations**, then **Recently played**, then **Trending**. On a fresh signed-out profile, lead with publicly available Quick picks or regional charts. Once history exists, seed the first recommendation from a recent eligible song and reuse Start radio. Keep the explicit-content filter and put mood browsing in Explore.
- Save up to 20 unique tracks locally after confirmed playback starts. Keep the newest first, persist across relaunch, and offer a clear-history action. Give an empty history or unavailable chart a useful message. Keep the rest of Home usable if one shelf fails.
- Keep Now Playing at the top of browse screens so shelves scroll below it. Group artwork and track info into one card that opens Now Playing. Make Play/Pause the most prominent transport button, with Previous and Next beside it. Put Refresh and Account in a labeled menu.
- Use one D-pad stop per song card. Treat the title and artist as text within that card. Put extra actions in the song menu. Down moves to the nearest aligned card in the next shelf. Back restores the originating card or Settings row. Feed refreshes and theme changes keep focus on the current item when it is still available.
- Use a muted neutral focus highlight that stays visible on light, dark, and album-tinted themes. Give selected tabs their own cue. Use consistent artwork sizes, up to two lines for card titles, quieter artist text, and enough margin for the full focus highlight. Keep control positions consistent across themes.

- If the three Home shelves and focus restoration pass, add **Pin to Home** for albums and playlists in a small shelf below Trending. Keep Daylist as a follow-up once local history can support useful time-of-day mixes. [ShadeTube Daylist source](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/app/Daylist.cpp#L262)

## 3. Settings and everyday playback

- Put **Themes**, **Lyrics**, and **Playback** first in Settings. Group occasional desktop-oriented options under Advanced. Right opens the category and Back returns to its row. Offer theme previews with a focused Play/Pause button and a sample lyric line. In About, make **Made by Airious** prominent and credit **grapedjuice** as the original creator beneath it.
- Make the existing Lyrics source picker, Earlier/Later, and Reset timing reachable with the D-pad. Give Reset timing its own OK action and test that Back returns to the originating control.
- Group Play next, Add to queue, Start radio, and Like in one song menu. Label account-only actions. Let the remote reorder or remove upcoming songs and keep focus near the edited item.
- Add recent searches with a clear action and an easy-to-find Search entry. Offer a resume action from the top player for the saved TV queue, restoring position where supported.
- Surface the sleep timer in the playback menu. Offer a separate dim listening screen outside Lyrics, with any directional press restoring its controls without skipping the song. Check what happens when the Croma’s own screensaver starts.
- Give slow playback, an offline feed, unavailable lyrics, and provider verification distinct messages. Offer Retry where recovery is possible and an easy Back path. Preserve useful shelves, player controls, and the current queue when a request fails.

## 4. Phone search, playlist import, and song transitions

### What ShadeTube’s code does

| Area | Observed in source | YTM Tuned implementation direction |
| --- | --- | --- |
| Phone remote | A browser client debounces search and sends play or queue actions. The host resolves the selected result and uses its normal player. Live state returns to the browser through server-sent events. [Browser client](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/assets/remote/app.js#L1023) · [Host search and queue actions](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/app/RemoteControl.cpp#L734) · [HTTP responses](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/app/RemoteHttp.cpp) | Use TV-side search, one authoritative queue, a small phone UI, and opt-in per-device pairing. Keep TVs and phones on the same Wi-Fi for the first release. |
| Spotify library | ShadeTube keeps account state separately, reads Spotify playlists and folders, and plays matched YouTube recordings. Its desktop sign-in uses web-player sessions. [Account storage](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/spotify/Accounts.cpp#L85) · [Playlist tree parser](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/spotify/PlaylistTree.cpp#L46) · [Playback description](https://github.com/shadesofdeath/ShadeTube#readme) | Import the user’s own playlist export first. Review the permitted integration path before committing to live library sign-in. |
| AutoMix | The player prefetches the next song. The audio engine analyzes parts of both tracks, then the planner picks a transition using timing and phrase cues. [Prefetch](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/player/Player.cpp#L1095) · [Audio engine](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/audio/AudioEngine.cpp#L234) · [Transition planner](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/audio/AutoMix.cpp#L495) | Build on YTM Tuned’s crossfade and gapless paths. Limit analysis to the upcoming transition and preserve a reliable handoff under load. |
| Android and design | ShadeTube’s checked-in Android CI builds ARM64. Its theme and UI modules are separate from the transition planner. [Android workflow](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/.github/workflows/android.yml#L44) · [Theme specification](https://github.com/shadesofdeath/ShadeTube/blob/0d046fb836e45b52374b08a8e14b3646fdd3be6d/src/gfx/ThemeSpec.h) | Use our Rust/egui ARM32 build and test the adapted UI and audio on the Croma. |

### Phone companion

[Implementation plan](PHONE-COMPANION.md)

The live ShadeTube remote showed a browsable Now Playing screen, persistent mini-player, and Now Playing, Queue, Search and Library tabs. A typed search returned songs with Play next beside each result. Use that short path as the reference for YTM Tuned.

- Add **Connect phone** to TV Search and a companion page in Settings. The TV displays a QR code and approves the pairing on the same Wi-Fi. Once paired, the phone can search songs, albums, playlists and artists, view the queue, and control playback. Each track shows Play now and Play next. The phone and D-pad share the same playback and queue state.
- Keep pairing opt-in, with an expiring code and a way to disconnect individual phones on the TV. Check Android Chrome and iPhone Safari, search while a track plays, immediate play and queue insertion, reconnect after a Wi-Fi interruption, and revocation. Exercise repeated requests on the Croma while Lyrics is visible to catch frame drops or stale track updates.
- Use an original YTM Tuned design inspired by ShadeTube's warm charcoal surfaces, large artwork, and vivid single accent. Use larger Settings categories with clear selected and focused states for the D-pad. Give the mobile companion a thumb-friendly search field and persistent playback controls. Keep Now Playing at the top on TV browse screens and the album-color motion in full-screen Lyrics.

### Spotify playlists

- Start with importing the user's own Spotify playlist export into Library. Preview the matches against the YouTube Music catalog, preserve playlist order, and let the listener review missing or ambiguous versions. Keep the import opt-in and verify playback with an imported playlist before adding more formats.
- Live Spotify sign-in requires a supported integration with permission for the intended cross-service workflow. Spotify's developer policy restricts combining its platform with other services' streams and makes a specific allowance for users transferring their own playlists' metadata. For now, use the first-party account-data export as the import input. [Spotify developer policy](https://developer.spotify.com/policy#iii-some-prohibited-applications) · [Spotify account-data contents](https://support.spotify.com/article/understanding-my-data/)

### Adaptive song transitions

- Verify YTM Tuned's existing gapless and crossfade paths first. Prototype opt-in beat-aware transitions that analyze the next track ahead of playback. Use a short crossfade or clean handoff when a reliable beat match is unavailable. Preserve seamless album sequences and let the sleep timer finish the current song as requested.
- Keep audio analysis off the UI thread and limit it to the upcoming transition. On the Croma, verify uninterrupted playback, correct lyric timing and queue advancement, seek or skip mid-transition, and behavior when the next track is still buffering. Release adaptive transitions once they pass against the Build 27 performance baseline. [ShadeTube AutoMix implementation notes](https://github.com/shadesofdeath/ShadeTube/blob/main/docs/DEVELOPMENT.md#380-automix) · [Apple Music AutoMix behavior](https://support.apple.com/guide/iphone/transition-songs-iphadf2fe1f4/ios)

## ShadeTube design notes

The live Windows app uses warm charcoal surfaces, a single vivid accent and generous space between groups. Home gives one artwork-led feature most of the attention, followed by compact shortcuts. Search starts with one prominent field and recent searches. Settings shows concise categories and expands the one you need. Playback stays in a consistent place as pages change.

For TV, use the first Recommendations card as the visual focal point. Keep the three planned shelves easy to scan with a remote. Put Search on TV and Connect phone beside each other at the top of Search. Group Settings into a short category list and put detailed controls one level deeper. Use the accent on primary actions and progress while keeping a distinct, neutral focus outline. Keep the TV player at the top with a few essential controls. Use static artwork tints on browse pages and the existing moving album colors in full-screen Lyrics.

## Release checks

- Use the physical remote on the Croma for Home, Settings, the top player, Lyrics, Queue, and Back. Hold a direction, release, and press OK immediately. Confirm the highlighted action matches what opens. Compare browsing and Lyrics responsiveness with Build 27 using the same song and theme. Check signed-out startup, poor Wi-Fi, and relaunch. [Croma test matrix](../specs/001-tv-navigation-polish/quickstart.md)
- Verify the intended signed ARM32 APK installs over Build 27 with the same package and signing identity. Check that settings carry over. Match the SHA-256 checksum to the released APK, and follow the Downloader instructions on the TV to confirm the stable link installs that same build.
- After Croma acceptance, publish the APK, checksum, release notes, and real TV screenshots to the standalone **Shvxnsh/YTM-Tuned-Android-TV** repository. Add copyable Downloader steps and the direct latest-build link to the README. Align the site and privacy text with the Android app and keep the original project attribution. [GitHub repository](https://github.com/Shvxnsh/YTM-Tuned-Android-TV)

[Specification](../specs/001-tv-navigation-polish/spec.md) · [Implementation plan](../specs/001-tv-navigation-polish/plan.md) · [Task list](../specs/001-tv-navigation-polish/tasks.md)
