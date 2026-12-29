// matrix/matrix/matrix_field_cell.rs — an F cell: one bit of one bitmap field.

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MatrixFieldCell {
    pub field_path: String,
    pub bit_position: u8,
}

impl MatrixFieldCell {
    pub fn new(field_path: impl Into<String>, bit_position: u8) -> Self {
        assert!(bit_position < 64, "bit_position out of 64-bit block range");
        Self {
            field_path: field_path.into(),
            bit_position,
        }
    }
}
