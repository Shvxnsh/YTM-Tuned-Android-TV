use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use egui::{Color32, Rect, Sense, Ui, pos2, vec2};

use super::{Action, App, widgets};
use crate::phone_companion::{Command, Companion, ImportedPlaylist, MAX_QUEUE, PhonePlaylist, Playback, QueueMove, Song};

fn playlist_key(playlist: &ImportedPlaylist) -> String {
    let mut hash = DefaultHasher::new();
    playlist.key().hash(&mut hash);
    format!("{:016x}", hash.finish())
}

pub(super) fn panel(app: &mut App, ui: &mut Ui) {
    pairing_panel(app, ui, false);
}

pub(super) fn playlist_panel(app: &mut App, ui: &mut Ui) {
    pairing_panel(app, ui, true);
}

fn pairing_panel(app: &mut App, ui: &mut Ui, playlists: bool) {
    if !super::tv_layout(ui.ctx().content_rect()) {
        return;
    }
    ui.group(|ui| {
        ui.heading(if playlists { tr!("phone-playlists-title") } else { tr!("phone-title") });
        ui.label(if playlists { tr!("phone-playlists-description") } else { tr!("phone-description") });
        if let Some(companion) = &mut app.phone_companion {
            let devices = companion.devices();
            if !devices.is_empty() {
                ui.label(tr!("phone-paired-devices"));
                for (id, name) in &devices {
                    ui.push_id(*id, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(name);
                            if widgets::pill(ui, tr!("phone-remove"), None, false).clicked() {
                                companion.remove(*id);
                            }
                        });
                    });
                }
            }
            if let Some(name) = companion.pending_name() {
                ui.label(tr!("phone-approve-device", name = name.as_str()));
                if widgets::pill(ui, tr!("phone-approve"), None, true).clicked() {
                    companion.approve();
                    ui.ctx().request_repaint();
                }
            } else if let Some(qr) = companion.qr(playlists) {
                ui.horizontal(|ui| {
                    draw_qr(ui, qr);
                    ui.label(tr!("phone-scan"));
                });
            } else if devices.len() < crate::phone_companion::MAX_DEVICES
                && widgets::pill(ui, tr!("phone-add"), None, true).clicked()
                && companion.open_pairing().is_ok()
            {
                ui.ctx().request_repaint();
                ui.ctx().request_repaint_after(Duration::from_secs(120));
            }
            if playlists && !devices.is_empty() {
                ui.label(tr!("phone-playlists-connected"));
            }
            if widgets::pill(ui, tr!("phone-stop"), None, false).clicked() {
                app.phone_companion = None;
            }
        } else if widgets::pill(ui, if playlists { tr!("phone-playlists-connect") } else { tr!("phone-connect") }, None, true).clicked() {
            let ctx = ui.ctx().clone();
            match Companion::start(
                app.backend.api(),
                app.backend.runtime_handle(),
                Arc::new(move || ctx.request_repaint()),
            ) {
                Ok(companion) => {
                    app.phone_companion = Some(companion);
                    ui.ctx().request_repaint_after(Duration::from_secs(120));
                }
                Err(e) => {
                    log::debug!("Phone companion could not start: {e:#}");
                    app.toast(tr!("phone-network-error"));
                }
            }
        }
    });
    ui.add_space(12.0);
}

