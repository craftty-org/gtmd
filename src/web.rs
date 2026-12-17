// Copyright (c) 2026
// Author: prjctimg <prjctimg@outlook.com>
//
// Read-only JSON status endpoint, so a script, a home-screen widget or a
// web page can read what is playing without attaching to the IPC socket.
//
// This is free software released under the GPL-3.0 license.

use std::net::SocketAddr;
use std::sync::Arc;

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tracing::{debug, info, warn};

use crate::daemon::DaemonInner;
use gtm_core::shared::global::{DaemonState, PlaybackStatus};

/// The payload: current playback status and the current track, nothing else.
///
/// The daemon holds a listening history, a library and a queue; the endpoint
/// exists to answer "what is playing", so it answers that. Every field here is
/// about current playback, which makes it safe to bind to a LAN.
#[derive(Serialize)]
struct Status<'a> {
    playing: bool,
    status: &'a str,
    volume: u8,
    repeat: &'a str,
    shuffle: bool,
    buffering: bool,
    track: Option<Track<'a>>,
}

/// Borrowed view of the current track, so the endpoint cannot drift from the
/// struct the rest of the daemon passes around.
#[derive(Serialize)]
struct Track<'a> {
    title: &'a str,
    artist: &'a str,
    album: &'a str,
    duration: f64,
    position: f64,
    /// Seconds left, or `None` for a live stream with no end.
    remaining: Option<f64>,
    /// Original cover source (remote URL) when available. Local filesystem
    /// paths are never exposed here; use `cover` for a fetchable image.
    cover_url: Option<&'a str>,
    /// A fetchable cover image for the current track (`/cover`), when one
    /// exists. This serves the local cached cover or redirects to the remote
    /// cover URL, so clients can display artwork without filesystem access.
    cover: Option<&'a str>,
}

/// Serve the endpoint until the process exits.
///
/// Binding failures are logged and the daemon carries on: the endpoint is an
/// extra surface, and a port already in use must not stop playback.
pub(crate) async fn serve(inner: Arc<DaemonInner>, addr: SocketAddr) {
    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            warn!("status endpoint not started on {addr}: {e}");
            return;
        }
    };
    // The port is reported after the bind, so `web_addr = 0` (or any other
    // ephemeral port) can be discovered from the log.
    match listener.local_addr() {
        Ok(a) => info!("status endpoint on http://{a}/status.json"),
        Err(_) => info!("status endpoint started on {addr}"),
    }
    tokio::spawn(async move {
        loop {
            let Ok((stream, peer)) = listener.accept().await else {
                debug!("status endpoint accept failed");
                continue;
            };
            let inner = inner.clone();
            tokio::spawn(async move {
                if let Err(e) = handle(&inner, stream).await {
                    debug!("status endpoint connection from {peer} ended: {e}");
                }
            });
        }
    });
}

async fn handle(inner: &DaemonInner, mut stream: tokio::net::TcpStream) -> std::io::Result<()> {
    // Bounded: a client that opens a socket and sends nothing must not tie up
    // a task, and a client that streams a body must not be read forever.
    let mut buf = [0u8; 1024];
    let n = tokio::time::timeout(std::time::Duration::from_secs(5), stream.read(&mut buf))
        .await
        .map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::TimedOut, "request read timed out")
        })??;
    let req = String::from_utf8_lossy(&buf[..n]);
    let path = req
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("/");

    // `GET` and `HEAD` only. This daemon can delete files, and an endpoint on
    // the network answering any verb would be a much larger decision than the
    // one being made here.
    let method = req.split_whitespace().next().unwrap_or("");

    // Cover image is served as a separate resource so widgets can <img src=...>.
    if matches!(method, "GET" | "HEAD") && (path == "/cover" || path == "/cover.jpg") {
        let (cover_url, cover_path) = {
            let state = inner.state.read().await;
            let t = state.current_track.as_ref();
            (
                t.and_then(|t| t.cover_url.clone()),
                t.and_then(|t| t.cover_path.clone()),
            )
        };
        return serve_cover(
            &mut stream,
            method == "HEAD",
            cover_url.as_deref(),
            cover_path.as_deref(),
        )
        .await;
    }

    let (code, content_type, body) = {
        let state = inner.state.read().await;
        reply(method, path, &state)
    };

    let head = format!(
        "HTTP/1.1 {code} {}\r\n\
         content-type: {content_type}\r\n\
         content-length: {}\r\n\
         access-control-allow-origin: *\r\n\
         cache-control: no-store\r\n\
         connection: close\r\n\r\n",
        reason(code),
        body.len(),
    );
    stream.write_all(head.as_bytes()).await?;
    if method != "HEAD" {
        stream.write_all(&body).await?;
    }
    stream.flush().await
}

