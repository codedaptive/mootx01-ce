// temporal_causality_fold/temporal_field_coord_impl.rs
//
// Inherent impl of `TemporalFieldCoord`.

use super::TemporalFieldCoord;

impl TemporalFieldCoord {
    pub fn new(field_path: impl Into<String>, value_repr: impl Into<String>) -> Self {
        TemporalFieldCoord {
            field_path: field_path.into(),
            value_repr: value_repr.into(),
        }
    }
}
