// fact_vectors/fact_probe.rs — what `facts_nearest` scores the facts against.
/// What `facts_nearest` scores the facts against.
#[derive(Debug, Clone, PartialEq)]
pub enum FactProbe {
    /// Free text, encoded with the estate's span encoder (`encode_query`, the
    /// query prefix applies). With no encoder registered the read is empty.
    Text(String),
    /// A float vector in the active encoder's space, used as given (the
    /// caller normalises it if it wants a cosine).
    Vector(Vec<f32>),
}
