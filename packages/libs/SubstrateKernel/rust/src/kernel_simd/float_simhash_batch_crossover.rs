// `FLOAT_SIMHASH_BATCH_CROSSOVER`: where batched float SimHash turns vertical.

/// Batch size at which `float_simhash_project_batch` switches from per-vector
/// scalar projection to vertical SIMD over hyperplanes. Smaller batches take
/// the scalar path for every vector. The value is the SUBSTRATEKERNEL_SPEC
/// § 5.4 crossover; no benchmark in this crate derives it.
pub const FLOAT_SIMHASH_BATCH_CROSSOVER: usize = 4;
