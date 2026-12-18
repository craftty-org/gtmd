pub mod audio;
pub mod color;

#[cfg(gtmd_asm_native)]
mod ffi {
    unsafe extern "C" {
        pub fn gtmd_apply_gain_f32(buf: *mut f32, len: usize, gain: f32);
        pub fn gtmd_soft_clip_f32(buf: *mut f32, len: usize);
        pub fn gtmd_peak_f32(buf: *const f32, len: usize) -> f32;
        pub fn gtmd_mix_scaled_f32(dst: *mut f32, src: *const f32, len: usize, gain: f32);
        pub fn gtmd_downmix_stereo_f32(src: *const f32, frames: usize, dst: *mut f32);
        pub fn gtmd_apply_fade_f32(
            buf: *mut f32,
            frames: usize,
            channels: usize,
            gain: f32,
            step: f32,
        );

        pub fn gtmd_rgba_to_rgb_filter(
            input_rgba: *const u8,
            pixel_count: usize,
            out_rgb: *mut u8,
            min_alpha: u8,
        ) -> usize;
        pub fn gtmd_rgb_to_hsv(r: f32, g: f32, b: f32, out: *mut f32);
        pub fn gtmd_hsv_to_rgb(h: f32, s: f32, v: f32, out: *mut u8);
        pub fn gtmd_hue_distance(a: f32, b: f32) -> f32;
        pub fn gtmd_rgb_bucket_avg(rgb: *const u8, count: usize, out: *mut u8);
        pub fn gtmd_rgb_channel_range(
            rgb: *const u8,
            count: usize,
            out_min: *mut u8,
            out_max: *mut u8,
        );
        pub fn gtmd_color_dist2_u8(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> u32;
    }
}

#[cfg(gtmd_asm_native)]
pub(crate) use ffi::*;
