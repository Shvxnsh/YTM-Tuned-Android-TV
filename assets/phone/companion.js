"use strict";

const byId = id => document.getElementById(id);
const storageKey = "ytm-tuned-companion";
let token = localStorage.getItem(storageKey);
const views = ["search", "queue", "playlists", "playing"];
let view = "search";
let category = "songs";
let revision;
let playback;
let receivedAt = 0;
let queueKey;
let savedPlaylistsKey;
let queueDrag;
let queueMovePending = false;
let pollController;
let searchController;
let searchTimer;
let progressTimer;
let noticeTimer;
let searchResults;
let commandPending = false;
let online = false;

async function api(path, data, signal) {
  const headers = {};
  if (token) headers.Authorization = "Bearer " + token;
  if (data !== undefined) headers["Content-Type"] = "application/json";
  const response = await fetch(path, {
    method: data === undefined ? "GET" : "POST",
    headers,
    body: data === undefined ? undefined : JSON.stringify(data),
    signal,
    cache: "no-store",
  });
  if (!response.ok) throw Object.assign(new Error("Request failed"), { status: response.status });
  if (response.status === 200) return response.json();
}

function status(text) { byId("connection").textContent = text; }
function notify(text) {
  clearTimeout(noticeTimer);
  byId("notice").textContent = text;
  byId("notice").hidden = false;
  noticeTimer = setTimeout(() => { byId("notice").hidden = true; }, 2300);
}
function pairing(message) {
  cancelQueueDrag();
  online = false;
  byId("pair-message").textContent = message;
  byId("pairing").hidden = false;
  byId("controls").hidden = true;
  for (const name of views) byId(name).hidden = true;
  status("Disconnected");
  refreshProgress();
}
function select(name) {
  if (!token) return;
  cancelQueueDrag();
  view = name;
  for (const item of views) byId(item).hidden = item !== view;
  for (const button of document.querySelectorAll("[data-view]")) {
    if (button.dataset.view === view) button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }
  refreshProgress();
}
function artwork(container, url, lazy = false) {
  if (container.dataset.src === (url || "")) return;
  container.dataset.src = url || "";
  container.replaceChildren();
  if (!url) { container.textContent = "♪"; return; }
  const image = document.createElement("img");
  image.src = url;
  image.alt = "";
  image.loading = lazy ? "lazy" : "eager";
  image.decoding = "async";
  image.addEventListener("error", () => {
    if (image.parentNode === container) container.textContent = "♪";
  });
  container.append(image);
}
function trackRow(track, play, next) {
  const li = document.createElement("li");
  const content = document.createElement(play ? "button" : "div");
  content.className = "track";
  const cover = document.createElement("span");
  cover.className = "cover";
  artwork(cover, track.cover, true);
  const labels = document.createElement("span");
  const title = document.createElement("strong");
  title.textContent = track.title;
  labels.append(title);
  if (track.artist) {
    const artist = document.createElement("small");
    artist.textContent = track.artist;
    labels.append(artist);
  }
  content.append(cover, labels);
  li.append(content);
  if (play) {
    content.setAttribute("aria-label", (next ? "Play " : "Open ") + track.title);
    content.onclick = play;
  }
  if (next) {
    const button = document.createElement("button");
    button.className = "next-button";
    button.textContent = "Play next";
    button.setAttribute("aria-label", "Play " + track.title + " next");
    button.onclick = next;
    li.append(button);
  }
  return li;
}
function renderQueue() {
  const list = byId("queue-items");
  const editable = playback.queue_version && playback.queue.length > 1;
  const version = playback.queue_version;
  const focused = document.activeElement?.closest(".queue-handle");
  const focusedIndex = focused ? Number(focused.dataset.index) : -1;
  cancelQueueDrag();
  list.replaceChildren(...playback.queue.map((song, index) => {
    const row = trackRow(song, version ? () => playOnTV("/queue/play", { version, index }) : undefined);
    if (version) {
      row.firstElementChild.setAttribute("aria-label", "Play " + song.title);
      const play = document.createElement("span");
      play.className = "queue-play";
      play.setAttribute("aria-hidden", "true");
      play.textContent = "▶";
      row.firstElementChild.prepend(play);
    }
    if (editable) {
      const handle = document.createElement("button");
      handle.type = "button";
      handle.className = "queue-handle";
      handle.dataset.index = index;
      handle.setAttribute("aria-label", "Move " + song.title);
      handle.setAttribute("aria-describedby", "queue-help");
      handle.textContent = "☰";
      row.append(handle);
    }
    return row;
  }));
  byId("queue-help").hidden = !editable;
  byId("queue-empty").hidden = playback.queue.length > 0;
  if (focusedIndex >= 0) {
    list.children[focusedIndex]?.lastElementChild?.focus({ preventScroll: true });
  }
}
async function playOnTV(path, selection) {
  if (!online || commandPending || queueMovePending || queueDrag) return;
  commandPending = true;
  try {
    await api(path, selection);
  } catch (error) {
    notify(error.status === 409 ? "This selection changed. Choose it again." : "Couldn’t start playback. Try again.");
  } finally {
    commandPending = false;
  }
}

