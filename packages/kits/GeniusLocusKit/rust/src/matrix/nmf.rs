// matrix/nmf.rs — GLK matrix-tier NMF, delegates to canonical substrate primitive.
//
// Cookbook §6.9 / substrate-mathematics §8. Delegates to
// `substrate_ml::nmf::NMFAlternatingLeastSquares` (f32, RMS error). The
// substrate owns the algorithm; GLK owns the estate-tier wiring.
//
// Input: flat row-major f64 matrix. Callers such as NeuronKit label
// co-occurrence build the matrix in f64. Conversion to f32 happens here
// before delegation.
//
// Output: `MatrixNMFFactorization` with f32 factors and RMS reconstruction
// error. Callers that inspect numeric values observe f32-precision results.
//
// The parked f64/Frobenius² algorithm is preserved in the substrate as
// `substrate_ml::nmf_double_frobenius_squared::NMFDoubleFrobeniusSquared`
// (NOT for production; see SUBSTRATEML_SPEC.md § 5.4b).

mod matrix_nmf;
mod matrix_nmf_factorization;

pub use matrix_nmf::MatrixNMF;
pub use matrix_nmf_factorization::MatrixNMFFactorization;
