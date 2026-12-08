# YTM Tuned for Android TV

A remote-first Android TV edition of ytm-rs. **Made by Airious.**

[Latest build · Build 34 preview](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-34) · [Install and remote guide](docs/ANDROID-TV.md) · [Design ideas](docs/TV-ROADMAP.md)

| Browse with the top player | Full-screen synchronized lyrics |
| --- | --- |
| ![Android TV Home with the top playback bar](docs/android-tv/screenshots/home.webp) | ![Full-screen lyrics with cover artwork and playback controls](docs/android-tv/screenshots/lyrics.webp) |

## Install on your TV with Downloader

1. On your TV, open Google Play and install [Downloader by AFTVnews](https://play.google.com/store/apps/details?id=com.esaba.downloader).
2. Open Downloader. On **Home**, paste or type the APK URL below into the URL field and select **Go**.
3. When the download finishes, select **Install**. If Android blocks the install, select **Settings**, enable **Allow from this source** for Downloader, then go back and select **Install** again. You can reopen the APK from **Files** in Downloader if the installer closes.
4. Select **Open** to launch YTM Tuned, or find it in your TV’s apps.

**Direct APK for Build 34 preview (ARM32)**

```text
https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/download/android-tv-build-34/ytm-rs-android-tv-arm32-build-34.apk
```

[Build 34 release notes and checksum](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-34) · [Stable Build 27](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-27)

## Build 34 preview

- **Playlists from your phone.** Open **Settings → Account → Import with phone**. Paste a shared playlist link from YouTube, Apple Music, or Spotify. Review Apple Music and Spotify matches before saving. Spotify export files also work.
- **Manage imports on the TV.** Open a cover in **Library → Playlists → Imported playlists** to see its tracks, choose what to play, or delete the local copy.
- **Account options.** YouTube Music and Spotify sign-in are together in **Settings → Account**. Phone playlist import works while signed out of both services.
- **Punjabi lyrics.** An included Gurmukhi font covers lyrics that previously showed missing-glyph boxes. Timed lyric parts stay together for shaping.
- **Playback and queue.** Pair under **Search → Connect phone** for search and TV volume. In the phone browser, tap an upcoming track to play it or drag its handle to move it. Tap a saved playlist in **Playlists** to start it on the TV.

![Import with phone and provider sign-in options in the Croma's Account settings](docs/android-tv/screenshots/phone-playlist-account.png)

## Built for the remote

- Playback lives at the top while you browse. Up and Down move through shelves and bring the next card into view.
- Lyrics fills the screen. Cover art, track info, and a small player sit beside the lyrics, with softly moving album colors behind them.
- Themes can change the look while the controls stay in the same places. A single neutral D-pad highlight stays visible across themes.
- Press Back to leave Lyrics and return to browsing. Open **Settings → About** for build information and credits. [Credits on the Croma](docs/android-tv/screenshots/settings-focus.webp).

## Compatibility

The APK is for **Android 8 or newer with an `armeabi-v7a` userspace**. The device used for this release was a **Croma SWTV-22AE-FHD on Android 11**. Other TV models and other CPU architectures have not been verified.

## License and source

Based on [ytm-rs by grapedjuice](https://github.com/grapedjuice/ytm-rs). This independent Android TV edition includes its source history and the [GPL-3.0 license](LICENSE).
