/// Host-supplied inference seam: token IDs in, pooled float vector out.
/// Synchronous to match the `EmbeddingProvider` trait; the host adapts any
/// async model pass behind this boundary.
pub type InferenceFn = Box<dyn Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static>;
