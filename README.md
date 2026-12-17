# [gtmd](https://gtmd.dev)

`gtmd` is the background audio daemon for gtm. It keeps playback alive and
serves clients over a local IPC socket.

## Features

- Local IPC socket for clients (Unix socket on Unix, named pipe on Windows)
- Playback for local files and remote streams (HTTP/HTTPS)
- Internet radio with ICY metadata and `cliamp` radio directory support
- Podcasts with time-synced transcripts
- YouTube search, stream resolution, and download via `yt-dlp`
- Provider integrations (e.g., Spotify via `librespot`, Tidal/YouTube via `yt-dlp`)
- Music charts (Deezer, Apple Music)
- Background library scanning and indexing with metadata extraction
- SQLite-backed library database
- Playlist and queue management (including import/export)
- Equalizer presets, pre-gain, crossfade, reverb, and mono downmix
- Sleep timer
- Lyrics lookup from LRCLIB (including local `.lrc` files)
- Cover art lookup and caching
- Last.fm integration
- MPRIS D-Bus media controls
- Discord Rich Presence (Unix)
- Read-only web status endpoint

## Download

Install the latest release with the install script:

```bash
curl -fsSL https://gtmd.dev/install.sh | bash
```

For nightly builds:

```bash
curl -fsSL https://gtmd.dev/install.sh | bash -s -- --nightly
```

You can also download an archive from the [releases page](https://github.com/craftty-org/gtmd/releases), extract it, and run
`./install.sh` from the extracted directory.

## Build from source

```bash
git clone https://github.com/craftty-org/gtmd
cd gtmd
cargo build --release
```

To include optional features:

```bash
cargo build --release --features mpris,youtube,pulseaudio
```

## Usage

Start the daemon:

```bash
gtmd
```

Common options:

```bash
gtmd --socket /path/to/gtmd.sock
gtmd --library /path/to/library.db
gtmd --config /path/to/config-dir
gtmd --backend rodio
gtmd --backend pulseaudio
gtmd --verbose
```

`gtmd` reads daemon-related settings from `$XDG_CONFIG_HOME/gtm/config.toml`
(cover providers/cache, web status address, Discord app id, resume on startup,
file deletion policy, notification ducking, and provider settings).

## Documentation

- [gtmd.dev](https://gtmd.dev)
- [gtmd(1)](docs/man/gtmd.1.md)
- [gtmd-ipc(1)](docs/man/gtmd-ipc.1.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## License

Copyright (c) 2026 prjctimg.

Released under the GPL-3.0 license. See [LICENSE](LICENSE).
