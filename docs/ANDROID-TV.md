# Android TV guide

## Install

### On your TV with Downloader

1. On your TV, open Google Play and install [Downloader by AFTVnews](https://play.google.com/store/apps/details?id=com.esaba.downloader).
2. Open Downloader. On **Home**, paste or type the APK URL below into the URL field and select **Go**.
3. When the download finishes, select **Install**. If Android blocks the install, select **Settings**, enable **Allow from this source** for Downloader, then go back and select **Install** again. You can reopen the APK from **Files** in Downloader if the installer closes.
4. Select **Open** to launch YTM Tuned, or find it in your TV’s apps.

**Direct APK for Build 31 preview (ARM32)**

```text
https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/download/android-tv-build-31/ytm-rs-android-tv-arm32-build-31.apk
```

[Build 31 release notes and checksum](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-31) · [Stable Build 27](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-27)

### From a computer or file manager

Download `ytm-rs-android-tv-arm32-build-31.apk` and its checksum. Install through a file manager or run the command below. [Build 31 release](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/releases/tag/android-tv-build-31)

```sh
adb install -r ytm-rs-android-tv-arm32-build-31.apk
```

Build 31 uses package ID `org.ytmrs.tv.rebuild`. It upgrades an existing installation that uses the same signing key.

## Remote

| Screen | Controls |
| --- | --- |
| Browse | Left returns to the rail at the edge of a shelf. Right moves across a shelf. Up and Down move between rows and reveal the focused item. |
| Top player | Select the track card to open Now Playing, or use Previous, Play/Pause, and Next. |
| Queue | Open Queue from Now Playing. Move Right from the playback controls to enter the list, then use Up or Down to browse the artwork rows. |
| Lyrics | Open Lyrics from the rail or Now Playing. Move Right from the playback controls to the lyrics. Up and Down browse lines. Select a timed line to seek. Use Resume autoscroll to return to live lyrics. |
| Seek | Select the timeline to adjust it. Left or Right changes the position. Select or Back exits adjustment. |
| Settings | Right enters the options pane. Up and Down move through options. From the leftmost option, Left returns to categories. |

To reorder upcoming tracks, pair your phone under **Search → Connect phone**. Open **Queue** in the phone browser and drag the handle beside a track.

## Build and signing

The ARM32 workflow packages the Rust app, Android activity, and the native library. The initial release uses source commit [`d25a4c6`](https://github.com/Shvxnsh/YTM-Tuned-Android-TV/commit/d25a4c6c6e9d1a77fda4124b44e1dc91567fda6f) and was packaged from the [Build 27 Actions run](https://github.com/Shvxnsh/ytm-rs-Android-TV/actions/runs/47909207456), then signed with the TV preview key and checked on the Croma.

The workflow produces test-signed artifacts if release signing is unavailable. To publish in-place upgrades, configure the same release key in the repository's signing secrets.