fn draw_qr(ui: &mut Ui, qr: &qrcodegen::QrCode) {
    let step = (184.0 / (qr.size() + 8) as f32).floor().max(1.0);
    let (rect, _) =
        ui.allocate_exact_size(vec2(step, step) * (qr.size() + 8) as f32, Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    for y in 0..qr.size() {
        let mut x = 0;
        while x < qr.size() {
            let start = x;
            while x < qr.size() && qr.get_module(x, y) {
                x += 1;
            }
            if x > start {
                let min =
                    rect.min + pos2((start + 4) as f32 * step, (y + 4) as f32 * step).to_vec2();
                ui.painter().rect_filled(
                    Rect::from_min_size(min, vec2((x - start) as f32 * step, step)),
                    0.0,
                    Color32::BLACK,
                );
            } else {
                x += 1;
            }
        }
    }
}

impl App {
    /// Match the visible queue and current song when applying a phone's drag.
    fn phone_queue_version(&self, start: usize) -> String {
        let mut hash = DefaultHasher::new();
        self.generation.hash(&mut hash);
        start.hash(&mut hash);
        for entry in self.queue.entries.iter().skip(start).take(MAX_QUEUE) {
            entry.track.id.hash(&mut hash);
            entry.jam_id().hash(&mut hash);
        }
        format!("{:016x}", hash.finish())
    }

    fn move_phone_queue_entry(&mut self, change: QueueMove) -> bool {
        let start = self.queue.index.map_or(0, |index| index + 1);
        let from = start + change.from;
        let to = start + change.to;
        if self.jam.guest()
            || to >= self.queue.entries.len()
            || change.version != self.phone_queue_version(start)
        {
            return false;
        }
        let Some(entry) = self.queue.entries.get(from) else {
            return false;
        };
        self.apply(Action::QueueMove {
            from,
            gap: to + usize::from(to > from),
            id: entry.track.id.clone(),
            entry: entry.jam_id().map(str::to_owned),
        });
        true
    }

    pub(super) fn set_tv_volume(&self, percent: u8) {
        if crate::android::media_volume(Some(percent)).is_ok() {
            self.audio.set_volume(1.0);
        } else {
            log::warn!("TV media volume is unavailable");
        }
    }

    pub(super) fn sync_phone_companion(&mut self, ctx: &egui::Context) {
        let Some(mut companion) = self.phone_companion.take() else {
            return;
        };
        if !companion.keep_open() {
            return;
        }
        companion.set_hide_explicit(self.queue.hide_explicit);
        for _ in 0..8 {
            let Some(command) = companion.take_command() else {
                break;
            };
            match command {
                Command::Toggle => self.apply(Action::TogglePlay),
                Command::Next => self.next(),
                Command::Previous => self.prev(),
                Command::Volume { percent } => self.set_tv_volume(percent),
                Command::Seek {
                    generation,
                    seconds,
                } if generation == self.generation => {
                    if let Some(duration) = self.audio.status.duration() {
                        self.seek_to(Duration::from_secs_f64(seconds.min(duration.as_secs_f64())));
                    }
                }
                Command::Seek { .. } => {}
                Command::MoveQueue(change, reply) => {
                    if !reply.is_closed() {
                        let moved = self.move_phone_queue_entry(change);
                        let _ = reply.send(moved);
                    }
                }
                Command::PlayQueued(track, reply) => {
                    let start = self.queue.index.map_or(0, |index| index + 1);
                    let index = start + track.index;
                    let playable = !reply.is_closed()
                        && !self.jam.guest()
                        && track.version == self.phone_queue_version(start)
                        && self.queue.entries.get(index).is_some_and(|entry| !self.hide_explicit || !entry.track.explicit);
                    if playable {
                        self.apply(Action::QueueJump(index));
                    }
                    let _ = reply.send(playable);
                }
                Command::PlayPlaylist(selection, reply) => {
                    let mut played = false;
                    if !reply.is_closed() && !self.jam.guest()
                        && let Some(playlist) = self.tv_imports.iter().find(|playlist| playlist_key(playlist) == selection.key)
                        && let Some(index) = playlist.tracks.iter().position(|track| !self.hide_explicit || !track.explicit)
                    {
                        self.apply(Action::PlayFound(playlist.tracks.clone(), index));
                        played = true;
                    }
                    let _ = reply.send(played);
                }
                Command::Import(playlist) => {
                    let key = playlist.key();
                    self.tv_imports.retain(|old| !old.has_key(&key));
                    self.tv_imports.insert(0, playlist);
                    self.tv_imports.truncate(12);
                    self.toast(tr!("tv-import-saved"));
                }
                Command::Play { track, next } => {
                    if next {
                        self.apply(Action::PlayNext(track));
                    } else if !self.jam.guest() && !self.explicit_hidden(&track) {
                        let entry = super::jam::host_entry(self, track, false);
                        self.queue.play_now(entry);
                        super::jam::reorder(self);
                        self.play_current();
                    }
                }
            }
        }
        let watching = companion.watching();
        if watching {
            // Android handles the hardware volume keys. A low rate read while a phone
            // is watching keeps both controls in sync when playback is paused.
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if watching && companion.refresh_due() {
            let start = self.queue.index.map_or(0, |index| index + 1);
            let queue = self
                .queue
                .entries
                .iter()
                .skip(start)
                .take(MAX_QUEUE)
                .map(|entry| Song::new(&entry.track, 96))
                .collect();
            companion.publish(Playback {
                generation: self.generation,
                song: self.current().map(|t| Song::new(t, 480)),
                queue,
                queue_version: (!self.jam.guest()).then(|| self.phone_queue_version(start)),
                playlists: self.tv_imports.iter().filter(|_| !self.jam.guest()).map(|playlist| PhonePlaylist {
                    key: playlist_key(playlist),
                    name: playlist.name.clone(),
                    count: playlist.tracks.len(),
                }).collect(),
                playing: self.playing(),
                buffering: self.buffering,
                position: self.audio.status.position().as_secs_f64(),
                duration: self
                    .audio
                    .status
                    .duration()
                    .map_or(0.0, |d| d.as_secs_f64()),
                speed: f64::from(self.audio.status.speed()),
                volume: crate::android::media_volume(None).unwrap_or(0),
            });
        } else if watching {
            // A command can be processed on the one frame just before the sample window.
            // Schedule that pending sample without running a polling loop while paused.
            companion.wake_for_sample(ctx);
        }
        self.phone_companion = Some(companion);
    }
}