function renderSavedPlaylists(playlists) {
  byId("saved-playlists-empty").hidden = playlists.length > 0;
  byId("saved-playlists").replaceChildren(...playlists.map(playlist => {
    const row = trackRow({
      title: playlist.name,
      artist: playlist.count + (playlist.count === 1 ? " track" : " tracks"),
    }, () => playOnTV("/playlists/play", { key: playlist.key }));
    row.firstElementChild.setAttribute("aria-label", "Play " + playlist.name);
    return row;
  }));
}
function queueDropTarget(drag) {
  const rows = Array.from(byId("queue-items").children);
  const next = rows.findIndex(row => {
    const bounds = row.getBoundingClientRect();
    return drag.y < (bounds.top + bounds.bottom) / 2;
  });
  const gap = next === -1 ? rows.length : next;
  const to = gap > drag.from ? gap - 1 : gap;
  if (drag.to === to) return;
  rows[drag.to]?.classList.remove("drop-before", "drop-after");
  drag.to = to;
  if (to !== drag.from) rows[to].classList.add(to < drag.from ? "drop-before" : "drop-after");
}
function scrollQueueDrag() {
  const drag = queueDrag;
  if (!drag) return;
  const bottom = byId("controls").getBoundingClientRect().top;
  const speed = drag.y < 72 ? -8 : drag.y > bottom - 48 ? 8 : 0;
  if (speed) window.scrollBy(0, speed);
  queueDropTarget(drag);
  drag.frame = speed ? requestAnimationFrame(scrollQueueDrag) : undefined;
}
function cancelQueueDrag() {
  const drag = queueDrag;
  if (!drag) return;
  queueDrag = undefined;
  cancelAnimationFrame(drag.frame);
  drag.handle.parentElement?.classList.remove("queue-dragging");
  byId("queue-items").children[drag.to]?.classList.remove("drop-before", "drop-after");
  if (drag.handle.hasPointerCapture(drag.pointer)) drag.handle.releasePointerCapture(drag.pointer);
}
async function moveQueue(version, from, to) {
  if (!token || !online || queueMovePending || !version || from === to
      || to < 0 || to >= playback.queue.length) return;
  queueMovePending = true;
  try {
    await api("/queue/move", { version, from, to });
    notify("Queue updated");
  } catch (error) {
    notify(error.status === 409 ? "The queue changed. Try again." : "Couldn’t move the track. Try again.");
  } finally {
    queueMovePending = false;
  }
}
const queueItems = byId("queue-items");
queueItems.addEventListener("pointerdown", event => {
  const handle = event.target.closest(".queue-handle");
  if (!handle || !event.isPrimary || event.button !== 0 || !online || queueDrag || queueMovePending) return;
  const from = Number(handle.dataset.index);
  queueDrag = { handle, pointer: event.pointerId, y: event.clientY, from, to: from, version: playback.queue_version };
  handle.setPointerCapture(event.pointerId);
  handle.parentElement.classList.add("queue-dragging");
});
queueItems.addEventListener("pointermove", event => {
  const drag = queueDrag;
  if (!drag || drag.pointer !== event.pointerId) return;
  drag.y = event.clientY;
  if (drag.frame === undefined) scrollQueueDrag();
});
queueItems.addEventListener("pointerup", event => {
  const drag = queueDrag;
  if (!drag || drag.pointer !== event.pointerId) return;
  drag.y = event.clientY;
  queueDropTarget(drag);
  cancelQueueDrag();
  moveQueue(drag.version, drag.from, drag.to);
});
for (const type of ["pointercancel", "lostpointercapture"]) {
  queueItems.addEventListener(type, event => {
    if (queueDrag?.pointer === event.pointerId) cancelQueueDrag();
  });
}
queueItems.addEventListener("keydown", event => {
  const handle = event.target.closest(".queue-handle");
  if (!handle || !["ArrowUp", "ArrowDown"].includes(event.key)) return;
  event.preventDefault();
  const from = Number(handle.dataset.index);
  moveQueue(playback.queue_version, from, from + (event.key === "ArrowUp" ? -1 : 1));
});
function updateState(packet) {
  [revision, playback] = packet;
  receivedAt = performance.now();
  const song = playback.song;
  for (const id of ["song", "mini-title"]) byId(id).textContent = song?.title || "Nothing playing";
  for (const id of ["artist", "mini-artist"]) byId(id).textContent = song?.artist || "";
  artwork(byId("art"), song?.cover);
  artwork(byId("mini-art"), song?.cover);
  for (const id of ["toggle", "mini-toggle"]) {
    const button = byId(id);
    button.textContent = playback.playing ? "Ⅱ" : "▶";
    button.setAttribute("aria-label", playback.playing ? "Pause" : "Play");
    button.disabled = !song;
  }
  const listKey = JSON.stringify([playback.queue_version, playback.queue]);
  if (listKey !== queueKey) {
    queueKey = listKey;
    renderQueue();
  }
  const playlists = playback.playlists || [];
  const playlistsKey = JSON.stringify(playlists);
  if (playlistsKey !== savedPlaylistsKey) {
    savedPlaylistsKey = playlistsKey;
    renderSavedPlaylists(playlists);
  }
  byId("progress").max = playback.duration || 0;
  byId("progress").disabled = !playback.duration;
  byId("duration").textContent = time(playback.duration);
  byId("volume").disabled = false;
  if (document.activeElement !== byId("volume")) {
    byId("volume").value = playback.volume;
    byId("volume-level").textContent = playback.volume + "%";
  }
  refreshProgress();
}
function time(seconds) {
  seconds = Math.floor(seconds || 0);
  return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
}
function refreshProgress() {
  clearTimeout(progressTimer);
  if (!playback || view !== "playing" || document.hidden || !token) return;
  const advances = online && playback.playing && !playback.buffering;
  const elapsed = advances ? (performance.now() - receivedAt) / 1000 * playback.speed : 0;
  const position = Math.min(playback.duration || Infinity, playback.position + elapsed);
  if (document.activeElement !== byId("progress")) byId("progress").value = position;
  byId("position").textContent = time(position);
  if (advances) progressTimer = setTimeout(refreshProgress, 500);
}

