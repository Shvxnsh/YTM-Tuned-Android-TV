# YTM Tuned for Android TV

A remote-first Android TV edition of ytm-rs. **Made by Airious.**

[Download Build 27 for ARM32](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-27) · [Install and remote guide](docs/ANDROID-TV.md) · [Design ideas](docs/TV-ROADMAP.md)

| Browse with the top player | Full-screen synchronized lyrics |
| --- | --- |
| ![Android TV Home with the top playback bar](docs/android-tv/screenshots/home.webp) | ![Full-screen lyrics with cover artwork and playback controls](docs/android-tv/screenshots/lyrics.webp) |

## Built for the remote

- Playback lives at the top while you browse. Up and Down move through shelves and bring the next card into view.
- Lyrics fills the screen. Cover art, track info, and a small player sit beside the lyrics, with softly moving album colors behind them.
- Themes can change the look while the controls stay in the same places. A single neutral D-pad highlight stays visible across themes.
- Press Back to leave Lyrics and return to browsing. Open **Settings → About** for build information and credits. [Credits on the Croma](docs/android-tv/screenshots/settings-focus.webp).

## Compatibility

The APK is for **Android 8 or newer with an `armeabi-v7a` userspace**. The device used for this release was a **Croma SWTV-22AE-FHD on Android 11**. Other TV models and other CPU architectures have not been verified.

## License and source

Based on [ytm-rs by grapedjuice](https://github.com/grapedjuice/ytm-rs). This independent Android TV edition includes its source history and the [GPL-3.0 license](LICENSE).
