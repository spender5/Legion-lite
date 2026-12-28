//! Small pure-math helpers for the dashboard drawing code (kept out of the GUI
//! crate so they can be unit-tested without a window).

/// Points of a pointy-top hexagon outline, walked clockwise (on screen) from the
/// bottom vertex, covering `frac` (0.0..=1.0) of the full perimeter.
/// `frac = 1.0` returns 7 points (closed loop); `frac = 0.0` returns just the start.
pub fn hex_path(cx: f32, cy: f32, r: f32, frac: f32) -> Vec<(f32, f32)> {
    let frac = frac.clamp(0.0, 1.0);
    let vertex = |i: usize| {
        let a = (-90.0_f32 + 60.0 * (i % 6) as f32).to_radians();
        (cx + r * a.cos(), cy + r * a.sin())
    };
    let mut out = vec![vertex(3)];
    let mut left = frac * 6.0; // measured in hexagon sides
    for side in 0..6 {
        let a = vertex(3 + side);
        let b = vertex(3 + side + 1);
        if left >= 1.0 {
            out.push(b);
            left -= 1.0;
        } else {
            if left > 1e-6 {
                out.push((a.0 + (b.0 - a.0) * left, a.1 + (b.1 - a.1) * left));
            }
            break;
        }
    }
    out
}
