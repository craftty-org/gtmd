use crate::dsp::color::{hsv_to_rgb, hue_distance, rgb_to_hsv, rgba_to_rgb_filter};

/// Colors extracted from cover art (local ASM-backed implementation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReactivePalette {
    pub primary: [u8; 3],
    pub secondary: [u8; 3],
    pub tertiary: [u8; 3],
}

pub fn to_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn from_hex(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let mut out = [0u8; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

pub fn palette_hex(bytes: &[u8]) -> (String, String, String) {
    match extract_palette(bytes) {
        Some(p) => (to_hex(p.primary), to_hex(p.secondary), to_hex(p.tertiary)),
        None => (String::new(), String::new(), String::new()),
    }
}

pub fn extract_palette(bytes: &[u8]) -> Option<ReactivePalette> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = img.resize(64, 64, image::imageops::FilterType::Triangle);
    let rgba = small.to_rgba8();
    let mut rgb_buf = vec![0u8; (rgba.width() as usize) * (rgba.height() as usize) * 3];
    let n = rgba_to_rgb_filter(rgba.as_raw(), &mut rgb_buf, 32);
    if n == 0 {
        return None;
    }
    let pixels = &rgb_buf[..n * 3];
    let palette = quantize(pixels, 8);
    if palette.is_empty() {
        return None;
    }

    // Ensure dominant-first ordering (quantize already does, but keep stable).
    let primary = palette[0];
    let primary_hsv = rgb_to_hsv(primary[0], primary[1], primary[2]);

    let mut secondary = None;
    let mut tertiary = None;
    let mut best_score = -1.0f32;
    for c in palette.iter().skip(1) {
        let hsv = rgb_to_hsv(c[0], c[1], c[2]);
        let gap = hue_distance(primary_hsv[0], hsv[0]);
        // score rewards hue separation and chroma; population order is tie-breaker
        let score = gap + 2.0 * hsv[1];
        if score > best_score && hsv[1] > 0.12 {
            best_score = score;
            tertiary = secondary.take();
            secondary = Some(*c);
        } else if tertiary.is_none() {
            tertiary = Some(*c);
        }
    }

    let fallback = |c: [u8; 3]| {
        let [h, s, v] = rgb_to_hsv(c[0], c[1], c[2]);
        let nh = (h + 120.0) % 360.0;
        let shifted = hsv_to_rgb(nh, s.max(0.25), (v * 1.15).min(1.0));
        [
            ((c[0] as f32 + shifted[0] as f32) / 2.0) as u8,
            ((c[1] as f32 + shifted[1] as f32) / 2.0) as u8,
            ((c[2] as f32 + shifted[2] as f32) / 2.0) as u8,
        ]
    };

    let secondary = secondary.unwrap_or_else(|| fallback(primary));
    let tertiary = tertiary.unwrap_or_else(|| fallback(secondary));

    Some(ReactivePalette { primary, secondary, tertiary })
}

/// Simple median-cut quantization over packed RGB pixels.
/// Returns colors sorted by population (dominant first).
fn quantize(pixels: &[u8], max_colors: usize) -> Vec<[u8; 3]> {
    if pixels.len() < 3 || max_colors == 0 {
        return Vec::new();
    }
    let mut buckets: Vec<Vec<[u8; 3]>> = vec![{
        let mut v = Vec::with_capacity(pixels.len() / 3);
        for i in (0..pixels.len()).step_by(3) {
            v.push([pixels[i], pixels[i + 1], pixels[i + 2]]);
        }
        v
    }];

    while buckets.len() < max_colors {
        // pick bucket with largest range * population
        let mut best = None;
        let mut best_score = 0u32;
        for (i, b) in buckets.iter().enumerate() {
            if b.len() < 2 {
                continue;
            }
            let (range, _) = channel_range(b);
            let score = range as u32 * b.len() as u32;
            if score > best_score {
                best_score = score;
                best = Some(i);
            }
        }
        let Some(idx) = best else { break };
        let mut bucket = buckets.swap_remove(idx);
        let (_, ch) = channel_range(&bucket);
        bucket.sort_by_key(|p| p[ch]);
        let mid = bucket.len() / 2;
        let right = bucket.split_off(mid);
        buckets.push(bucket);
        buckets.push(right);
    }

    let mut out: Vec<([u8; 3], usize)> = buckets
        .into_iter()
        .filter(|b| !b.is_empty())
        .map(|b| (avg_color(&b), b.len()))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    // Avoid near-duplicate colors.
    let mut deduped: Vec<([u8; 3], usize)> = Vec::new();
    for (c, n) in out {
        if deduped.iter().any(|(e, _)| color_dist2(*e, c) < 20 * 20) {
            continue;
        }
        deduped.push((c, n));
    }
    deduped.into_iter().map(|(c, _)| c).collect()
}

fn avg_color(bucket: &[[u8; 3]]) -> [u8; 3] {
    let mut r = 0u64;
    let mut g = 0u64;
    let mut b = 0u64;
    for p in bucket {
        r += p[0] as u64;
        g += p[1] as u64;
        b += p[2] as u64;
    }
    let n = bucket.len() as u64;
    [(r / n) as u8, (g / n) as u8, (b / n) as u8]
}

fn channel_range(bucket: &[[u8; 3]]) -> (u8, usize) {
    let mut min = [255u8; 3];
    let mut max = [0u8; 3];
    for p in bucket {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    let mut best_ch = 0;
    let mut best_range = 0u8;
    for i in 0..3 {
        let r = max[i].saturating_sub(min[i]);
        if r > best_range {
            best_range = r;
            best_ch = i;
        }
    }
    (best_range, best_ch)
}

fn color_dist2(a: [u8; 3], b: [u8; 3]) -> i32 {
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    dr * dr + dg * dg + db * db
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let c = [0x12, 0xAB, 0xEF];
        assert_eq!(from_hex(&to_hex(c)), Some(c));
    }

    #[test]
    fn quantize_basic() {
        // mostly red image
        let mut px = Vec::new();
        for _ in 0..100 { px.extend_from_slice(&[200, 20, 20]); }
        for _ in 0..20 { px.extend_from_slice(&[20, 20, 200]); }
        let pal = quantize(&px, 4);
        assert!(!pal.is_empty());
        assert!(pal[0][0] > pal[0][2]);
    }
}
