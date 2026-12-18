/// Filter RGBA pixels to packed RGB, dropping transparent pixels.
/// Returns number of RGB pixels written.
pub fn rgba_to_rgb_filter(input_rgba: &[u8], out_rgb: &mut [u8], min_alpha: u8) -> usize {
    let pixels = input_rgba.len() / 4;
    if pixels == 0 {
        return 0;
    }
    #[cfg(gtmd_asm_native)]
    unsafe {
        return super::gtmd_rgba_to_rgb_filter(
            input_rgba.as_ptr(),
            pixels,
            out_rgb.as_mut_ptr(),
            min_alpha,
        );
    }
    #[cfg(not(gtmd_asm_native))]
    {
        let mut n = 0usize;
        for i in 0..pixels {
            let off = i * 4;
            if input_rgba[off + 3] > min_alpha {
                let o = n * 3;
                out_rgb[o] = input_rgba[off];
                out_rgb[o + 1] = input_rgba[off + 1];
                out_rgb[o + 2] = input_rgba[off + 2];
                n += 1;
            }
        }
        n
    }
}

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> [f32; 3] {
    #[cfg(gtmd_asm_native)]
    unsafe {
        let mut out = [0.0f32; 3];
        super::gtmd_rgb_to_hsv(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, out.as_mut_ptr());
        // asm returns h in degrees 0..360, s,v 0..1
        return out;
    }
    #[cfg(not(gtmd_asm_native))]
    {
        rgb_to_hsv_fallback(r, g, b)
    }
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    #[cfg(gtmd_asm_native)]
    unsafe {
        let mut out = [0u8; 3];
        super::gtmd_hsv_to_rgb(h, s, v, out.as_mut_ptr());
        return out;
    }
    #[cfg(not(gtmd_asm_native))]
    {
        hsv_to_rgb_fallback(h, s, v)
    }
}

pub fn hue_distance(a: f32, b: f32) -> f32 {
    #[cfg(gtmd_asm_native)]
    unsafe {
        return super::gtmd_hue_distance(a, b);
    }
    #[cfg(not(gtmd_asm_native))]
    {
        let d = (a - b).abs() % 360.0;
        if d > 180.0 { 360.0 - d } else { d }
    }
}


#[cfg(not(gtmd_asm_native))]
fn rgb_to_hsv_fallback(r: u8, g: u8, b: u8) -> [f32; 3] {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= 0.0 {
        0.0
    } else if (max - r).abs() < f32::EPSILON {
        ((g - b) / d).rem_euclid(6.0)
    } else if (max - g).abs() < f32::EPSILON {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } * 60.0;
    let s = if max <= 0.0 { 0.0 } else { d / max };
    [h, s, max]
}

#[cfg(not(gtmd_asm_native))]
fn hsv_to_rgb_fallback(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h.rem_euclid(360.0)) as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).clamp(0.0, 255.0) as u8,
    ]
}
