use half::f16;
use model_runtime_kit::{RuntimeFailure, TokenIdSplit};

use super::TokenIdSplitF16Planes;

impl TokenIdSplitF16Planes for TokenIdSplit {
    fn f16_planes(self, ids: &[i64]) -> Result<Vec<Vec<f16>>, RuntimeFailure> {
        Ok(self.digits(ids)?.into_iter()
            .map(|plane| plane.into_iter().map(|digit| f16::from_f32(f32::from(digit))).collect())
            .collect())
    }
}
