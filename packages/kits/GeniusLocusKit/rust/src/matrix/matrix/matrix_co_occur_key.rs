// matrix/matrix/matrix_co_occur_key.rs — the canonical-ordered O key over two
// coordinates.

use super::MatrixValueCoord;

/// Canonical-ordered co-occurrence key. Symmetric in inputs.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MatrixCoOccurKey {
    pub a: MatrixValueCoord,
    pub b: MatrixValueCoord,
}

impl MatrixCoOccurKey {
    pub fn new(x: MatrixValueCoord, y: MatrixValueCoord) -> Self {
        // Canonical order: by field_path, then by value's canonical
        // rank. Symmetric in inputs.
        let less = if x.field_path != y.field_path {
            x.field_path < y.field_path
        } else {
            x.canonical_rank() < y.canonical_rank()
        };
        if less {
            Self { a: x, b: y }
        } else {
            Self { a: y, b: x }
        }
    }
}
