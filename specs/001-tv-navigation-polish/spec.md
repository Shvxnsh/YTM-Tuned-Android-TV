# Feature specification for TV navigation and Home polish

**Created** 2026-12-08
**Status** Draft
**Target** YTM Tuned on the Croma SWTV-22AE-FHD, using Build 27 as the baseline.

## User scenarios and testing

### US1. Browse and return to the same card (P1)

From a Home shelf, I can reach the next song or playlist, open it, and return to my place with the TV remote. Test by crossing two populated shelves, moving past the visible edge, opening a playlist, and backing out.

- On a shelf, Left and Right move across cards. Up and Down prefer the corresponding column of the next populated shelf. A short shelf uses its nearest available card.
- Cover art, title, and artist form a single focus stop. An optional menu has an intentional route from the card.
- The focused card and title scroll fully into view. Back from a detail page or Lyrics restores the prior card and shelf position when available.

### US2. Know what OK will do (P2)

From the couch, I can tell which tab is active and which control will respond to OK. Test independently in Lyrics by moving focus from Lyrics to Queue without opening it, then pressing OK and moving to Play/Pause.

- The active tab stays marked while one distinct highlight follows the remote. The highlight is legible on light, dark, and artwork-tinted surfaces.
- Lyrics keeps the immersive view. The global playback bar is available at the top while browsing.

### US3. Find music without signing in (P1)

The first card on TV Home starts a recommended mix. I can replay music heard on this TV or find songs from the regional charts. Test signed out on a fresh profile, after playing songs, and after relaunching.

- Show Recommendations, Recently played, and Trending in that order. Move mood browsing to Explore and keep seasonal promotions out of these shelves.
- Start with guest quick picks when available. Use a chart pick when guest quick picks are missing. After listening, offer a mix based on the latest eligible song played on this TV. Label the source of the mix.
- Show local plays newest first. Show a short empty message until a song successfully starts. Provide a TV-only Clear listening history action.
- Show regional chart tracks or playlists in Trending. If the charts fail, use a clearly identified trending section from the Home feed when available. Otherwise show an unavailable state with a retry action.

### Edge cases

A shelf can refresh, disappear, contain fewer cards than its neighbor, or fail to load. If the original card disappears, choose the nearest available card in its shelf, then a visible actionable fallback. Empty or unreadable history leaves public recommendations and chart browsing usable. A slow chart response or history update preserves the focused card when it still exists. Holding Down keeps moving through shelves at the remote's repeat rate.

## Requirements

- **FR-001** Each browsable card presents one primary focus stop. Arrow navigation respects shelf order, and the focus target scrolls into view.
- **FR-002** Returning from a detail page or player restores focus using the prior card and shelf, with a deterministic fallback after changes.
- **FR-003** TV controls visually distinguish focus from selection across the supported themes, including the Lyrics and Queue tabs.
- **FR-004** TV Home shows Recommendations, Recently played, and Trending in a stable order. Recommendations use guest picks or chart picks until listening history provides a suitable seed. Trending provides an honest fallback or retry.
- **FR-005** Browse, Lyrics, and playback retain their established entry points and remain responsive during held D-pad input and synchronized lyrics playback.
- **FR-006** The TV remembers at most 20 distinct successfully started tracks across restarts and supports clearing that history without a Google account.

### Key entities

- **Browse card** A playable or openable entry in a music shelf.
- **Saved focus** The card and shelf the listener can return to after opening another screen.
- **Home shelf** An ordered collection of recommendation, history, or chart items shown on Home.

## Success criteria

- **SC-001** Pass the remote navigation paths in the Croma test matrix. Each arrow moves to one intended control, with zero metadata stops and zero lost-focus cases.
- **SC-002** In a dark, light, and artwork-tinted theme, identify the action OK would trigger on Lyrics, Queue, and Play/Pause before activating it.
- **SC-003** On a signed-out Croma, play public recommendations on first launch, confirm the next recommendation reflects a recent play, and confirm Recently played survives a relaunch. Verify that clearing local history returns the first card to public suggestions and that Trending handles a chart failure.
- **SC-004** Compared with Build 27 on the same TV, median and p95 frame interval and p95 input-to-visible-focus time stay within 10% on matched browse and lyrics scenarios, where measurable. Record the measurement method and results.

## Assumptions

The first milestone covers the TV experience. Phone features have separate release criteria in the roadmap. Guest recommendations use public catalog data and the TV's own listening history. The ARM32 Android TV build is the primary test target. The performance threshold is a proposed release target.

## Expanded release requirements

- **FR-007** **Player bar.** Keep cover art and track info together in the top bar. Make Play/Pause the largest transport control, with Previous and Next beside it. Move Refresh and Account into a labeled menu. The track tile opens Now Playing.
- **FR-008** **Card typography and spacing.** Use bold shelf headings, medium song titles, and quieter artist text. Reserve two title lines and consistent artwork sizes. Leave room at screen edges for the complete focus outline and let the next shelf peek into view.
- **FR-009** **Lyrics.** Keep album colors moving whenever TV Lyrics is visible, including while paused and across theme changes. Use a moving fallback palette until artwork is available. Preserve the existing lyric text size. Provide independent romanization and translation controls when available, manual scrolling, and Resume autoscroll. Omit TV Lyrics motion and size switches.
- **FR-010** **Themes.** Preview a focused Play/Pause button and a sample lyric line before applying a theme. Use one neutral focus outline. Mark the active Lyrics or Queue tab separately. Keep the controls in consistent positions.
- **FR-011** **TV Settings.** Put Themes, Lyrics, and Playback first. Group occasional desktop-derived options under Advanced. Right enters a category and Back returns to the originating option. Keep About easy to find with Made by Airious prominent and the original grapedjuice credit beneath.
- **FR-012** **Song menu and queue.** Put Play next, Add to queue, Start radio, and Like in one menu. Indicate when Like needs an account. Offer Move up, Move down, and Remove for upcoming songs. Return focus to a sensible neighbor after removal.
- **FR-013** **Search and session resume.** Offer recent searches with a Clear action and a visible Search entry. On relaunch, let the user resume the saved TV queue from the top player. Keep the first Home tile available for recommendations.
- **FR-014** **Long listening.** Expose the existing sleep timer in the playback menu. Add an optional separate dim screen outside Lyrics for listening at night. A directional press reveals the controls without skipping a song.
- **FR-015** **Recovery.** Give a slow stream, an offline feed, unavailable lyrics, and provider verification distinct messages. Offer Retry for recoverable failures and Back when nothing is available. Keep usable shelves and playback controls accessible.
- **FR-016** **Release and installation.** Upgrade over Build 27 with the existing signing identity and package. Verify the APK checksum and ARM32 compatibility. After acceptance, update the standalone repository with real Croma screenshots, release notes, and the copyable Downloader link.

**FR-017** Hindi lyrics must preserve matras, conjuncts and nukta across timing and wrapping boundaries at the existing TV text size. Verify through the actual TV renderer (R22).
