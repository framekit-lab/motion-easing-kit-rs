# motion-easing-kit

Zero-dependency Rust library for deterministic 2D motion graphics timing, cubic-bezier easing, damped spring sampling, frame/timecode conversion, and bar-chart-race rank interpolation.

## Features

- **Cubic-bezier solver**: Newton-Raphson + bisection fallback for CSS/AE-style `(x1, y1, x2, y2)` curves.
- **Standard easings**: `ease_in_out_cubic`, `ease_out_expo`, `ease_out_back`, and `damped_spring`.
- **Frame & timecode utilities**: exact `frame_to_seconds`, `seconds_to_frame`, and `format_timecode` (`HH:MM:SS:FF`).
- **Keyframe & rank interpolation**: deterministic keyframe sampling and smooth slot interpolation for animated ranking charts.

## Usage

```rust
use motion_easing_kit::{CubicBezier, format_timecode, lerp_clamped};

let ease_out = CubicBezier::new(0.22, 1.0, 0.36, 1.0);
let progress = ease_out.sample(0.5);
assert!(progress > 0.7 && progress < 1.0);

assert_eq!(format_timecode(90, 30), "00:00:03:00");
assert!((lerp_clamped(10.0, 30.0, 0.25) - 15.0).abs() < 1e-9);
```

## Online References

- Browser-based 2D motion graphics and MP4 export: [MotionClip AI](https://motionclipai.com/)
- Animated ranking chart reference: [Bar Chart Race Maker](https://motionclipai.com/bar-chart-race)

## License

MIT License — see [LICENSE](LICENSE).