async fn serve_cover(
    stream: &mut tokio::net::TcpStream,
    head_only: bool,
    cover_url: Option<&str>,
    cover_path: Option<&str>,
) -> std::io::Result<()> {
    // Prefer a local cached file (no external fetch). Fall back to redirecting
    // to the remote cover URL. Never expose filesystem paths in headers/body.
    if let Some(path) = cover_path {
        let path = std::path::Path::new(path);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(path) {
                let ct = match path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "png" => "image/png",
                    "webp" => "image/webp",
                    "gif" => "image/gif",
                    _ => "image/jpeg",
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: {ct}\r\ncontent-length: {}\r\naccess-control-allow-origin: *\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
                    bytes.len()
                );
                stream.write_all(head.as_bytes()).await?;
                if !head_only {
                    stream.write_all(&bytes).await?;
                }
                stream.flush().await?;
                return Ok(());
            }
        }
    }
    if let Some(url) = cover_url {
        if url.starts_with("http://") || url.starts_with("https://") {
            let head = format!(
                "HTTP/1.1 302 Found\r\nlocation: {url}\r\ncontent-length: 0\r\naccess-control-allow-origin: *\r\ncache-control: no-store\r\nconnection: close\r\n\r\n"
            );
            stream.write_all(head.as_bytes()).await?;
            stream.flush().await?;
            return Ok(());
        }
    }
    let body = b"no cover";
    let head = format!(
        "HTTP/1.1 404 Not Found\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: {}\r\naccess-control-allow-origin: *\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    if !head_only {
        stream.write_all(body).await?;
    }
    stream.flush().await
}

fn status_name(status: PlaybackStatus) -> &'static str {
    match status {
        PlaybackStatus::Stopped => "stopped",
        PlaybackStatus::Playing => "playing",
        PlaybackStatus::Paused => "paused",
        PlaybackStatus::Connecting => "connecting",
    }
}

fn repeat_name(repeat: gtm_core::shared::global::RepeatMode) -> &'static str {
    match repeat {
        gtm_core::shared::global::RepeatMode::Off => "off",
        gtm_core::shared::global::RepeatMode::One => "one",
        gtm_core::shared::global::RepeatMode::All => "all",
    }
}

/// Map a request to a status code and body.
///
/// Split out from the socket so the routing can be exercised without binding a
/// port, which the test suite cannot do.
fn reply(method: &str, path: &str, state: &DaemonState) -> (u16, &'static str, Vec<u8>) {
    match (method, path) {
        ("GET" | "HEAD", p) if p == "/status.json" || p == "/" => {
            let has_cover = state.current_track.as_ref().is_some_and(|t| {
                t.cover_url.as_deref().is_some_and(|u| !u.is_empty())
                    || t.cover_path.as_deref().is_some_and(|p| !p.is_empty())
            });
            let track = state.current_track.as_ref().map(|t| Track {
                title: &t.title,
                artist: &t.artist,
                album: &t.album,
                duration: t.duration,
                position: state.time_pos,
                // A live stream has no end, so there is no countdown to report
                // rather than one that never reaches zero.
                remaining: (t.duration > 0.0).then(|| (t.duration - state.time_pos).max(0.0)),
                cover_url: t
                    .cover_url
                    .as_deref()
                    .filter(|u| u.starts_with("http://") || u.starts_with("https://")),
                cover: has_cover.then_some("/cover"),
            });
            let status = Status {
                playing: state.status == PlaybackStatus::Playing,
                status: status_name(state.status),
                volume: state.volume,
                repeat: repeat_name(state.repeat),
                shuffle: state.shuffle,
                buffering: state.status == PlaybackStatus::Connecting,
                track,
            };
            match serde_json::to_vec(&status) {
                Ok(b) => (200, "application/json", b),
                Err(e) => (500, "application/json", format!("{e}").into_bytes()),
            }
        }
        ("GET" | "HEAD", _) => (404, "application/json", b"not found".to_vec()),
        _ => (405, "application/json", b"method not allowed".to_vec()),
    }
}

