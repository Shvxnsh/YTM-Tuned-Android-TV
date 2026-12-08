# Next TV build review

Build 27 is the comparison point. This is a source and asset review. The latest reported Hindi failure and input latency still need a matched Croma recording.

| Order | Finding | Next action and evidence of success |
| --- | --- | --- |
| 1 | The synced TV renderer shapes timing fragments individually and splits overlong tokens into Unicode scalars. A provider boundary can put a vowel sign or half of a conjunct in its own layout. The vendor shaper only sees the text it receives. | Capture one failing timestamp and raw line. Shape intact runs once and apply timing highlights to cluster positions. Compare intact and split timings for the same Hindi word, wrapped and mixed-script lines, on the Croma. Existing ignored Hindi image tests render whole strings and miss this path. |
| 2 | None of the 22 bundled fonts covers Devanagari. Android checks a fixed list of system font paths. Missing glyphs and incorrectly shaped glyphs need different tests. | Check the face selected on the Croma. Supply a licensed fallback for builds with insufficient coverage. Test missing glyphs separately from timing and compare default and alternate themes at the current size. |
| 3 | The TV backdrop can return a solid fill or freeze because of playback state and inherited animation settings. | Keep its cached album-color gradient moving whenever Lyrics is visible, including while paused. Keep the current text size and a moving fallback for missing artwork. Check seek, track change, Back, theme switching, and hidden-screen repaint cost. |
| 4 | Home displays moods and provider shelves first. Account history alone cannot supply signed-out Recently played. | Lead with Recommendations, Recently played and Trending. Use regional picks on first launch, keep local history clearable, and ensure late data cannot move focus. |
| 5 | Artist-name stops, Settings navigation and lag are user-reported. A graph cannot measure their current frequency. | Give each card a single primary stop. Run a physical-remote sequence across Home, the top player, Settings, and Lyrics. Test hold, release, immediate OK and Back. Compare matched frame times and focus response with Build 27. |
| 6 | The inherited website points at desktop releases, privacy text describes PC storage, and the ARM32 workflow upload step lists two APK filenames. | Check the published Downloader link on TV, the matching checksum, and upgrade signing. Align website and privacy copy with the Android app and keep Airious and original-project attribution clear. |

Evidence in this checkout: [TV Lyrics entry and backdrop](../../src/ui/nowplaying.rs), [karaoke flow and tests](../../src/ui/karaoke.rs), [Android font loading](../../src/theme.rs), [vendor shaping](../../vendor/epaint/src/text/text_layout.rs), [Home](../../src/ui/pages.rs), and [ARM32 packaging](../../.github/workflows/croma-arm32.yml).

The structural inventory covers application code, vendor, site and assets, and project files. An indexed asset establishes its presence. It does not establish its runtime cost. Phone control stays in the later experiment after the TV checks.
