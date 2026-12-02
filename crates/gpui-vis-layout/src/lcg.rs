//! After d3-random's `lcg.js`.

/// d3's linear congruential generator, which makes a layout repeatable.
pub(crate) struct Lcg(u64);

impl Lcg {
    const MULTIPLIER: u64 = 1_664_525;
    const INCREMENT: u64 = 1_013_904_223;
    const MODULUS: u64 = 1 << 32;

    pub(crate) fn new(seed: u32) -> Self {
        Self(u64::from(seed))
    }

    /// Returns the next number in `0.0..1.0`.
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = (Self::MULTIPLIER * self.0 + Self::INCREMENT) % Self::MODULUS;
        self.0 as f64 / Self::MODULUS as f64
    }

    pub(crate) fn shuffle<T>(&mut self, items: &mut [T]) {
        let mut left = items.len();
        while left > 0 {
            let pick = (self.next() * left as f64) as usize;
            left -= 1;
            items.swap(left, pick);
        }
    }
}
