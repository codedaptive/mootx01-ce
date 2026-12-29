//! `TypedValue`: the closed set of typed column values, with its Eq and Hash.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

/// Typed column value.
#[derive(Debug, Clone, PartialEq)]
pub enum TypedValue {
    Null,
    Bool(bool),
    Int(i64),
    Bitmap(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
    Uuid(uuid::Uuid),
    Timestamp(i64),
    Json(Vec<u8>),
    Hlc(HLC),
    Fingerprint(Fingerprint256),
    Array(Vec<TypedValue>),
}

impl TypedValue {
    pub fn type_description(&self) -> &'static str {
        match self {
            TypedValue::Null => "null",
            TypedValue::Bool(_) => "bool",
            TypedValue::Int(_) => "int",
            TypedValue::Bitmap(_) => "bitmap",
            TypedValue::Float(_) => "float",
            TypedValue::Text(_) => "text",
            TypedValue::Blob(_) => "blob",
            TypedValue::Uuid(_) => "uuid",
            TypedValue::Timestamp(_) => "timestamp",
            TypedValue::Json(_) => "json",
            TypedValue::Hlc(_) => "hlc",
            TypedValue::Fingerprint(_) => "fingerprint",
            TypedValue::Array(_) => "array",
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, TypedValue::Null)
    }
}

impl Eq for TypedValue {}

impl std::hash::Hash for TypedValue {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            TypedValue::Null => {}
            TypedValue::Bool(b) => b.hash(state),
            TypedValue::Int(i) => i.hash(state),
            TypedValue::Bitmap(i) => i.hash(state),
            TypedValue::Float(f) => f.to_bits().hash(state),
            TypedValue::Text(s) => s.hash(state),
            TypedValue::Blob(b) => b.hash(state),
            TypedValue::Uuid(u) => u.hash(state),
            TypedValue::Timestamp(t) => t.hash(state),
            TypedValue::Json(b) => b.hash(state),
            TypedValue::Hlc(h) => {
                h.physical_time.hash(state);
                h.logical_count.hash(state);
                h.node_id.hash(state);
            }
            TypedValue::Fingerprint(f) => {
                f.block0.hash(state);
                f.block1.hash(state);
                f.block2.hash(state);
                f.block3.hash(state);
            }
            TypedValue::Array(v) => v.hash(state),
        }
    }
}