fn reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        302 => "Found",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtm_core::shared::track::TrackInfo;

    fn playing() -> DaemonState {
        let mut s = DaemonState::new();
        s.status = PlaybackStatus::Playing;
        s.time_pos = 12.0;
        s.volume = 80;
        s.current_track = Some(TrackInfo {
            title: "Nachtflügel".into(),
            artist: "X".into(),
            album: "Y".into(),
            duration: 300.0,
            cover_url: Some("https://example.com/cover.jpg".into()),
            ..Default::default()
        });
        s
    }

    #[test]
    fn reports_the_current_track() {
        let (code, _, body) = reply("GET", "/status.json", &playing());
        assert_eq!(code, 200);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["playing"], true);
        assert_eq!(v["status"], "playing");
        assert_eq!(v["volume"], 80);
        assert_eq!(v["track"]["title"], "Nachtflügel");
        assert_eq!(v["track"]["remaining"], 288.0);
        assert_eq!(v["track"]["cover_url"], "https://example.com/cover.jpg");
        assert_eq!(v["track"]["cover"], "/cover");
    }

    /// A live stream has no end, so `remaining` is absent rather than a
    /// countdown that never reaches zero.
    #[test]
    fn live_stream_has_no_remaining() {
        let mut s = playing();
        s.current_track.as_mut().unwrap().duration = 0.0;
        let (_, _, body) = reply("GET", "/status.json", &s);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(v["track"]["remaining"].is_null(), "{v}");
    }

    #[test]
    fn idle_reports_no_track() {
        let (code, _, body) = reply("GET", "/status.json", &DaemonState::new());
        assert_eq!(code, 200);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["playing"], false);
        assert_eq!(v["status"], "stopped");
        assert!(v["track"].is_null(), "{v}");
    }

    /// Only reads. The daemon can delete files, and an endpoint on the
    /// network taking a write verb is a much bigger decision than the one
    /// being made here.
    #[test]
    fn writes_are_refused() {
        for m in ["POST", "PUT", "DELETE", "PATCH", "OPTIONS"] {
            assert_eq!(reply(m, "/status.json", &playing()).0, 405, "{m}");
        }
        assert_eq!(reply("GET", "/nope", &playing()).0, 404);
        assert_eq!(reply("GET", "/", &playing()).0, 200);
    }

    /// The endpoint must not become a second IPC surface. Every field here is
    /// about current playback status; a listening history, a queue or a file
    /// path would not be.
    #[test]
    fn payload_is_playback_status_only() {
        let (_, _, body) = reply("GET", "/status.json", &playing());
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let obj = v.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "buffering",
                "playing",
                "repeat",
                "shuffle",
                "status",
                "track",
                "volume"
            ]
        );
        let t = obj["track"].as_object().unwrap();
        let mut tk: Vec<&str> = t.keys().map(String::as_str).collect();
        tk.sort();
        assert_eq!(
            tk,
            [
                "album",
                "artist",
                "cover",
                "cover_url",
                "duration",
                "position",
                "remaining",
                "title"
            ]
        );
    }

    /// Local filesystem paths must never be exposed to network clients.
    #[test]
    fn local_cover_path_is_not_exposed() {
        let mut s = playing();
        {
            let t = s.current_track.as_mut().unwrap();
            t.cover_url = None;
            t.cover_path = Some("/home/user/.cache/gtm/covers/abc.jpg".into());
        }
        let (_, _, body) = reply("GET", "/status.json", &s);
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(v["track"]["cover_url"].is_null(), "{v}");
        assert_eq!(v["track"]["cover"], "/cover");
        assert!(!body.windows("/home/user".len()).any(|w| w == b"/home/user"));
    }

    /// Every status `reply` can return has its own reason phrase, so a client
    /// reading the status line is not told "Internal Server Error" for a 404.
    ///
    /// It previously asserted no code maps to that phrase, which is false: 500
    /// is exactly what it is for, so the test failed on its own subject.
    #[test]
    fn reasons_cover_every_status_emitted() {
        for (code, phrase) in [
            (200, "OK"),
            (302, "Found"),
            (404, "Not Found"),
            (405, "Method Not Allowed"),
            (500, "Internal Server Error"),
        ] {
            assert_eq!(reason(code), phrase, "code {code}");
        }
        // Anything unlisted still answers with a valid phrase, not a blank.
        for code in [400, 403, 418, 503] {
            assert!(!reason(code).is_empty(), "code {code}");
        }
    }
}
