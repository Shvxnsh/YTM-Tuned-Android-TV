//! Opt-in LAN phone companion. The TV owns playback and pairing.
mod playlist_links;

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures_util::{StreamExt as _, stream};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, ORIGIN};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, mpsc, oneshot, watch};
use tokio::task::{JoinHandle, JoinSet};

use crate::model::{Target, Track};

const PAGE: &str = include_str!("../assets/phone/index.html");
const CSS: &str = include_str!("../assets/phone/companion.css");
const JS: &str = include_str!("../assets/phone/companion.js");
const MAX_RESULTS: usize = 24;
pub const MAX_QUEUE: usize = 24;
const MAX_YOUTUBE_IMPORT: usize = 200;
pub const MAX_DEVICES: usize = 3;
const PAIR_WINDOW: Duration = Duration::from_secs(120);

#[derive(Serialize, Clone)]
pub struct Song {
    #[serde(skip_serializing)]
    id: String,
    title: String,
    artist: String,
    cover: Option<String>,
}
impl Song {
    pub fn new(track: &Track, pixels: u32) -> Self {
        Self {
            id: track.id.clone(),
            title: track.title.clone(),
            artist: track.artist_line(),
            cover: cover(&track.thumbs, pixels),
        }
    }
}
fn cover(thumbs: &[crate::model::Thumb], pixels: u32) -> Option<String> {
    crate::model::pick(thumbs, pixels)
        .filter(|url| url.starts_with("https://"))
        .map(str::to_owned)
}

#[derive(Clone, serde::Deserialize, Serialize)]
pub struct ImportedPlaylist {
    pub name: String,
    pub tracks: Vec<Track>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub youtube_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_key: Option<String>,
}

#[cfg(target_os = "android")]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ImportedKey {
    Youtube(String),
    Shared(String),
    Export(String),
}

#[cfg(target_os = "android")]
impl ImportedPlaylist {
    pub fn key(&self) -> ImportedKey {
        match (&self.youtube_id, &self.share_key) {
            (Some(id), _) => ImportedKey::Youtube(id.clone()),
            (_, Some(key)) => ImportedKey::Shared(key.clone()),
            (None, None) => ImportedKey::Export(self.name.clone()),
        }
    }

    pub fn has_key(&self, key: &ImportedKey) -> bool {
        match key {
            ImportedKey::Youtube(id) => self.youtube_id.as_ref() == Some(id),
            ImportedKey::Shared(key) => self.share_key.as_ref() == Some(key),
            ImportedKey::Export(name) => self.youtube_id.is_none() && self.share_key.is_none() && self.name == *name,
        }
    }
}

