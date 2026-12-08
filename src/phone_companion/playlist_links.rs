//! Track metadata from publicly rendered playlist pages.
use std::time::Duration;

use anyhow::{Result, ensure};
use reqwest::Url;
use serde::Serialize;
use serde_json::Value;

use super::ExportTrack;

const MAX_TRACKS: usize = 200;
const MAX_BODY: usize = 3 * 1024 * 1024;

pub(super) enum PublicLink {
    Spotify(String),
    Apple { page: Url, id: String },
}

#[derive(Serialize)]
pub(super) struct PublicPlaylist {
    name: String,
    tracks: Vec<ExportTrack>,
    url: String,
    partial: bool,
}

impl PublicLink {
    pub(super) fn parse(link: &str) -> Option<Self> {
        if link.len() > 512 {
            return None;
        }
        let mut page = Url::parse(link.trim()).ok()?;
        if page.scheme() != "https" || !page.username().is_empty()
            || page.password().is_some() || page.port().is_some()
        {
            return None;
        }
        let parts: Vec<_> = page.path().trim_end_matches('/').split('/').skip(1).collect();
        match page.host_str()? {
            "open.spotify.com" => {
                let id = match parts.as_slice() {
                    ["playlist", id] | ["embed", "playlist", id] => *id,
                    [locale, "playlist", id] if locale.starts_with("intl-") => *id,
                    _ => return None,
                };
                (id.len() == 22 && id.bytes().all(|c| c.is_ascii_alphanumeric()))
                    .then(|| Self::Spotify(id.to_owned()))
            }
            "music.apple.com" => {
                let (country, id) = match parts.as_slice() {
                    [country, "playlist", id] | [country, "playlist", _, id] => (*country, *id),
                    _ => return None,
                };
                if country.len() != 2 || !country.bytes().all(|c| c.is_ascii_lowercase())
                    || !id.starts_with("pl.") || id.len() > 90
                    || !id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
                {
                    return None;
                }
                let id = id.to_owned();
                page.set_query(None);
                page.set_fragment(None);
                Some(Self::Apple { page, id })
            }
            _ => None,
        }
    }

    pub(super) fn key(&self) -> String {
        match self {
            Self::Spotify(id) => format!("spotify:{id}"),
            Self::Apple { id, .. } => format!("apple:{id}"),
        }
    }

    fn source_url(&self) -> String {
        match self {
            Self::Spotify(id) => format!("https://open.spotify.com/playlist/{id}"),
            Self::Apple { page, .. } => page.to_string(),
        }
    }

    pub(super) async fn read(self) -> Result<Option<PublicPlaylist>> {
        let url = match &self {
            Self::Spotify(id) => format!("https://open.spotify.com/embed/playlist/{id}"),
            Self::Apple { page, .. } => page.to_string(),
        };
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let mut response = client.get(url).send().await?;
        if matches!(response.status().as_u16(), 401 | 403 | 404) {
            return Ok(None);
        }
        ensure!(response.status().is_success(), "Playlist page unavailable");
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            ensure!(bytes.len() + chunk.len() <= MAX_BODY, "Playlist page is too large");
            bytes.extend_from_slice(&chunk);
        }
        Ok(self.parse_page(std::str::from_utf8(&bytes)?))
    }

    fn parse_page(&self, page: &str) -> Option<PublicPlaylist> {
        let script = match self {
            Self::Spotify(_) => "__NEXT_DATA__",
            Self::Apple { .. } => "serialized-server-data",
        };
        let data = script_json(page, script)?;
        let (name, rows, expected, artist) = match self {
            Self::Spotify(_) => {
                let entity = data.pointer("/props/pageProps/state/data/entity")?;
                if entity["type"].as_str()? != "playlist" {
                    return None;
                }
                let rows = entity["trackList"].as_array()?;
                (
                    clean(entity["name"].as_str()?, 100),
                    rows.iter().filter(|row| row["entityType"] == "track").collect::<Vec<_>>(),
                    rows.len(),
                    "subtitle",
                )
            }
            Self::Apple { .. } => {
                let sections = data["data"].as_array()?.iter()
                    .find_map(|chunk| chunk.pointer("/data/sections")?.as_array())?;
                let header = sections.iter().find(|section| section["itemKind"] == "containerDetailHeaderLockup")?
                    .pointer("/items/0")?;
                let rows = sections.iter().filter(|section| section["itemKind"] == "trackLockup")
                    .filter_map(|section| section["items"].as_array()).flatten().collect::<Vec<_>>();
                let expected = header["trackCount"].as_u64()
                    .and_then(|count| usize::try_from(count).ok()).unwrap_or(rows.len());
                (clean(header["title"].as_str()?, 100), rows, expected, "artistName")
            }
        };
        let tracks = rows.iter().filter_map(|row| {
            let title = clean(row["title"].as_str()?, 160);
            let artist = clean(row[artist].as_str()?, 160);
            (!title.is_empty() && !artist.is_empty()).then_some(ExportTrack { title, artist })
        }).take(MAX_TRACKS).collect::<Vec<_>>();
        if name.is_empty() || tracks.is_empty() {
            return None;
        }
        let partial = expected.max(rows.len()) > tracks.len();
        Some(PublicPlaylist { name, tracks, url: self.source_url(), partial })
    }
}

