// fft/complex.rs
//
// `Complex`.

// ========================================================
// Complex number type
// ========================================================

/// IEEE-754 f64 complex number. Real and imaginary parts are
/// independent f64. Output is bit-identical on the same f64-arithmetic inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub real: f64,
    pub imag: f64,
}
