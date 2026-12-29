//! `VectorExactKey`: one logical vector row address.

/// One logical vector row address: (item_id, vector_index, model_id) —
/// the triple of the schema's UNIQUE constraint (item_id, vector_index,
/// model_id, generation); the generation is chosen by the operation.
/// Deliberately EXCLUDES
/// model_version: a version bump replaces the row at the same logical
/// position, so scoped deletion must clear every version stored there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VectorExactKey {
    pub item_id: String,
    pub vector_index: u32,
    pub model_id: String,
}

impl VectorExactKey {
    pub fn new(item_id: impl Into<String>, vector_index: u32, model_id: impl Into<String>) -> Self {
        VectorExactKey {
            item_id: item_id.into(),
            vector_index,
            model_id: model_id.into(),
        }
    }
}
