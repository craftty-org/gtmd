/// Apply gain to interleaved f32 samples in place.
pub fn apply_gain_f32(buf: &mut [f32], gain: f32) {
    if buf.is_empty() {
        return;
    }
    #[cfg(gtmd_asm_native)]
    unsafe {
        super::gtmd_apply_gain_f32(buf.as_mut_ptr(), buf.len(), gain);
    }
    #[cfg(not(gtmd_asm_native))]
    {
        for s in buf.iter_mut() {
            *s *= gain;
        }
    }
}

/// Soft-clip interleaved f32 samples in place.
/// Prevents hard digital clipping while preserving loudness shape.
pub fn soft_clip_f32(buf: &mut [f32]) {
    if buf.is_empty() {
        return;
    }
    #[cfg(gtmd_asm_native)]
    unsafe {
        super::gtmd_soft_clip_f32(buf.as_mut_ptr(), buf.len());
    }
    #[cfg(not(gtmd_asm_native))]
    {
        for s in buf.iter_mut() {
            *s = soft_clip_scalar(*s);
        }
    }
}

#[cfg(not(gtmd_asm_native))]
#[inline(always)]
fn soft_clip_scalar(x: f32) -> f32 {
    // Cubic soft clip: linear inside [-0.75, 0.75], smooth saturation to +-1.
    let a = x.abs();
    if a <= 0.75 {
        x
    } else if a >= 1.5 {
        x.signum()
    } else {
        let t = a - 0.75; // 0..0.75
        let y = 0.75 + t - (t * t) / 3.0; // smooth to ~1.0
        x.signum() * y.min(1.0)
    }
}

/// Peak absolute value.
pub fn peak_f32(buf: &[f32]) -> f32 {
    if buf.is_empty() {
        return 0.0;
    }
    #[cfg(gtmd_asm_native)]
    unsafe {
        super::gtmd_peak_f32(buf.as_ptr(), buf.len())
    }
    #[cfg(not(gtmd_asm_native))]
    {
        let mut p = 0.0f32;
        for &s in buf {
            let a = s.abs();
            if a > p {
                p = a;
            }
        }
        p
    }
}

/// A rodio Source wrapper that soft-clips samples to prevent playback clipping.
/// This is applied in the daemon before handing sources to the mixer.
pub struct SoftClipSource {
    inner: Box<dyn rodio::Source<Item = f32> + Send>,
    buf: Vec<f32>,
    pos: usize,
    channels: std::num::NonZeroU16,
    sample_rate: std::num::NonZeroU32,
    total: Option<std::time::Duration>,
}

impl SoftClipSource {
    pub fn new(inner: Box<dyn rodio::Source<Item = f32> + Send>) -> Self {
        let channels = inner.channels();
        let sample_rate = inner.sample_rate();
        let total = inner.total_duration();
        Self {
            inner,
            buf: Vec::new(),
            pos: 0,
            channels,
            sample_rate,
            total,
        }
    }

    fn refill(&mut self) {
        self.buf.clear();
        self.pos = 0;
        // Process in small chunks to keep latency low but still benefit from ASM.
        const CHUNK: usize = 1024;
        self.buf.reserve(CHUNK);
        for _ in 0..CHUNK {
            match self.inner.next() {
                Some(s) => self.buf.push(s),
                None => break,
            }
        }
        if !self.buf.is_empty() {
            // Pre-gain headroom: reduce very hot sources slightly before soft clip.
            // This keeps dynamics but avoids saturating the limiter constantly.
            let peak = peak_f32(&self.buf);
            if peak > 0.98 {
                apply_gain_f32(&mut self.buf, 0.98 / peak);
            }
            soft_clip_f32(&mut self.buf);
        }
    }
}

impl Iterator for SoftClipSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pos >= self.buf.len() {
            self.refill();
            if self.buf.is_empty() {
                return None;
            }
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        Some(v)
    }
}

impl rodio::Source for SoftClipSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> std::num::NonZeroU16 {
        self.channels
    }

    fn sample_rate(&self) -> std::num::NonZeroU32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        self.total
    }
}

/// Wrap a boxed source with ASM-backed soft clipping.
pub fn soft_clip_boxed(
    source: Box<dyn rodio::Source<Item = f32> + Send>,
) -> Box<dyn rodio::Source<Item = f32> + Send> {
    Box::new(SoftClipSource::new(source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_clip_limits_range() {
        let mut buf = vec![-2.0, -1.2, -0.5, 0.0, 0.5, 1.2, 2.0];
        soft_clip_f32(&mut buf);
        assert!(buf.iter().all(|s| s.abs() <= 1.0));
        assert_eq!(buf[3], 0.0);
        assert!(buf[4] > 0.0 && buf[4] < 0.8);
        assert!(buf[2] < 0.0 && buf[2] > -0.8);
    }

    #[test]
    fn gain_and_peak_work() {
        let mut buf = vec![0.25, -0.5, 1.0];
        assert!((peak_f32(&buf) - 1.0).abs() < 1e-6);
        apply_gain_f32(&mut buf, 0.5);
        assert!((buf[2] - 0.5).abs() < 1e-6);
    }
}
