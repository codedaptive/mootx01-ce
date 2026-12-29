// fft/complex_impl.rs
//
// Inherent impl of `Complex`.

use super::Complex;

impl Complex {
    pub const ZERO: Complex = Complex { real: 0.0, imag: 0.0 };

    #[inline]
    pub const fn new(real: f64, imag: f64) -> Self {
        Self { real, imag }
    }

    /// Magnitude `sqrt(re² + im²)`. Used for spectrum magnitude
    /// extraction per cookbook § 8.10.
    #[inline]
    pub fn magnitude(&self) -> f64 {
        (self.real * self.real + self.imag * self.imag).sqrt()
    }

    /// Squared magnitude, avoiding the sqrt. Useful when only
    /// relative ordering matters (e.g., argmax).
    #[inline]
    pub fn magnitude_squared(&self) -> f64 {
        self.real * self.real + self.imag * self.imag
    }
}