fn clean(text: &str, limit: usize) -> String {
    text.trim().chars().filter(|c| !c.is_control()).take(limit).collect()
}

fn script_json(page: &str, id: &str) -> Option<Value> {
    let data = page.split("<script").skip(1).find_map(|part| {
        let (attributes, body) = part.split_once('>')?;
        let id_matches = attributes.split_ascii_whitespace()
            .filter_map(|attr| attr.strip_prefix("id="))
            .any(|value| value.trim_matches(['"', '\'']) == id);
        id_matches.then(|| body.split_once("</script>").map(|(data, _)| data)).flatten()
    })?;
    serde_json::from_str(data).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_supported_public_playlist_addresses() {
        let spotify = PublicLink::parse("https://open.spotify.com/intl-en/playlist/6gnLdw4ucnRv60CnwTNCfm?si=test").unwrap();
        assert_eq!(spotify.key(), "spotify:6gnLdw4ucnRv60CnwTNCfm");
        let apple = PublicLink::parse("https://music.apple.com/in/playlist/example/pl.u-example?ls=1").unwrap();
        assert_eq!(apple.key(), "apple:pl.u-example");
        assert_eq!(apple.source_url(), "https://music.apple.com/in/playlist/example/pl.u-example");
        for invalid in [
            "https://music.apple.com.evil.example/us/playlist/x/pl.u-test",
            "https://evil.example@music.apple.com/us/playlist/x/pl.u-test",
            "https://music.apple.com:8080/us/playlist/x/pl.u-test",
            "http://music.apple.com/us/playlist/x/pl.u-test",
            "https://open.spotify.com/track/6gnLdw4ucnRv60CnwTNCfm",
            "https://music.apple.com/us/album/x/pl.u-test",
        ] {
            assert!(PublicLink::parse(invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn reads_public_track_lists_and_reports_partial_results() {
        let apple = PublicLink::parse("https://music.apple.com/in/playlist/example/pl.u-example").unwrap();
        let playlist = apple.parse_page(r#"<script type="application/json" id="serialized-server-data">{"data":[{"data":{"sections":[
            {"itemKind":"containerDetailHeaderLockup","items":[{"title":"Apple list","trackCount":4}]},
            {"itemKind":"trackLockup","items":[{"title":"First","artistName":"An artist"},{"title":"Next","artistName":"Another artist"}]},
            {"itemKind":"bubbleLockup","items":[{"title":"Artist suggestion"}]}]}}]}</script>"#).unwrap();
        assert_eq!(playlist.name, "Apple list");
        assert_eq!(playlist.tracks.len(), 2);
        assert_eq!(playlist.tracks[1].artist, "Another artist");
        assert!(playlist.partial);

        let spotify = PublicLink::parse("https://open.spotify.com/playlist/6gnLdw4ucnRv60CnwTNCfm").unwrap();
        let playlist = spotify.parse_page(r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"state":{"data":{"entity":{
            "type":"playlist","name":"Spotify list","trackList":[{"entityType":"track","title":"First","subtitle":"An artist"},
            {"entityType":"episode","title":"A podcast","subtitle":"A host"}]}}}}}}</script>"#).unwrap();
        assert_eq!(playlist.tracks.len(), 1);
        assert_eq!(playlist.tracks[0].title, "First");
    }
}