#[derive(Default, Clone, Serialize)]
pub struct Playback {
    pub generation: u64,
    pub song: Option<Song>,
    pub queue: Vec<Song>,
    pub queue_version: Option<String>,
    pub playlists: Vec<PhonePlaylist>,
    pub playing: bool,
    pub buffering: bool,
    pub position: f64,
    pub duration: f64,
    pub speed: f64,
    pub volume: u8,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct PhonePlaylist {
    pub key: String,
    pub name: String,
    pub count: usize,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Toggle,
    Next,
    Previous,
    Volume {
        percent: u8,
    },
    Seek {
        generation: u64,
        seconds: f64,
    },
    Play {
        result: String,
        index: usize,
        next: bool,
    },
}

pub enum Command {
    Toggle,
    Next,
    Previous,
    Volume { percent: u8 },
    Seek { generation: u64, seconds: f64 },
    Play { track: Track, next: bool },
    Import(ImportedPlaylist),
    MoveQueue(QueueMove, oneshot::Sender<bool>),
    PlayQueued(QueuedTrack, oneshot::Sender<bool>),
    PlayPlaylist(PlaylistPlay, oneshot::Sender<bool>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueuedTrack {
    pub version: String,
    pub index: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaylistPlay {
    pub key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueueMove {
    pub version: String,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Category {
    Songs,
    Albums,
    Playlists,
    Artists,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Search {
    query: String,
    category: Category,
}

#[derive(Serialize)]
struct SearchReply {
    result: String,
    title: Option<String>,
    songs: Vec<Song>,
    collections: Vec<BrowseResult>,
}

#[derive(Serialize)]
struct BrowseResult {
    title: String,
    cover: Option<String>,
}
struct Results {
    id: String,
    tracks: Vec<Track>,
    collections: Vec<(String, Target)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    result: String,
    index: usize,
}

#[derive(Default)]
struct Pairing {
    code: Option<(String, Instant)>,
    pending: Option<(String, oneshot::Sender<String>)>,
    devices: Vec<Device>,
}

#[derive(Clone)]
pub struct Device {
    pub id: uuid::Uuid,
    pub name: String,
    token: String,
}

type Snapshot = (u32, Playback, Instant);
type Wake = dyn Fn() + Send + Sync;

#[derive(Deserialize)]
struct ImportRequest {
    name: String,
    offset: usize,
    tracks: Vec<ExportTrack>,
    source_url: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct ExportTrack {
    title: String,
    artist: String,
}

#[derive(Serialize)]
struct ImportRow {
    title: String,
    artist: String,
    hit: Option<Song>,
    status: &'static str,
}

struct ImportDraft {
    owner: String,
    name: String,
    share_key: Option<String>,
    tracks: Vec<Option<Track>>,
    updated: Instant,
}

#[derive(Deserialize)]
struct ImportSelection {
    indices: Vec<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaylistLink {
    url: String,
}

#[derive(Serialize)]
struct SavedPlaylist {
    name: String,
    count: usize,
}

struct Shared {
    api: Arc<crate::ytmapi::Api>,
    address: SocketAddrV4,
    wake: Arc<Wake>,
    pairing: Mutex<Pairing>,
    search_slot: Semaphore,
    import_slot: Semaphore,
    draft: Mutex<Option<ImportDraft>>,
    hide_explicit: AtomicBool,
    results: Mutex<std::collections::VecDeque<Results>>,
    state: watch::Sender<Snapshot>,
    last_contact: Mutex<Option<Instant>>,
    commands: mpsc::Sender<Command>,
}

pub struct Companion {
    shared: Arc<Shared>,
    task: JoinHandle<()>,
    commands: mpsc::Receiver<Command>,
    qr: Option<(qrcodegen::QrCode, qrcodegen::QrCode)>,
    last_sample: Option<Instant>,
}

impl Companion {
    pub fn start(
        api: Arc<crate::ytmapi::Api>,
        handle: &tokio::runtime::Handle,
        wake: Arc<Wake>,
    ) -> anyhow::Result<Self> {
        let probe = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        probe.connect("192.0.2.1:9")?;
        let std::net::IpAddr::V4(ip) = probe.local_addr()?.ip() else {
            anyhow::bail!("No IPv4 address")
        };
        anyhow::ensure!(
            ip.is_private() || ip.is_link_local(),
            "No local IPv4 network"
        );
        Self::start_on(ip, api, handle, wake)
    }

    fn start_on(
        ip: Ipv4Addr,
        api: Arc<crate::ytmapi::Api>,
        handle: &tokio::runtime::Handle,
        wake: Arc<Wake>,
    ) -> anyhow::Result<Self> {
        let listener = std::net::TcpListener::bind((ip, 0))?;
        listener.set_nonblocking(true)?;
        let address = SocketAddrV4::new(ip, listener.local_addr()?.port());
        let (tx, commands) = mpsc::channel(8);
        let (state, _) = watch::channel((0, Playback::default(), Instant::now()));
        let shared = Arc::new(Shared {
            api,
            address,
            wake,
            pairing: Mutex::default(),
            search_slot: Semaphore::new(1),
            import_slot: Semaphore::new(1),
            draft: Mutex::default(),
            hide_explicit: AtomicBool::new(false),
            results: Mutex::default(),
            state,
            last_contact: Mutex::new(None),
            commands: tx,
        });
        let listener = {
            let _entered = handle.enter();
            tokio::net::TcpListener::from_std(listener)?
        };
        let task = handle.spawn(serve(listener, shared.clone()));
        let mut companion = Self {
            shared,
            task,
            commands,
            qr: None,
            last_sample: None,
        };
        companion.open_pairing()?;
        Ok(companion)
    }

    pub fn open_pairing(&mut self) -> anyhow::Result<()> {
        let mut pairing = self.shared.pairing.lock().unwrap();
        anyhow::ensure!(pairing.devices.len() < MAX_DEVICES, "Device limit reached");
        let code = uuid::Uuid::new_v4().simple().to_string();
        let url = format!("http://{}/#pair={code}", self.shared.address);
        let encode = |url: &str| {
            qrcodegen::QrCode::encode_text(url, qrcodegen::QrCodeEcc::Medium)
                .map_err(|_| anyhow::anyhow!("Could not encode the pairing link"))
        };
        let qr = (encode(&url)?, encode(&format!("{url}&view=playlists"))?);
        pairing.pending = None;
        pairing.code = Some((code, Instant::now()));
        self.qr = Some(qr);
        Ok(())
    }

    pub fn qr(&self, playlists: bool) -> Option<&qrcodegen::QrCode> {
        let pairing = self.shared.pairing.lock().unwrap();
        if pairing
            .code
            .as_ref()
            .is_some_and(|(_, start)| start.elapsed() < PAIR_WINDOW)
        {
            return self.qr.as_ref().map(|(search, import)| if playlists { import } else { search });
        }
        None
    }

    pub fn pending_name(&self) -> Option<String> {
        self.shared
            .pairing
            .lock()
            .unwrap()
            .pending
            .as_ref()
            .filter(|(_, reply)| !reply.is_closed())
            .map(|(name, _)| name.clone())
    }

    pub fn devices(&self) -> Vec<(uuid::Uuid, String)> {
        self.shared
            .pairing
            .lock()
            .unwrap()
            .devices
            .iter()
            .map(|device| (device.id, device.name.clone()))
            .collect()
    }

    pub fn keep_open(&self) -> bool {
        let pairing = self.shared.pairing.lock().unwrap();
        !pairing.devices.is_empty()
            || pairing
                .pending
                .as_ref()
                .is_some_and(|(_, reply)| !reply.is_closed())
            || pairing
                .code
                .as_ref()
                .is_some_and(|(_, start)| start.elapsed() < PAIR_WINDOW)
    }

    pub fn approve(&self) {
        let mut pairing = self.shared.pairing.lock().unwrap();
        if let Some((name, pending)) = pairing.pending.take() {
            let token = uuid::Uuid::new_v4().simple().to_string();
            if pending.send(token.clone()).is_ok() {
                pairing.devices.push(Device {
                    id: uuid::Uuid::new_v4(),
                    name,
                    token,
                });
            }
        }
    }

    pub fn remove(&self, id: uuid::Uuid) {
        self.shared
            .pairing
            .lock()
            .unwrap()
            .devices
            .retain(|d| d.id != id);
        self.shared
            .state
            .send_modify(|(revision, _, _)| *revision = revision.wrapping_add(1));
    }

    pub fn take_command(&mut self) -> Option<Command> {
        self.commands.try_recv().ok()
    }

    pub fn watching(&self) -> bool {
        self.shared
            .last_contact
            .lock()
            .unwrap()
            .is_some_and(|t| t.elapsed() < Duration::from_secs(30))
    }

    pub fn refresh_due(&self) -> bool {
        self.last_sample
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(350))
    }

    pub fn set_hide_explicit(&self, hide: bool) {
        self.shared.hide_explicit.store(hide, Ordering::Relaxed);
    }

    pub fn wake_for_sample(&self, ctx: &egui::Context) {
        if let Some(last) = self.last_sample {
            ctx.request_repaint_after(Duration::from_millis(350).saturating_sub(last.elapsed()));
        }
    }

    pub fn publish(&mut self, playback: Playback) {
        let now = Instant::now();
        self.last_sample = Some(now);
        let _ = self
            .shared
            .state
            .send_if_modified(|(revision, old, published_at)| {
                // The browser interpolates position. Publish immediately at the next sample
                // for a real seek, a state change or queue change.
                let delta = playback.position - old.position;
                let advanced = published_at.elapsed().as_secs_f64() * old.speed;
                let estimated = if old.playing && !old.buffering {
                    advanced
                } else {
                    0.0
                };
                let same_queue = playback
                    .queue
                    .iter()
                    .map(|s| &s.id)
                    .eq(old.queue.iter().map(|s| &s.id));
                if playback.generation == old.generation
                    && playback.playing == old.playing
                    && playback.buffering == old.buffering
                    && playback.duration == old.duration
                    && playback.speed == old.speed
                    && playback.volume == old.volume
                    && (delta - estimated).abs() < 0.8
                    && same_queue
                    && playback.queue_version == old.queue_version
                    && playback.playlists == old.playlists
                    && playback.song.as_ref().map(|s| &s.id) == old.song.as_ref().map(|s| &s.id)
                {
                    return false;
                }
                *revision = revision.wrapping_add(1);
                *old = playback;
                *published_at = now;
                true
            });
    }
}
impl Drop for Companion {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(listener: tokio::net::TcpListener, shared: Arc<Shared>) {
    let mut connections = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept(), if connections.len() < 12 => {
                let Ok((socket, peer)) = accepted else { break };
                if !matches!(peer.ip(), std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_link_local() || (shared.address.ip().is_loopback() && ip.is_loopback())) { continue }
                let shared = shared.clone();
                connections.spawn(async move {
                    let io = TokioIo::new(socket);
                    let service = service_fn(move |request| {
                        let shared = shared.clone();
                        async move { Ok::<_, std::convert::Infallible>(route(request, shared).await) }
                    });
                    let http = hyper::server::conn::http1::Builder::new()
                        .timer(TokioTimer::new()).header_read_timeout(Duration::from_secs(5))
                        .max_buf_size(16 * 1024).keep_alive(false)
                        .serve_connection(io, service);
                    let _ = tokio::time::timeout(Duration::from_secs(100), http).await;
                });
            }
            Some(_) = connections.join_next(), if !connections.is_empty() => {}
        }
    }
}

type Reply = Response<Full<Bytes>>;

fn reply(status: StatusCode, media_type: &'static str, body: impl Into<Bytes>) -> Reply {
    Response::builder().status(status)
        .header(CONTENT_TYPE, media_type)
        .header("cache-control", "no-store")
        .header("referrer-policy", "no-referrer")
        .header("x-content-type-options", "nosniff")
        .header("content-security-policy", "default-src 'none'; script-src 'self'; style-src 'self'; img-src https:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'")
        .body(Full::new(body.into())).unwrap()
}
fn empty(status: StatusCode) -> Reply {
    reply(status, "text/plain", Bytes::new())
}
fn json<T: Serialize>(value: &T) -> Reply {
    match serde_json::to_vec(value) {
        Ok(body) => reply(StatusCode::OK, "application/json", body),
        Err(_) => empty(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
async fn read_json<T: serde::de::DeserializeOwned>(request: Request<Incoming>) -> Option<T> {
    read_json_limited(request, 4096).await
}

async fn read_json_limited<T: serde::de::DeserializeOwned>(
    request: Request<Incoming>,
    limit: usize,
) -> Option<T> {
    if request
        .headers()
        .get(CONTENT_TYPE)?
        .to_str()
        .ok()?
        .split(';')
        .next()?
        != "application/json"
    {
        return None;
    }
    let body = tokio::time::timeout(
        Duration::from_secs(3),
        Limited::new(request.into_body(), limit).collect(),
    )
    .await
    .ok()?
    .ok()?;
    serde_json::from_slice(&body.to_bytes()).ok()
}

async fn route(request: Request<Incoming>, shared: Arc<Shared>) -> Reply {
    let host = shared.address.to_string();
    let origin = format!("http://{host}");
    if request.headers().get(HOST).and_then(|v| v.to_str().ok()) != Some(host.as_str())
        || request
            .headers()
            .get(ORIGIN)
            .is_some_and(|v| v.to_str().ok() != Some(origin.as_str()))
    {
        return empty(StatusCode::FORBIDDEN);
    }
    match (request.method(), request.uri().path()) {
        (&Method::GET, "/") => return reply(StatusCode::OK, "text/html; charset=utf-8", PAGE),
        (&Method::GET, "/companion.css") => {
            return reply(StatusCode::OK, "text/css; charset=utf-8", CSS);
        }
        (&Method::GET, "/companion.js") => {
            return reply(StatusCode::OK, "text/javascript; charset=utf-8", JS);
        }
        (&Method::POST, "/pair") if request.headers().contains_key(ORIGIN) => {
            return pair(request, &shared).await;
        }
        _ => {}
    }
    let authorization = request.headers().get(AUTHORIZATION).cloned();
    let bearer = authorization
        .as_ref()
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if !authorized(&shared, bearer) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    if request.method() == Method::POST && !request.headers().contains_key(ORIGIN) {
        return empty(StatusCode::FORBIDDEN);
    }
    match (request.method(), request.uri().path()) {
        (&Method::GET, "/state") => {
            let previous = shared.last_contact.lock().unwrap().replace(Instant::now());
            if previous.is_none_or(|t| t.elapsed() >= Duration::from_secs(30)) {
                (shared.wake)();
            }
            let since = request
                .uri()
                .query()
                .and_then(|q| q.strip_prefix("since="))
                .and_then(|q| q.parse::<u32>().ok());
            let mut rx = shared.state.subscribe();
            let unchanged = since == Some(rx.borrow_and_update().0)
                && tokio::time::timeout(Duration::from_secs(25), rx.changed())
                    .await
                    .is_err();
            if !authorized(&shared, bearer) {
                return empty(StatusCode::UNAUTHORIZED);
            }
            if unchanged {
                return empty(StatusCode::NO_CONTENT);
            }
            let snapshot = rx.borrow();
            let (revision, state, published_at) = &*snapshot;
            let mut playback = state.clone();
            if playback.playing && !playback.buffering {
                playback.position += published_at.elapsed().as_secs_f64() * playback.speed;
                if playback.duration > 0.0 {
                    playback.position = playback.position.min(playback.duration);
                }
            }
            json(&(*revision, playback))
        }
        (&Method::POST, "/search") => {
            let Some(search) = read_json::<Search>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            let q = search.query.trim();
            if !(2..=160).contains(&q.chars().count()) {
                return empty(StatusCode::BAD_REQUEST);
            }
            let Ok(_slot) = shared.search_slot.try_acquire() else {
                return empty(StatusCode::TOO_MANY_REQUESTS);
            };
            let result =
                tokio::time::timeout(Duration::from_secs(8), find(&shared, q, search.category))
                    .await;
            match result {
                Ok(Ok(reply)) => json(&reply),
                _ => empty(StatusCode::BAD_GATEWAY),
            }
        }
        (&Method::POST, "/browse") => {
            let Some(sel) = read_json::<Selection>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            let item = shared
                .results
                .lock()
                .unwrap()
                .iter()
                .find(|r| r.id == sel.result)
                .and_then(|r| r.collections.get(sel.index))
                .cloned();
            let Some((title, target)) = item else {
                return empty(StatusCode::NOT_FOUND);
            };
            let Ok(_slot) = shared.search_slot.try_acquire() else {
                return empty(StatusCode::TOO_MANY_REQUESTS);
            };
            let result =
                tokio::time::timeout(Duration::from_secs(8), browse(&shared.api, target)).await;
            match result {
                Ok(Ok(tracks)) => json(&save_results(&shared, Some(title), tracks, Vec::new())),
                _ => empty(StatusCode::BAD_GATEWAY),
            }
        }
        (&Method::POST, "/import/match") => {
            let Some(import) = read_json_limited::<ImportRequest>(request, 24 * 1024).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            let Some(token) = bearer else {
                return empty(StatusCode::UNAUTHORIZED);
            };
            import_tracks(&shared, token, import).await
        }
        (&Method::POST, "/import/youtube") => {
            let Some(link) = read_json::<PlaylistLink>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            import_youtube(&shared, bearer, &link.url).await
        }
        (&Method::POST, "/import/link") => {
            let Some(link) = read_json::<PlaylistLink>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            if let Some(source) = playlist_links::PublicLink::parse(&link.url) {
                let Ok(_slot) = shared.import_slot.try_acquire() else {
                    return empty(StatusCode::TOO_MANY_REQUESTS);
                };
                let result = source.read().await;
                if !authorized(&shared, bearer) {
                    return empty(StatusCode::UNAUTHORIZED);
                }
                return match result {
                    Ok(Some(playlist)) => json(&playlist),
                    Ok(None) => empty(StatusCode::NOT_FOUND),
                    Err(_) => empty(StatusCode::BAD_GATEWAY),
                };
            }
            import_youtube(&shared, bearer, &link.url).await
        }
        (&Method::POST, "/queue/move") => {
            let Some(change) = read_json::<QueueMove>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            if change.version.len() != 16
                || change.from >= MAX_QUEUE
                || change.to >= MAX_QUEUE
                || change.from == change.to
            {
                return empty(StatusCode::BAD_REQUEST);
            }
            dispatch(&shared, bearer, |reply| Command::MoveQueue(change, reply)).await
        }
        (&Method::POST, "/queue/play") => {
            let Some(track) = read_json::<QueuedTrack>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            if track.version.len() != 16 || track.index >= MAX_QUEUE {
                return empty(StatusCode::BAD_REQUEST);
            }
            dispatch(&shared, bearer, |reply| Command::PlayQueued(track, reply)).await
        }
        (&Method::POST, "/playlists/play") => {
            let Some(playlist) = read_json::<PlaylistPlay>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            if playlist.key.len() != 16 {
                return empty(StatusCode::BAD_REQUEST);
            }
            dispatch(&shared, bearer, |reply| Command::PlayPlaylist(playlist, reply)).await
        }
        (&Method::POST, "/import/save") => {
            let Some(selection) = read_json_limited::<ImportSelection>(request, 12 * 1024).await
            else {
                return empty(StatusCode::BAD_REQUEST);
            };
            let Some(token) = bearer else {
                return empty(StatusCode::UNAUTHORIZED);
            };
            save_import(&shared, token, selection)
        }
        (&Method::POST, "/command") => {
            let Some(action) = read_json::<Action>(request).await else {
                return empty(StatusCode::BAD_REQUEST);
            };
            command(&shared, action, bearer)
        }
        _ => empty(StatusCode::NOT_FOUND),
    }
}

async fn dispatch(shared: &Shared, bearer: Option<&str>, command: impl FnOnce(oneshot::Sender<bool>) -> Command) -> Reply {
    if !authorized(shared, bearer) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    let (reply, response) = oneshot::channel();
    if shared.commands.try_send(command(reply)).is_err() {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    }
    (shared.wake)();
    match tokio::time::timeout(Duration::from_secs(3), response).await {
        Ok(Ok(true)) => empty(StatusCode::NO_CONTENT),
        Ok(Ok(false)) => empty(StatusCode::CONFLICT),
        _ => empty(StatusCode::SERVICE_UNAVAILABLE),
    }
}

async fn import_tracks(shared: &Shared, token: &str, request: ImportRequest) -> Reply {
    if request.tracks.is_empty()
        || request.tracks.len() > 12
        || request.offset.saturating_add(request.tracks.len()) > 1000
        || request.name.trim().is_empty()
        || request.name.chars().count() > 100
        || request.tracks.iter().any(|item| {
            item.title.trim().is_empty()
                || item.artist.trim().is_empty()
                || item.title.chars().count() > 160
                || item.artist.chars().count() > 160
        })
    {
        return empty(StatusCode::BAD_REQUEST);
    }
    let share_key = if let Some(url) = &request.source_url {
        let Some(link) = playlist_links::PublicLink::parse(url) else {
            return empty(StatusCode::BAD_REQUEST);
        };
        Some(link.key())
    } else {
        None
    };
    let Ok(_slot) = shared.import_slot.try_acquire() else {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    };
    {
        let mut draft = shared.draft.lock().unwrap();
        if request.offset == 0 {
            if draft.as_ref().is_some_and(|d| {
                d.owner != token
                    && d.updated.elapsed() < Duration::from_secs(900)
                    && authorized(shared, Some(&d.owner))
            }) {
                return empty(StatusCode::CONFLICT);
            }
            *draft = Some(ImportDraft {
                owner: token.to_owned(),
                name: request.name,
                share_key: share_key.clone(),
                tracks: Vec::new(),
                updated: Instant::now(),
            });
        }
        if !draft
            .as_ref()
            .is_some_and(|d| d.owner == token && d.tracks.len() == request.offset && d.share_key == share_key)
        {
            return empty(StatusCode::CONFLICT);
        }
    }
    let matches = stream::iter(request.tracks.into_iter().map(|item| async move {
        let source = crate::transfer::spotify::Track {
            name: item.title.clone(),
            artists: vec![item.artist.clone()],
            local: false,
            art: None,
            duration: None,
        };
        let result = tokio::time::timeout(
            Duration::from_secs(6),
            crate::transfer::search_song(&shared.api, &source),
        )
        .await;
        let clean = shared.hide_explicit.load(Ordering::Relaxed);
        let (track, status) = match result {
            Ok(Ok(Some((track, sure)))) if !clean || !track.explicit => {
                (Some(track), if sure { "matched" } else { "review" })
            }
            Ok(Ok(_)) => (None, "missing"),
            _ => (None, "unavailable"),
        };
        let row = ImportRow {
            title: item.title,
            artist: item.artist,
            hit: track.as_ref().map(|t| Song::new(t, 64)),
            status,
        };
        (track, row)
    }))
    .buffered(3)
    .collect::<Vec<_>>()
    .await;
    if !authorized(shared, Some(token)) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    let Some(draft) = &mut *shared.draft.lock().unwrap() else {
        return empty(StatusCode::CONFLICT);
    };
    draft.updated = Instant::now();
    let (tracks, rows): (Vec<_>, Vec<_>) = matches.into_iter().unzip();
    draft.tracks.extend(tracks);
    json(&rows)
}

fn save_import(shared: &Shared, token: &str, selection: ImportSelection) -> Reply {
    if !authorized(shared, Some(token)) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    let Ok(_slot) = shared.import_slot.try_acquire() else {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    };
    let mut draft = shared.draft.lock().unwrap();
    let Some(pending) = draft.as_ref().filter(|item| item.owner == token) else {
        return empty(StatusCode::NOT_FOUND);
    };
    let mut indices = selection.indices;
    indices.sort_unstable();
    indices.dedup();
    let tracks: Vec<Track> = indices
        .into_iter()
        .filter_map(|index| pending.tracks.get(index)?.clone())
        .collect();
    if tracks.is_empty() {
        return empty(StatusCode::BAD_REQUEST);
    }
    let playlist = ImportedPlaylist {
        name: pending.name.clone(),
        tracks,
        youtube_id: None,
        share_key: pending.share_key.clone(),
    };
    if shared.commands.try_send(Command::Import(playlist)).is_err() {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    }
    *draft = None;
    (shared.wake)();
    empty(StatusCode::ACCEPTED)
}

fn shared_playlist_id(url: &str) -> Option<String> {
    use crate::link::Link;
    if url.len() > 512 {
        return None;
    }
    let id = match crate::link::parse(url)? {
        Link::Page(Target::Playlist(id)) | Link::Song { list: Some(id), .. } => id,
        _ => return None,
    };
    // Only user-created shared playlists. Library and history have account-specific IDs.
    (id.starts_with("PL") && (3..=128).contains(&id.len())).then_some(id)
}

async fn import_youtube(shared: &Shared, bearer: Option<&str>, url: &str) -> Reply {
    let Some(id) = shared_playlist_id(url) else {
        return empty(StatusCode::BAD_REQUEST);
    };
    let Ok(_slot) = shared.import_slot.try_acquire() else {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    };
    let result = tokio::time::timeout(
        Duration::from_secs(12),
        crate::ytm::playlist(&shared.api, &id, false, Some(MAX_YOUTUBE_IMPORT)),
    )
    .await;
    let Ok(Ok(mut playlist)) = result else {
        return empty(StatusCode::BAD_GATEWAY);
    };
    if !authorized(shared, bearer) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    if shared.hide_explicit.load(Ordering::Relaxed) {
        playlist.tracks.retain(|track| !track.explicit);
    }
    if playlist.tracks.is_empty() {
        return empty(StatusCode::NOT_FOUND);
    }
    let name = playlist.title.trim().chars().take(100).collect::<String>();
    let summary = SavedPlaylist {
        name: name.clone(),
        count: playlist.tracks.len(),
    };
    let command = Command::Import(ImportedPlaylist {
        name,
        tracks: playlist.tracks,
        youtube_id: Some(id),
        share_key: None,
    });
    if shared.commands.try_send(command).is_err() {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    }
    (shared.wake)();
    json(&summary)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairRequest {
    code: String,
    #[serde(default)]
    name: String,
}

async fn pair(request: Request<Incoming>, shared: &Shared) -> Reply {
    let Some(body) = read_json::<PairRequest>(request).await else {
        return empty(StatusCode::BAD_REQUEST);
    };
    let (tx, rx) = oneshot::channel();
    {
        let mut state = shared.pairing.lock().unwrap();
        if state.devices.len() >= MAX_DEVICES
            || !state
                .code
                .as_ref()
                .is_some_and(|(code, at)| code == &body.code && at.elapsed() < PAIR_WINDOW)
        {
            return empty(StatusCode::FORBIDDEN);
        }
        state.code = None;
        let name: String = body
            .name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(28)
            .collect();
        let name = if name.is_empty() {
            format!("Phone {}", state.devices.len() + 1)
        } else {
            name
        };
        state.pending = Some((name, tx));
    }
    (shared.wake)();
    let result = tokio::time::timeout(Duration::from_secs(45), rx).await;
    (shared.wake)();
    match result {
        Ok(Ok(token)) => json(&token),
        _ => empty(StatusCode::FORBIDDEN),
    }
}

async fn find(shared: &Shared, query: &str, category: Category) -> anyhow::Result<SearchReply> {
    use crate::ytm::{self, Filter};
    if category == Category::Songs {
        let tracks = ytm::search_songs_page(&shared.api, query, false)
            .await?
            .tracks;
        return Ok(save_results(shared, None, tracks, Vec::new()));
    }
    let filter = match category {
        Category::Albums => Filter::Albums,
        Category::Playlists => Filter::Playlists,
        Category::Artists => Filter::Artists,
        Category::Songs => unreachable!(),
    };
    let cards = ytm::search_cards(&shared.api, query, filter, false).await?;
    Ok(save_results(shared, None, Vec::new(), cards))
}

async fn browse(api: &crate::ytmapi::Api, target: Target) -> anyhow::Result<Vec<Track>> {
    use crate::ytm;
    match target {
        Target::Album(id) => Ok(ytm::album(api, &id).await?.tracks),
        Target::Playlist(id) => Ok(ytm::playlist(api, &id, false, Some(MAX_RESULTS))
            .await?
            .tracks),
        Target::Artist(id) => Ok(ytm::artist(api, &id, false).await?.top),
        _ => anyhow::bail!("Unsupported collection"),
    }
}

fn save_results(
    shared: &Shared,
    title: Option<String>,
    mut tracks: Vec<Track>,
    cards: Vec<crate::model::Card>,
) -> SearchReply {
    if shared.hide_explicit.load(Ordering::Relaxed) {
        tracks.retain(|track| !track.explicit);
    }
    tracks.truncate(MAX_RESULTS);
    let cards: Vec<_> = cards
        .into_iter()
        .filter(|c| {
            matches!(
                c.target,
                Target::Album(_) | Target::Playlist(_) | Target::Artist(_)
            )
        })
        .take(MAX_RESULTS)
        .collect();
    let result = uuid::Uuid::new_v4().simple().to_string();
    let songs = tracks.iter().map(|t| Song::new(t, 96)).collect();
    let collections = cards
        .iter()
        .map(|c| BrowseResult {
            title: c.title.clone(),
            cover: cover(&c.thumbs, 96),
        })
        .collect();
    let mut recent = shared.results.lock().unwrap();
    if recent.len() == 6 {
        recent.pop_front();
    }
    recent.push_back(Results {
        id: result.clone(),
        tracks,
        collections: cards.into_iter().map(|c| (c.title, c.target)).collect(),
    });
    SearchReply {
        result,
        title,
        songs,
        collections,
    }
}

fn authorized(shared: &Shared, bearer: Option<&str>) -> bool {
    bearer.is_some_and(|token| {
        shared
            .pairing
            .lock()
            .unwrap()
            .devices
            .iter()
            .any(|device| device.token == token)
    })
}

fn command(shared: &Shared, action: Action, bearer: Option<&str>) -> Reply {
    if !authorized(shared, bearer) {
        return empty(StatusCode::UNAUTHORIZED);
    }
    let command = match action {
        Action::Toggle => Command::Toggle,
        Action::Next => Command::Next,
        Action::Previous => Command::Previous,
        Action::Volume { percent } if percent <= 100 => Command::Volume { percent },
        Action::Volume { .. } => return empty(StatusCode::BAD_REQUEST),
        Action::Seek {
            generation,
            seconds,
        } if seconds.is_finite() && seconds >= 0.0 => Command::Seek {
            generation,
            seconds,
        },
        Action::Seek { .. } => return empty(StatusCode::BAD_REQUEST),
        Action::Play {
            result,
            index,
            next,
        } => {
            let track = shared
                .results
                .lock()
                .unwrap()
                .iter()
                .find(|r| r.id == result)
                .and_then(|r| r.tracks.get(index))
                .cloned();
            let Some(track) = track else {
                return empty(StatusCode::NOT_FOUND);
            };
            if shared.hide_explicit.load(Ordering::Relaxed) && track.explicit {
                return empty(StatusCode::FORBIDDEN);
            }
            Command::Play { track, next }
        }
    };
    if shared.commands.try_send(command).is_err() {
        return empty(StatusCode::TOO_MANY_REQUESTS);
    }
    (shared.wake)();
    empty(StatusCode::ACCEPTED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_playlist_import_accepts_only_supported_links() {
        let link = "https://music.youtube.com/playlist?list=PLexample&si=share";
        assert_eq!(shared_playlist_id(link).as_deref(), Some("PLexample"));
        let link = "https://youtu.be/lYBUbBu4W08?list=PLexample";
        assert_eq!(shared_playlist_id(link).as_deref(), Some("PLexample"));
        for link in [
            "https://music.youtube.com/playlist?list=FEmusic_liked_videos",
            "https://www.youtube.com/playlist?list=WL",
            "https://youtube.com.example.com/playlist?list=PLexample",
            "https://youtu.be/lYBUbBu4W08",
        ] {
            assert_eq!(shared_playlist_id(link), None);
        }
    }

    #[tokio::test]
    async fn pairing_gates_commands_and_state() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let api = Arc::new(crate::ytmapi::Api::new(&dir));
        let mut companion = Companion::start_on(
            Ipv4Addr::LOCALHOST,
            api,
            &tokio::runtime::Handle::current(),
            Arc::new(|| {}),
        )
        .unwrap();
        let origin = format!("http://{}", companion.shared.address);
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .no_proxy()
            .build()
            .unwrap();
        let state_url = format!("{origin}/state");
        assert_eq!(
            client.get(&state_url).send().await.unwrap().status(),
            StatusCode::UNAUTHORIZED
        );
        let first = pair_test_phone(&companion, &client, &origin, "First phone").await;
        companion.open_pairing().unwrap();
        let token = pair_test_phone(&companion, &client, &origin, "Second phone").await;
        companion.open_pairing().unwrap();
        let third = pair_test_phone(&companion, &client, &origin, "Third phone").await;
        assert!(companion.open_pairing().is_err());
        assert!(authorized(&companion.shared, Some(&third)));
        let devices = companion.devices();
        assert_eq!(
            devices
                .iter()
                .map(|(_, name)| name.as_str())
                .collect::<Vec<_>>(),
            ["First phone", "Second phone", "Third phone"]
        );
        companion.remove(devices[0].0);
        assert_eq!(
            client
                .get(&state_url)
                .bearer_auth(first)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let state = client
            .get(state_url)
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(state.status(), StatusCode::OK);
        let command_url = format!("{origin}/command");
        let send = || {
            client
                .post(&command_url)
                .bearer_auth(&token)
                .json(&serde_json::json!({ "action": "next" }))
        };
        assert_eq!(send().send().await.unwrap().status(), StatusCode::FORBIDDEN);
        assert_eq!(
            send()
                .header("origin", &origin)
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::ACCEPTED
        );
        assert!(matches!(companion.take_command(), Some(Command::Next)));
        let volume = |percent| {
            client
                .post(&command_url)
                .bearer_auth(&token)
                .header("origin", &origin)
                .json(&serde_json::json!({ "action": "volume", "percent": percent }))
        };
        assert_eq!(
            volume(101).send().await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            volume(25).send().await.unwrap().status(),
            StatusCode::ACCEPTED
        );
        assert!(matches!(
            companion.take_command(),
            Some(Command::Volume { percent: 25 })
        ));
    }

    async fn pair_test_phone(
        companion: &Companion,
        client: &reqwest::Client,
        origin: &str,
        name: &str,
    ) -> String {
        let code = companion
            .shared
            .pairing
            .lock()
            .unwrap()
            .code
            .as_ref()
            .unwrap()
            .0
            .clone();
        let request = client
            .post(format!("{origin}/pair"))
            .header("origin", origin)
            .json(&serde_json::json!({ "code": code, "name": name }));
        let phone = tokio::spawn(async move {
            request
                .send()
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json::<String>()
                .await
                .unwrap()
        });
        tokio::time::timeout(Duration::from_secs(2), async {
            while companion.pending_name().is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert_eq!(companion.pending_name().as_deref(), Some(name));
        assert!(!phone.is_finished());
        companion.approve();
        phone.await.unwrap()
    }
}
