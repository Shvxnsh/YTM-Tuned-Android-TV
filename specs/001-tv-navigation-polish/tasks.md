# Tasks for TV navigation and Home polish

## Phase 1. Setup

- [ ] T001 Record Build 27 controller paths and performance baselines using `specs/001-tv-navigation-polish/quickstart.md` on Croma.

## Phase 2. Foundation

- [ ] T002 Trace current card registration, shelf identities, viewport reveal, and scope transitions in `src/ui/android_tv.rs`, `src/ui/pages.rs`, and `src/ui/widgets.rs`. Reuse the TV branch and identify a reproducible focus regression before changing routing.

## Phase 3. US1, browse and return (P1)

Independent check covers R1–R5 and R8 in the TV matrix.

- [ ] T003 [US1] Implement `BrowseCard.identity` and `BrowseCard.primaryAction` from [the state model](data-model.md) in `src/ui/widgets.rs` and `src/ui/pages.rs`. Keep artist and title attached to the primary action and route overflow via the TV card menu.
- [ ] T004 [US1] Update shelf movement, viewport reveal, and scope restoration for `SavedFocus.shelfIdentity` and `SavedFocus.cardIdentity` from [the state model](data-model.md) in `src/ui/android_tv.rs`. Cover shortened and disappearing shelves in the existing focus tests.
- [ ] T005 [US1] Exercise focus and Back paths on the Croma using `specs/001-tv-navigation-polish/quickstart.md`.

## Phase 4. US2, clear focus (P2)

Independent check covers R6 in the TV matrix.

- [ ] T006 [US2] Apply a single focus treatment to shared TV controls and a smaller selection cue to the Lyrics and Queue tabs in `src/ui/android_tv.rs`, `src/ui/widgets.rs`, and `src/ui/nowplaying.rs`.
- [ ] T007 [US2] Verify contrast and actual OK behavior across the three TV theme cases in `specs/001-tv-navigation-polish/quickstart.md`.

## Home delivery. US3, find music without signing in (P1)

Independent check covers R7–R11 in the TV matrix.

- [ ] T008 [US3] Record and persist `LocalPlay.track` and `LocalPlay.generation` from [the state model](data-model.md) in `src/ui/responses.rs` and `src/ui/mod.rs`. Add Clear listening history in the TV settings within `src/ui/pages.rs` and translate it in `locales/en-US/`.
- [ ] T009 [US3] Render `HomeShelf.kind` and `HomeShelf.items` from [the state model](data-model.md) in `src/ui/pages.rs`. Reuse guest Quick picks, song radio, and the chart data path in `src/backend.rs` and `src/ytm.rs`. Keep seasonal and mood shelves out of TV Home and keep moods reachable in Explore.
- [ ] T010 [US3] Verify signed-out first launch, history ordering, persistence, clearing, chart failure, and stable focus through a late refresh using `specs/001-tv-navigation-polish/quickstart.md`.

## Final phase. Verification

- [ ] T011 Run the existing Rust checks from `Cargo.toml` and package an ARM32 test build using the existing TV workflow in `.github/workflows/`.
- [ ] T012 Verify the signed in-place upgrade and repeat all Croma paths and performance samples against Build 27 using `specs/001-tv-navigation-polish/quickstart.md`.

## Dependencies and implementation order

T001 and T002 establish the baseline. Deliver T008 and T009 first so the navigation polish and Croma checks use the final Home shelves. US2 tab styling can be validated independently of Home. Check Browse to Lyrics and Back again after integrating all three stories.

| Requirements | Tasks | Acceptance |
| --- | --- | --- |
| FR-001 and FR-002 | T003–T005 | SC-001, R1–R5 and R8 |
| FR-003 | T006–T007 | SC-002, R6 |
| FR-004 and FR-006 | T008–T010 | SC-003, R7–R11 |
| FR-005 | T011–T012 | SC-004, R1–R11 and frame/input observations |

## Expanded release tasks

Complete the TV changes before T011 and the final Croma run. T022 finishes release preparation after the device checks.

- [ ] T013 **Player bar.** Keep cover art and track info together in the top bar. Make Play/Pause the largest transport control, with Previous and Next beside it. Move Refresh and Account into a labeled menu. The track tile opens Now Playing. Verify FR-007 with R12.
- [ ] T014 **Card typography and spacing.** Use bold shelf headings, medium song titles, and quieter artist text. Reserve two title lines and consistent artwork sizes. Leave room at screen edges for the complete focus outline and let the next shelf peek into view. Verify FR-008 with R13.
- [ ] T015 **Lyrics.** Keep album colors moving whenever TV Lyrics is visible, including while paused and across theme changes. Use a moving fallback palette until artwork is available. Preserve the existing lyric text size. Provide independent romanization and translation controls when available, manual scrolling, and Resume autoscroll. Omit TV Lyrics motion and size switches. Verify FR-009 with R14.
- [ ] T016 **Themes.** Preview a focused Play/Pause button and a sample lyric line before applying a theme. Use one neutral focus outline. Mark the active Lyrics or Queue tab separately. Keep the controls in consistent positions. Verify FR-010 with R15.
- [ ] T017 **TV Settings.** Put Themes, Lyrics, and Playback first. Group occasional desktop-derived options under Advanced. Right enters a category and Back returns to the originating option. Keep About easy to find with Made by Airious prominent and the original grapedjuice credit beneath. Verify FR-011 with R16.
- [ ] T018 **Song menu and queue.** Put Play next, Add to queue, Start radio, and Like in one menu. Indicate when Like needs an account. Offer Move up, Move down, and Remove for upcoming songs. Return focus to a sensible neighbor after removal. Verify FR-012 with R17.
- [ ] T019 **Search and session resume.** Offer recent searches with a Clear action and a visible Search entry. On relaunch, let the user resume the saved TV queue from the top player. Keep the first Home tile available for recommendations. Verify FR-013 with R18.
- [ ] T020 **Long listening.** Expose the existing sleep timer in the playback menu. Add an optional separate dim screen outside Lyrics for listening at night. A directional press reveals the controls without skipping a song. Verify FR-014 with R19.
- [ ] T021 **Recovery.** Give a slow stream, an offline feed, unavailable lyrics, and provider verification distinct messages. Offer Retry for recoverable failures and Back when nothing is available. Keep usable shelves and playback controls accessible. Verify FR-015 with R20.
- [ ] T022 **Release and installation.** Upgrade over Build 27 with the existing signing identity and package. Verify the APK checksum and ARM32 compatibility. After acceptance, update the standalone repository with real Croma screenshots, release notes, and the copyable Downloader link. Verify FR-016 with R21.

- [ ] T023 **Hindi rendering.** Capture the provider line and timing boundaries. Shape intact word or script runs, map highlights to the shaped clusters, and use a licensed fallback where device coverage is missing. Verify FR-017 with R22 before release.
