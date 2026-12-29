use super::*;

impl Form {
    pub(super) fn parse(precision: &str) -> Option<Self> {
        match precision { PRECISION_INT8 => Some(Self::Int8), PRECISION_FP16 => Some(Self::Fp16), _ => None }
    }
}