async function watchState() {
  if (!token || document.hidden || pollController) return;
  const controller = new AbortController();
  pollController = controller;
  let delay = 0;
  try {
    const packet = await api(revision === undefined ? "/state" : "/state?since=" + revision, undefined, controller.signal);
    online = true;
    status((packet?.[1] || playback)?.buffering ? "Buffering" : "Connected to TV");
    if (packet) updateState(packet);
  } catch (error) {
    if (controller.signal.aborted) return;
    if (error.status === 401 || error.status === 403) {
      token = undefined;
      localStorage.removeItem(storageKey);
      pairing("Open Connect phone on the TV to pair again.");
      return;
    }
    online = false;
    status("Reconnecting");
    delay = 2400;
  } finally {
    if (pollController === controller) {
      pollController = undefined;
      if (token && !document.hidden) {
        if (controller.signal.aborted) watchState();
        else if (delay) setTimeout(watchState, delay);
        else watchState();
      }
    }
  }
}

async function command(action, message) {
  if (!token || commandPending) return;
  commandPending = true;
  try {
    await api("/command", action);
    if (message) notify(message);
  } catch {
    notify("Couldn’t send the command. Try again.");
  } finally {
    commandPending = false;
  }
}

function renderResults(data) {
  const list = byId("results");
  byId("results-title").textContent = data.title || "";
  byId("results-title").hidden = !data.title;
  byId("results-back").hidden = !data.title;
  byId("search-status").textContent = data.songs.length || data.collections.length ? "" : "No results";
  list.replaceChildren(
    ...data.songs.map((track, index) => trackRow(
      track, () => command({ action: "play", result: data.result, index, next: false }, "Sent to TV"),
      () => command({ action: "play", result: data.result, index, next: true }, "Added to Up next"),
    )),
    ...data.collections.map((item, index) => trackRow(item, () => search("/browse", { result: data.result, index }))),
  );
}
async function search(path, data, retry = true) {
  searchController?.abort();
  const controller = new AbortController();
  searchController = controller;
  byId("search-status").textContent = "Loading…";
  try {
    const result = await api(path, data, controller.signal);
    if (controller.signal.aborted) return;
    if (path === "/search") searchResults = result;
    renderResults(result);
  } catch (error) {
    if (controller.signal.aborted) return;
    if (retry && error.status === 429) {
      searchTimer = setTimeout(() => search(path, data, false), 750);
    } else {
      byId("search-status").textContent = "Couldn't load results. Try again.";
    }
  }
}
function scheduleSearch() {
  clearTimeout(searchTimer);
  searchController?.abort();
  const query = byId("query").value.trim();
  byId("results").replaceChildren();
  for (const id of ["results-title", "results-back"]) byId(id).hidden = true;
  byId("search-status").textContent = "";
  if ([...query].length >= 2) searchTimer = setTimeout(() => search("/search", { query, category }), 360);
}

