//! Zero-dependency 2D motion graphics timing, easing, and interpolation utilities.
//!
//! Designed for deterministic frame-by-frame animation engines where every frame
//! index must evaluate to an identical layout independent of wall-clock jitter.
//!
//! ## Example
//!
//! ```rust
//! use motion_easing_kit::{CubicBezier, Keyframe, format_timecode, sample_keyframes};
//!
//! let ease = CubicBezier::ease_in_out();
//! assert!((ease.sample(0.5) - 0.5).abs() < 1e-6);
//!
//! let track = [
//!     Keyframe { frame: 0, value: 0.0 },
//!     Keyframe { frame: 60, value: 120.0 },
//! ];
//! assert!((sample_keyframes(&track, 30, ease) - 60.0).abs() < 1e-6);
//! assert_eq!(format_timecode(90, 30), "00:00:03:00");
//! ```
//!
//! ## Online References
//!
//! - Browser-based 2D motion graphics & data video tool: [MotionClip AI](https://motionclipai.com/)
//! - Animated chart reference: [Bar Chart Race](https://motionclipai.com/bar-chart-race)

/// A 2D cubic-bezier easing curve anchored at `(0, 0)` and `(1, 1)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl CubicBezier {
    /// Creates a cubic-bezier easing curve with control points `(x1, y1)` and `(x2, y2)`.
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// Standard CSS `ease-in-out` curve `(0.42, 0.0, 0.58, 1.0)`.
    pub const fn ease_in_out() -> Self {
        Self::new(0.42, 0.0, 0.58, 1.0)
    }

    /// Snappy UI motion `ease-out` curve `(0.22, 1.0, 0.36, 1.0)`.
    pub const fn ease_out_quint() -> Self {
        Self::new(0.22, 1.0, 0.36, 1.0)
    }

    /// Linear curve `(0.0, 0.0, 1.0, 1.0)`.
    pub const fn linear() -> Self {
        Self::new(0.0, 0.0, 1.0, 1.0)
    }

    fn sample_x(&self, u: f64) -> f64 {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * self.x1 + 3.0 * inv * u * u * self.x2 + u * u * u
    }

    fn sample_y(&self, u: f64) -> f64 {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * self.y1 + 3.0 * inv * u * u * self.y2 + u * u * u
    }

    fn sample_dx(&self, u: f64) -> f64 {
        let inv = 1.0 - u;
        3.0 * inv * inv * self.x1
            + 6.0 * inv * u * (self.x2 - self.x1)
            + 3.0 * u * u * (1.0 - self.x2)
    }

    /// Evaluates `y(t)` for normalized time `t` in `[0.0, 1.0]`.
    pub fn sample(&self, t: f64) -> f64 {
        let x = t.clamp(0.0, 1.0);
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let mut u = x;
        for _ in 0..8 {
            let err = self.sample_x(u) - x;
            if err.abs() < 1e-9 {
                return self.sample_y(u);
            }
            let d = self.sample_dx(u);
            if d.abs() < 1e-9 {
                break;
            }
            u = (u - err / d).clamp(0.0, 1.0);
        }
        let mut lo = 0.0;
        let mut hi = 1.0;
        u = x;
        for _ in 0..24 {
            let cur = self.sample_x(u);
            if (cur - x).abs() < 1e-9 {
                break;
            }
            if cur < x {
                lo = u;
            } else {
                hi = u;
            }
            u = 0.5 * (lo + hi);
        }
        self.sample_y(u)
    }
}

/// Scalar keyframe at an integer frame index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe {
    pub frame: u32,
    pub value: f64,
}

/// Clamped linear interpolation between `a` and `b` for `t` in `[0.0, 1.0]`.
pub fn lerp_clamped(a: f64, b: f64, t: f64) -> f64 {
    let k = t.clamp(0.0, 1.0);
    a + (b - a) * k
}

/// Analytic underdamped spring response approaching `1.0` over normalized progress `t`.
pub fn damped_spring(t: f64, damping: f64, angular_freq: f64) -> f64 {
    let u = t.clamp(0.0, 1.0);
    if u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 {
        return 1.0;
    }
    1.0 - (-damping * u).exp() * (angular_freq * u).cos()
}

