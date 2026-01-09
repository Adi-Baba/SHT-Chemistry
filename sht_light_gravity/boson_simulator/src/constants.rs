pub const HBAR: f64 = 1.0545718e-34;
pub const C: f64 = 299792458.0;
pub const G: f64 = 6.67430e-11;

/// The Zeta function implementation (Simple approximation for real s)
pub fn zeta(s: f64) -> f64 {
    if s <= 1.0 { return f64::INFINITY; }
    // N-term series sum
    let mut sum = 0.0;
    for n in 1..100_000 {
        sum += 1.0 / (n as f64).powf(s);
    }
    sum
}
