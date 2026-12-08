# Research decisions for TV navigation and Home polish

## Extend the existing focus map

The TV layer already has shelf-aware targets, scope memory, and tests for horizontal movement, vertical preference, offscreen cards, and modal focus. Update the registrations and restore rules first. This keeps shared desktop UI behavior and builds on the existing test cases. [TV source](../../src/ui/android_tv.rs)

## Reuse public catalog data and local playback state

Build 27's Home shows provider shelves in response order, so seasonal promotions can appear first. Library history is requested only while signed in. Use the audio engine’s started signal to keep a device-local history. Reuse the guest Home feed, public regional charts, and the existing song radio path. Keep chart requests out of the per-frame loop and show the public recommendation while chart data loads. [Home rendering](../../src/ui/pages.rs) · [Playback event handling](../../src/ui/responses.rs) · [Public chart and radio requests](../../src/ytm.rs)

## Give focus and selection different visual cues

Use an outline and tonal fill for keyboard focus and a small persistent active marker for selection. This makes the action behind OK distinguishable in the Lyrics and Queue tabs. [Android TV focus guidance](https://developer.android.com/design/ui/tv/guides/styles/focus-system)

## Isolate phone features from the first milestone

The QR companion uses the existing player and YouTube Music catalog. The [implementation plan](../../docs/PHONE-COMPANION.md) sets out pairing, playback and Croma checks.
