# Implementation plan for TV navigation and Home polish

**Revised** 2026-12-09
**Specification** [TV navigation and Home polish](spec.md)

## Summary

Make the existing TV layout easier to operate. Put useful music on the first screen, including for signed-out listeners. Replace the promotional shelf with Recommendations, Recently played, and Trending. Use the existing D-pad focus model for each new shelf.

## Technical context

- **Stack** Rust 2024, egui/eframe, and the existing Android NativeActivity bridge.
- **Target** Croma SWTV-22AE-FHD on Android 11 and the ARM32 build. Use the TV runtime checks to preserve phone and desktop behavior.
- **State** Use the current focus scope, guest Home data, and public regional charts. Store a bounded local list in app storage. The history starts empty on upgrade and contains no account credentials.
- **Performance** Compare with Build 27 using [the same device procedure](quickstart.md). Measure the cost of moving the backdrop while Lyrics is visible. Start with the existing cached gradient. Capture a failing Hindi line and its timestamps before changing the renderer.
- **Checks** Use existing Rust test and lint commands, then validate the signed upgrade and navigation on Croma.

## Project rules

Follow the existing contribution guide. Use TV-specific paths at shared rendering points. Add user-facing strings through the existing English locale and translation calls. The phone companion adds a QR encoder and uses the existing HTTP stack.

## Design

1. Capture Build 27's matched Home and Lyrics baseline. Render three TV shelves ahead of remote polish so the navigation tests use the real layout. Keep stable shelf and item identities as asynchronous data arrives.
2. Record the current track after the audio engine confirms the active generation started. Reuse the app's TV detection and storage. Deduplicate by track ID and cap the list at 20. Record a generation once so clearing history during a song leaves it clear until another playback starts.
3. Select the freshest eligible local track for the first recommendation card. Reuse the existing song radio action on OK. Without history, use public Quick picks or public charts. Load charts through the existing regional provider path and share the result with Explore where practical. Use the existing explicit-content filter across the shelves.
4. Give every card one primary focus stop. Restore shelf and item by identity when Back returns from a playlist or Lyrics. Keep the active tab marker distinct from the neutral D-pad highlight.
5. Run the [TV interaction contract](contracts/tv-navigation.md) and [Croma test matrix](quickstart.md). Ship a signed ARM32 update after the signed-out, focus, and upgrade checks. Use the delivery order below for the expanded TV scope. Phone integration has its own compatibility checks.

| Existing area | Role |
| --- | --- |
| `src/ui/android_tv.rs` | Target registration, directional navigation, scroll and scope restoration |
| `src/ui/pages.rs`, `src/ui/widgets.rs` | Home shelves, clear-history action, card rendering and focus visuals |
| `src/ui/mod.rs`, `src/ui/responses.rs` | Restore and save local history, record confirmed playback |
| `src/backend.rs`, `src/ytm.rs` | Guest picks, public regional charts and existing song radio |
| `src/ui/nowplaying.rs`, `src/ui/karaoke.rs` | Playback and lyrics controls, focus and text |
| `locales/en-US/` | New or reused labels |
| `android/AndroidManifest.xml`, `.github/workflows/` | Confirm package and ARM32 release behavior through existing configuration |

[Research decisions](research.md) · [State model](data-model.md) · [Tasks](tasks.md)

## Next build delivery order

1. Record the Build 27 baseline and verify Hindi shaping and font coverage first (R22). Check background motion at the current type size (R14). Implement signed-out Home and local history, then check the actual shelves with the remote.
2. Settle focus routing, top playback controls, card geometry, and type sizes before applying themes.
3. Deliver Lyrics, theme previews, and TV Settings together so every preference can be tested from its normal entry point.
4. Finish queue actions, Search, session resume, sleep controls, and failure recovery.
5. Run the full Croma matrix before preparing release assets.

| Area | Planned experience | Acceptance |
| --- | --- | --- |
| Player bar | Keep cover art and track info together in the top bar. Make Play/Pause the largest transport control, with Previous and Next beside it. Move Refresh and Account into a labeled menu. The track tile opens Now Playing. | R12 |
| Card typography and spacing | Use bold shelf headings, medium song titles, and quieter artist text. Reserve two title lines and consistent artwork sizes. Leave room at screen edges for the complete focus outline and let the next shelf peek into view. | R13 |
| Lyrics | Keep album colors moving whenever TV Lyrics is visible, including while paused and across theme changes. Use a moving fallback palette until artwork is available. Preserve the existing lyric text size. Provide independent romanization and translation controls when available, manual scrolling, and Resume autoscroll. Omit TV Lyrics motion and size switches. | R14 |
| Themes | Preview a focused Play/Pause button and a sample lyric line before applying a theme. Use one neutral focus outline. Mark the active Lyrics or Queue tab separately. Keep the controls in consistent positions. | R15 |
| TV Settings | Put Themes, Lyrics, and Playback first. Group occasional desktop-derived options under Advanced. Right enters a category and Back returns to the originating option. Keep About easy to find with Made by Airious prominent and the original grapedjuice credit beneath. | R16 |
| Song menu and queue | Put Play next, Add to queue, Start radio, and Like in one menu. Indicate when Like needs an account. Offer Move up, Move down, and Remove for upcoming songs. Return focus to a sensible neighbor after removal. | R17 |
| Search and session resume | Offer recent searches with a Clear action and a visible Search entry. On relaunch, let the user resume the saved TV queue from the top player. Keep the first Home tile available for recommendations. | R18 |
| Long listening | Expose the existing sleep timer in the playback menu. Add an optional separate dim screen outside Lyrics for listening at night. A directional press reveals the controls without skipping a song. | R19 |
| Recovery | Give a slow stream, an offline feed, unavailable lyrics, and provider verification distinct messages. Offer Retry for recoverable failures and Back when nothing is available. Keep usable shelves and playback controls accessible. | R20 |
| Release and installation | Upgrade over Build 27 with the existing signing identity and package. Verify the APK checksum and ARM32 compatibility. After acceptance, update the standalone repository with real Croma screenshots, release notes, and the copyable Downloader link. | R21 |

## QR phone companion

Use the [phone companion plan](../../docs/PHONE-COMPANION.md) for local pairing, search, playback, and Croma checks.

See the [prioritized source review](review.md) for the evidence, device checks, and release order.
