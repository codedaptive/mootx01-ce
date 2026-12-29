use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::limits::{FGZ_LABELS, SEQUENCE_LENGTH};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatticeClassifierShape {
    pub label_capacity: usize,
    pub sequence_length: usize,
    pub temperature: f64,
    pub class_token_pooling: LatticeClassTokenPooling,
}

impl LatticeClassifierShape {
    pub const FGZ_CLASSIFIER: Self = Self {
        label_capacity: FGZ_LABELS,
        sequence_length: SEQUENCE_LENGTH,
        temperature: 1.0,
        class_token_pooling: LatticeClassTokenPooling::Average,
    };
}