document.querySelectorAll("[data-view]").forEach(button => { button.onclick = () => select(button.dataset.view); });
document.querySelectorAll("[data-category]").forEach(button => {
  button.onclick = () => {
    category = button.dataset.category;
    document.querySelectorAll("[data-category]").forEach(b => b.setAttribute("aria-pressed", b === button));
    scheduleSearch();
  };
});
byId("query").addEventListener("input", scheduleSearch);
byId("results-back").onclick = () => {
  searchController?.abort();
  if (searchResults) renderResults(searchResults);
};
byId("open-playing").onclick = () => select("playing");
for (const id of ["toggle", "mini-toggle", "next", "previous"]) {
  byId(id).onclick = () => command({ action: id === "mini-toggle" ? "toggle" : id });
}
byId("progress").oninput = event => { byId("position").textContent = time(Number(event.target.value)); };
let seekGeneration;
byId("progress").addEventListener("pointerdown", () => { seekGeneration = playback?.generation; });
byId("progress").onchange = event => {
  command({ action: "seek", generation: seekGeneration ?? playback?.generation, seconds: Number(event.target.value) });
  seekGeneration = undefined;
  event.target.blur();
};
document.addEventListener("visibilitychange", () => {
  if (document.hidden) {
    cancelQueueDrag();
    pollController?.abort();
  }
  else watchState();
  refreshProgress();
});

let exportPlaylists = [];
let sharedPlaylist;
let importing = false;

function setImportBusy(busy) {
  importing = busy;
  for (const id of ["playlist-open-link", "playlist-link", "playlist-link-match", "playlist-file", "playlist-choice", "playlist-match", "playlist-save"]) {
    byId(id).disabled = busy;
  }
}

function resetImportReview() {
  byId("playlist-review").replaceChildren();
  byId("playlist-save").hidden = true;
  importStatus("");
}

byId("link-import").onsubmit = async event => {
  event.preventDefault();
  if (importing) return;
  const input = byId("playlist-link");
  const status = byId("link-import-status");
  const source = byId("playlist-source");
  resetImportReview();
  sharedPlaylist = undefined;
  source.hidden = true;
  byId("playlist-link-match").hidden = true;
  setImportBusy(true);
  status.textContent = "Reading playlist…";
  try {
    const playlist = await api("/import/link", { url: input.value.trim() });
    if (Array.isArray(playlist.tracks)) {
      sharedPlaylist = playlist;
      status.textContent = "“" + playlist.name + "” · " + playlist.tracks.length + " tracks from the public preview."
        + (playlist.partial ? " Some tracks aren’t included." : "");
      source.href = playlist.url;
      source.hidden = false;
      byId("playlist-link-match").hidden = false;
    } else {
      status.textContent = "Saved “" + playlist.name + "” (" + playlist.count + " tracks) in TV Library.";
      input.value = "";
    }
  } catch (error) {
    const messages = {
      400: "Paste a playlist link from YouTube, Apple Music, or Spotify.",
      404: "This playlist is private or has no tracks in its public preview.",
      429: "The TV is working on another import. Try again in a moment.",
    };
    status.textContent = messages[error.status] || "Couldn’t load this playlist. Check the link and its sharing settings.";
  } finally {
    setImportBusy(false);
  }
};

function importStatus(text) { byId("playlist-status").textContent = text; }

byId("playlist-link-match").onclick = () => {
  if (sharedPlaylist) matchPlaylist(sharedPlaylist.name, sharedPlaylist.tracks, sharedPlaylist.url);
};

byId("playlist-file").onchange = async event => {
  const file = event.target.files[0];
  if (!file || importing) return;
  resetImportReview();
  exportPlaylists = [];
  byId("playlist-choice").hidden = true;
  byId("playlist-match").hidden = true;
  if (file.size > 8 * 1024 * 1024) {
    importStatus("Choose an individual playlist JSON file under 8 MB.");
    return;
  }
  try {
    const data = JSON.parse(await file.text());
    exportPlaylists = (Array.isArray(data.playlists) ? data.playlists : [data])
      .filter(item => typeof item?.name === "string" && Array.isArray(item.items));
    if (!exportPlaylists.length) throw new Error("Invalid export");
    const options = exportPlaylists.map((item, index) => new Option(item.name, String(index)));
    byId("playlist-choice").replaceChildren(...options);
    byId("playlist-choice").hidden = false;
    byId("playlist-match").hidden = false;
    importStatus("Choose a playlist and find matches.");
  } catch {
    importStatus("This file doesn’t contain a Spotify playlist export.");
  }
};

