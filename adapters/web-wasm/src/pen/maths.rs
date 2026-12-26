pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn mix(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

/// Eases a 0 to 1 value in and out.
pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The share of the way to move this frame when closing in at `rate` per second.
pub fn approach(rate: f64, dt: f64) -> f64 {
    1.0 - (-rate * dt).exp()
}

pub fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn rnd(a: f64, b: f64) -> f64 {
    a + js_sys::Math::random() * (b - a)
}

pub fn pick(len: usize) -> usize {
    ((js_sys::Math::random() * len as f64) as usize).min(len.saturating_sub(1))
}
