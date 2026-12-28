//! Icon of the program: three sheets that unfold, a plus on the first one.
//! Standard library only: `build.rs` uses this file too.

/// Pixels in RGBA order, alpha not premultiplied, top row first.
pub fn rgba(size: u32) -> Vec<u8> {
    /// Points taken per pixel, on each axis.
    const FINE: u32 = 4;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Premultiplied sum: a transparent point must not darken the edge.
            let mut sum = [0u32; 4];
            for i in 0..FINE * FINE {
                let at = |pixel: u32, step: u32| {
                    (pixel as f32 + (step as f32 + 0.5) / FINE as f32) / size as f32 * 64.0
                };
                let [r, g, b, a] = color(at(x, i % FINE), at(y, i / FINE));
                for (total, part) in sum.iter_mut().zip([r, g, b]) {
                    *total += part as u32 * a as u32;
                }
                sum[3] += a as u32;
            }
            let alpha = sum[3];
            for total in &sum[..3] {
                out.push(total.checked_div(alpha).unwrap_or(0) as u8);
            }
            out.push((alpha / (FINE * FINE)) as u8);
        }
    }
    out
}

/// Colour at a point of a square of side 64.
fn color(x: f32, y: f32) -> [u8; 4] {
    const SIDE: f32 = 42.0;
    const EDGE: f32 = 2.5;
    // Front to back.
    let sheets = [
        (2.0, [0x1b, 0x64, 0xbe, 0xff]),
        (11.0, [0x51, 0x9c, 0xed, 0xff]),
        (20.0, [0x9d, 0xc8, 0xf7, 0xff]),
    ];
    for (at, fill) in sheets {
        let (dx, dy) = (x - at, y - at);
        if !inside(dx, dy, SIDE, 8.0) {
            continue;
        }
        let edge = !inside(dx - EDGE, dy - EDGE, SIDE - 2.0 * EDGE, 6.0);
        let (cx, cy) = ((dx - SIDE / 2.0).abs(), (dy - SIDE / 2.0).abs());
        let plus = at == 2.0 && cx.max(cy) < 10.5 && cx.min(cy) < 2.0;
        return if edge || plus { [0xff; 4] } else { fill };
    }
    [0; 4]
}

/// Square with round corners, its top left corner at the origin.
fn inside(x: f32, y: f32, side: f32, radius: f32) -> bool {
    let out = |v: f32| (radius - v).max(v - (side - radius)).max(0.0);
    (0.0..side).contains(&x) && (0.0..side).contains(&y) && out(x).hypot(out(y)) <= radius
}