byId("playlist-match").onclick = async () => {
  const playlist = exportPlaylists[Number(byId("playlist-choice").value)];
  if (!playlist) return;
  const tracks = playlist.items.map(item => item?.track).filter(track =>
    typeof track?.trackName === "string" && track.trackName.trim() &&
    typeof track?.artistName === "string" && track.artistName.trim(),
  ).map(track => ({ title: [...track.trackName.trim()].slice(0, 160).join(""), artist: [...track.artistName.trim()].slice(0, 160).join("") }));
  await matchPlaylist(playlist.name, tracks);
};

async function matchPlaylist(name, tracks, sourceUrl) {
  if (importing) return;
  if (!tracks.length || tracks.length > 1000) {
    importStatus(tracks.length ? "Choose a playlist with up to 1,000 songs." : "This playlist has no songs to match.");
    return;
  }
  setImportBusy(true);
  resetImportReview();
  const title = [...name.trim()].slice(0, 100).join("") || "Imported playlist";
  const review = byId("playlist-review");
  let certain = 0;
  let candidates = 0;
  try {
    for (let offset = 0; offset < tracks.length; offset += 12) {
      importStatus("Finding matches · " + offset + " / " + tracks.length);
      const rows = await api("/import/match", { name: title, offset, tracks: tracks.slice(offset, offset + 12), source_url: sourceUrl });
      const nodes = rows.map((row, index) => {
        const li = document.createElement("li");
        const label = document.createElement("label");
        if (row.hit) {
          candidates++;
          const checkbox = document.createElement("input");
          checkbox.type = "checkbox";
          checkbox.value = String(offset + index);
          checkbox.checked = row.status === "matched";
          if (checkbox.checked) certain++;
          label.append(checkbox);
        }
        const text = document.createElement("span");
        text.textContent = row.title + " · " + row.artist;
        const description = document.createElement("small");
        description.textContent = row.hit
          ? (row.status === "matched" ? "Matched · " : "Review · ") + row.hit.title + " · " + row.hit.artist
          : row.status === "unavailable" ? "Search unavailable" : "No match";
        text.append(description);
        label.append(text);
        li.append(label);
        return li;
      });
      review.append(...nodes);
    }
    importStatus(certain + " matched · " + (candidates - certain) + " to review · " + (tracks.length - candidates) + " without a match");
    byId("playlist-save").hidden = !candidates;
  } catch {
    importStatus("Couldn’t finish matching. Try again when the TV is ready.");
  } finally {
    setImportBusy(false);
  }
}

byId("playlist-save").onclick = async () => {
  if (importing) return;
  const button = byId("playlist-save");
  const indices = [...byId("playlist-review").querySelectorAll("input:checked")].map(item => Number(item.value));
  if (!indices.length) { importStatus("Select at least one match."); return; }
  setImportBusy(true);
  try {
    await api("/import/save", { indices });
    button.hidden = true;
    importStatus("Saved " + indices.length + " songs in TV Library.");
  } catch {
    importStatus("Couldn’t save the playlist. Try again.");
  } finally {
    setImportBusy(false);
  }
};

function connected(initialView) {
  byId("pairing").hidden = true;
  byId("controls").hidden = false;
  select(initialView);
  watchState();
}

byId("volume").oninput = event => {
  byId("volume-level").textContent = event.target.value + "%";
};
byId("volume").onchange = event => {
  command({ action: "volume", percent: Number(event.target.value) });
};

function start() {
  const link = new URLSearchParams(location.hash.slice(1));
  const code = link.get("pair");
  const initialView = link.get("view") === "playlists" ? "playlists" : "search";
  if (!code) {
    if (token) connected(initialView);
    else pairing("Scan the code from Connect phone on your TV.");
    return;
  }
  history.replaceState(null, "", "/");
  byId("pair-message").textContent = "Choose a name to recognize this phone on your TV.";
  const form = byId("pair-form");
  form.hidden = false;
  form.onsubmit = async event => {
    event.preventDefault();
    form.hidden = true;
    byId("pair-message").textContent = "Approve this phone on your TV.";
    status("Pairing");
    try {
      token = await api("/pair", { code, name: byId("device-name").value.trim() });
      localStorage.setItem(storageKey, token);
      revision = undefined;
      connected(initialView);
    } catch {
      pairing("Open Connect phone on the TV and scan a new code.");
    }
  };
}
start();
