# gtmd ASM rewrite spec

Status: in-progress implementation spec for the daemon ASM interop rewrite.

## Goals

- Reduce CPU load in the audio pipeline by moving hot per-sample/per-pixel work into AArch64 assembly (GNU `as` / `.S`), called from Rust via FFI.
- Fix playback clipping by inserting an ASM soft-clip/normalization stage in the daemon-controlled playback path.
- Move cover color extraction and palette generation to local ASM-backed code owned by this repo.
- Keep non-performance-critical daemon logic in Rust.

## Non-goals / constraints

- `gtm-core` is an external git dependency; we do not fork it in this change. The daemon integrates ASM by owning the hot-path wrappers and by replacing local palette extraction.
- Target is Linux AArch64 (`aarch64-unknown-linux-*`), matching the current build host. Build script compiles ASM only for `aarch64`; non-aarch64 builds use a safe Rust fallback so the crate still compiles.
- No behavior change to IPC protocol, config schema, or queue/daemon control flow except where needed for safe audio processing.

## Part 1 — ASM interop layer

Files:
- `build.rs` — compile `asm/*.S` with `cc`/`as` for `aarch64`, emit `cargo:rerun-if-changed`.
- `asm/` — AArch64 assembly sources.
- `src/dsp/mod.rs` — safe Rust wrappers and fallback.
- `src/dsp/ffi.rs` (or inline in mod) — `extern "C"` declarations.

Spec:
- Expose a small C ABI (`#[repr(C)]`, primitive args only, no Rust types across FFI).
- All ASM functions are pure over buffers or write to caller-provided output.
- Rust wrappers validate lengths/pointers before calling ASM.
- Fallback Rust implementations exist for non-aarch64 targets and for tests/portability.

Public API (Rust):
- `dsp::audio::*` sample kernels.
- `dsp::color::*` color/pixel kernels.
- `dsp::palette::palette_hex(bytes) -> (String,String,String)` local replacement.

## Part 2 — Audio DSP kernels (ASM)

File: `asm/audio_dsp.S`

Kernels (AArch64, NEON where useful):
- `gtmd_apply_gain_f32(buf, len, gain)` — multiply interleaved f32 samples in place.
- `gtmd_soft_clip_f32(buf, len)` — soft-clip samples in place to prevent hard digital clipping. Uses a fast cubic soft limiter: for |x| <= t keep linear, else smooth saturating curve to +/-1.0.
- `gtmd_mix_f32(dst, src, len)` — dst[i] += src[i].
- `gtmd_mix_scaled_f32(dst, src, len, gain)` — dst[i] += src[i]*gain.
- `gtmd_downmix_stereo_f32(src, frames, dst)` — average L/R to mono.
- `gtmd_apply_fade_f32(buf, frames, channels, start_gain, end_gain)` — linear ramp in place.
- `gtmd_peak_f32(buf, len) -> f32` — max absolute sample.

Clipping fix:
- Add `SoftClipSource<S>` (Rust, wrapping a `rodio::Source<Item=f32>`) that applies `gtmd_soft_clip_f32` per chunk.
- Wire `SoftClipSource` in daemon load paths for decoded/stream sources before passing to mixer (`load_active_decoded`, `load_active_stream`, standby decoded equivalents). This prevents hard clipping from hot sources/provider streams before they hit mixer EQ clamps.
- Keep volume scaling logic unchanged.

## Part 3 — Palette / color extraction (ASM)

File: `asm/color_dsp.S`

Kernels:
- `gtmd_rgba_to_rgb_filter(input_rgba, pixel_count, out_rgb, min_alpha) -> u32` — copies opaque pixels to packed RGB, returns output pixel count.
- `gtmd_rgb_to_hsv(r,g,b, out_hsv)` — scalar HSV conversion (called from Rust loop) or batch variant.
- `gtmd_hsv_to_rgb(h,s,v, out_rgb)` — scalar conversion.
- `gtmd_hue_distance(a,b) -> f32` — circular hue distance degrees.
- `gtmd_luminance(r,g,b) -> f32`.

Rust module: `src/palette.rs`
- Decode image with `image` crate (existing dependency), downscale to 64x64 (existing behavior).
- Use ASM filter to pack opaque RGB pixels.
- Compute a simple dominant/quantized palette (binning/median-cut-lite in Rust) over ASM-prepared pixels, then pick secondary/tertiary using ASM hsv/hue_distance/luminance helpers.
- Expose `palette_hex(bytes) -> (String,String,String)` matching current behavior.
- Expose `extract_palette(bytes) -> Option<ReactivePalette>` for local use.

Daemon integration:
- `src/daemon/mod.rs` switches `palette_hex` import to `crate::palette::palette_hex` / local extraction.
- `src/daemon/cover.rs` remains unchanged except no dependency on gtm-core palette extraction.

## Part 4 — Daemon restructure / integration

Files:
- `src/lib.rs` — add `pub mod dsp; pub mod palette;`
- `src/daemon/mod.rs` — use local palette extraction; wrap decoded/stream sources with soft-clip.
- `src/main.rs` unchanged.
- `Cargo.toml` — add `build = "build.rs"` and `cc` build-dependency (or `cc` crate) / no new runtime deps.
- `build.rs` — compile ASM.

Integration points:
- `play_local_file` / local decoded load: wrap decoded source with `SoftClipSource`.
- `play_spotify_uri` / provider stream load: wrap source with `SoftClipSource` before `load_active_stream`.
- Any `load_active_decoded`/`load_standby_decoded` path in daemon gets wrapped.
- Palette extraction: `emit_palette` uses `crate::palette::palette_hex`.

## Part 5 — Validation

- `cargo check` / `cargo test` (at least unit tests for dsp/palette).
- Add unit tests for ASM wrappers (gain, soft-clip, downmix, hue distance, rgb/hsv round trip, palette extraction on synthetic image).
- Confirm fallback compiles conceptually by isolating asm behind cfg.

## Risks / notes

- AArch64-only ASM means cross-target builds need fallback; build.rs gates by target arch.
- Soft-clipping before mixer EQ cannot remove all clipping from EQ boosts inside gtm-core, but it removes source/provider hot-sample clipping and reduces peak level into the mixer.
- Palette result may differ slightly from color-thief median-cut but preserves contract (three hex colors, empty on failure).
