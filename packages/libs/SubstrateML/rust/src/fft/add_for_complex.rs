// fft/add_for_complex.rs
//
// `std::ops::Add` for `Complex`.

use super::Complex;

impl std::ops::Add for Complex {
    type Output = Complex;
    #[inline]
    fn add(self, rhs: Complex) -> Complex {
        Complex::new(self.real + rhs.real, self.imag + rhs.imag)
    }
}
