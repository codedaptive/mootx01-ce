// matrix/matrix/matrix_value_coord.rs — a (field, value) coordinate and its
// canonical rank.

use crate::audit::UnifiedAuditValue;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MatrixValueCoord {
    pub field_path: String,
    pub value: UnifiedAuditValue,
}

impl MatrixValueCoord {
    pub fn new(field_path: impl Into<String>, value: UnifiedAuditValue) -> Self {
        Self {
            field_path: field_path.into(),
            value,
        }
    }

    pub(super) fn canonical_rank(&self) -> i128 {
        match &self.value {
            UnifiedAuditValue::Null => 0,
            UnifiedAuditValue::Bitmap(v) => 1 + (*v as i128),
            UnifiedAuditValue::Integer(v) => 2 + (*v as i128),
            UnifiedAuditValue::StringValue(s) => 3 + s.len() as i128,
            UnifiedAuditValue::Bytes(b) => 4 + b.len() as i128,
        }
    }
}
