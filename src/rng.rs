//! A tiny random number generator.
//!
//! The screensaver needs millions of cheap random numbers and no
//! cryptographic strength at all, so rather than pull in the `rand` crate it
//! uses xorshift64*, a well-known generator that is three shifts and a
//! multiply. Quality is far beyond what scattering lights needs.

pub struct Rng(u64);

impl Rng {
    /// Create a generator. Any seed works except zero, which xorshift can
    /// never leave, so zero is swapped for an arbitrary constant.
    pub fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    /// A seed that differs on every launch, and for every monitor (`salt`).
    pub fn seed_from_clock(salt: u64) -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        nanos ^ salt.wrapping_mul(0xA24B_AED4_963E_E407)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform float in [0, 1).
    pub fn unit(&mut self) -> f32 {
        // The top 24 bits are the best-mixed, and 24 bits is exactly what an
        // f32 can hold without rounding.
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform integer in [lo, hi). Returns `lo` if the range is empty.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u64() % (hi - lo) as u64) as i32
    }

    /// Uniform float in [lo, hi).
    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.unit() * (hi - lo)
    }
}