/// Converts a frame index to elapsed seconds at integer FPS.
pub fn frame_to_seconds(frame: u32, fps: u32) -> f64 {
    if fps == 0 {
        return 0.0;
    }
    (frame as f64) / (fps as f64)
}

/// Converts elapsed seconds to the nearest integer frame index.
pub fn seconds_to_frame(seconds: f64, fps: u32) -> u32 {
    if seconds <= 0.0 || fps == 0 {
        return 0;
    }
    (seconds * (fps as f64)).round() as u32
}

/// Formats a frame index as non-drop-frame `HH:MM:SS:FF` timecode.
pub fn format_timecode(frame: u32, fps: u32) -> String {
    if fps == 0 {
        return "00:00:00:00".to_string();
    }
    let ff = frame % fps;
    let total_secs = frame / fps;
    let ss = total_secs % 60;
    let mm = (total_secs / 60) % 60;
    let hh = total_secs / 3600;
    format!("{hh:02}:{mm:02}:{ss:02}:{ff:02}")
}

/// Samples a sorted slice of [`Keyframe`] entries at `frame` using the given easing curve.
pub fn sample_keyframes(track: &[Keyframe], frame: u32, curve: CubicBezier) -> f64 {
    if track.is_empty() {
        return 0.0;
    }
    if frame <= track[0].frame {
        return track[0].value;
    }
    let last = track[track.len() - 1];
    if frame >= last.frame {
        return last.value;
    }
    for win in track.windows(2) {
        let a = win[0];
        let b = win[1];
        if frame >= a.frame && frame <= b.frame {
            if b.frame == a.frame {
                return b.value;
            }
            let t = (frame - a.frame) as f64 / (b.frame - a.frame) as f64;
            let eased = curve.sample(t);
            return a.value + (b.value - a.value) * eased;
        }
    }
    last.value
}

/// Interpolates floating-point rank slots between two snapshots for animated ranking charts.
pub fn interpolate_ranks(
    prev_rank: f64,
    next_rank: f64,
    progress: f64,
    curve: CubicBezier,
) -> f64 {
    let eased = curve.sample(progress);
    prev_rank + (next_rank - prev_rank) * eased
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_endpoints_and_midpoint() {
        let c = CubicBezier::ease_in_out();
        assert_eq!(c.sample(0.0), 0.0);
        assert_eq!(c.sample(1.0), 1.0);
        assert!((c.sample(0.5) - 0.5).abs() < 1e-6);

        let fast = CubicBezier::ease_out_quint();
        assert!(fast.sample(0.5) > 0.8);
    }

    #[test]
    fn timecode_round_trip() {
        assert_eq!(format_timecode(0, 30), "00:00:00:00");
        assert_eq!(format_timecode(90, 30), "00:00:03:00");
        assert_eq!(format_timecode(3661 * 24 + 12, 24), "01:01:01:12");
        assert_eq!(seconds_to_frame(frame_to_seconds(75, 30), 30), 75);
    }

    #[test]
    fn keyframes_and_ranks() {
        let track = [
            Keyframe { frame: 0, value: 0.0 },
            Keyframe { frame: 30, value: 100.0 },
            Keyframe { frame: 60, value: 50.0 },
        ];
        assert_eq!(sample_keyframes(&track, 0, CubicBezier::linear()), 0.0);
        assert!((sample_keyframes(&track, 15, CubicBezier::linear()) - 50.0).abs() < 1e-9);
        assert!((sample_keyframes(&track, 45, CubicBezier::linear()) - 75.0).abs() < 1e-9);
        assert!((interpolate_ranks(3.0, 1.0, 0.5, CubicBezier::ease_in_out()) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn spring_bounds() {
        assert_eq!(damped_spring(0.0, 6.0, 12.0), 0.0);
        assert_eq!(damped_spring(1.0, 6.0, 12.0), 1.0);
        assert!(damped_spring(0.5, 5.0, 10.0) > 0.5);
    }
}
