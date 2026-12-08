# QR phone companion implementation plan

- Keep the TV as the only player. Use the existing YouTube Music catalog, queue and playback actions. A phone search must leave the TV page and D-pad focus in place.
- Start the LAN listener from Connect phone on TV Search or Settings. Show a short-lived QR, ask for approval on the TV, and provide a Disconnect action. Accept only bounded requests and expose only playback and public search data.
- Serve a compact, responsive page with Search, Queue and Now Playing. Use a warm dark palette, album art, legible text and touch-sized controls. Play now and Play next use the same queue as the physical remote.
- Keep the service off until enabled, reuse the existing network runtime, cap connections and concurrent searches, and send snapshots only when meaningful playback state changes. Let the browser advance the seek display while visible.
- Build and test the phone flow first. Check pairing, search, queue actions, reconnect and disconnect, then measure the ARM32 Croma with Lyrics open and while paused. Keep playlist import and adaptive transitions in their existing implementation phases.

## Build 28 preview verification

The signed ARM32 APK upgraded Build 27 on the Croma. The TV displayed a decodable QR and required approval. A same-Wi-Fi test client searched for a song, started it, queued another, paused playback, and confirmed the listener closed after Disconnect. Three song searches took 0.42 to 0.83 seconds in these runs. The loopback pairing test and eight TV navigation tests passed.

The Croma showed a black screen after returning from its screensaver during testing. A cold launch restored the display. Phone browser layout on Android and iPhone, performance while Lyrics scrolls, and a matched power comparison still need device checks before release.

## Device list and app volume

The TV lists up to three devices approved for the current companion session. Add another phone generates a new QR on the existing listener. The phone can supply a name before requesting approval. Remove revokes that device while keeping the other devices paired. Stop phone companion ends the session.

The phone slider and the TV remote both control Android media volume. Android applies the device’s volume steps. The companion uses a private IPv4 connection. A VPN with a home LAN subnet router can make that address reachable from another network if traffic exits from the home router and reaches the private address in the QR. Native internet pairing and a stable remote address remain future work.

Build 29 upgraded the Croma preview. A device test changed app volume to 25% and restored the original 93%. A loopback test paired two named devices, revoked one independently, and verified volume command bounds.

Build 30 upgraded the Croma and uses a shared Android media volume. The same device reported 25% after a phone command and 26% after the TV remote volume key. The three-device cap and selective removal passed the loopback test.

## Import playlists

On the TV, open **Settings → Account → Import with phone**. The pairing QR opens **Playlists** in the phone browser after approval. A paired phone can open the same tab directly.

- Paste a public or unlisted YouTube or YouTube Music playlist link to save up to 200 playable tracks.
- For a public Apple Music or Spotify playlist, paste its share link to load up to 200 tracks from the public preview. Choose **Find matches**, then review the YouTube Music matches before saving.
- Open **Use a Spotify export file** to select a playlist JSON file from your Spotify account-data export.
- Open **Library → Playlists → Imported playlists** on the TV to browse, play, or delete a saved list.

The Croma accepted an eight-track public YouTube playlist through the companion. The Spotify export matcher returned a playable result for a sample track. The pairing and playlist-link validation tests passed.
