// fft/sub_for_complex.rs
//
// `std::ops::Sub` for `Complex`.

use super::Complex;

impl std::ops::Sub for Complex {
    type Output = Complex;
    #[inline]
    fn sub(self, rhs: Complex) -> Complex {
        Complex::new(self.real - rhs.real, self.imag - rhs.imag)
    }
}
