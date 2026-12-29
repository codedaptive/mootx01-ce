use super::OnnxCrossEncoderV2;
use crate::cross_encoder_judge::support_probability;
use crate::cross_encoder_scorer::CrossEncoderScorer;
use crate::onnx_graph::arctic_onnx_logits;
use fact_extraction_kit::FactExtractionError;

fn failed(reason: impl std::fmt::Display) -> FactExtractionError {
    FactExtractionError::InferenceFailed(format!("cross-encoder judge: {reason}"))
}

impl CrossEncoderScorer for OnnxCrossEncoderV2 {
    fn p_true(&self, input_ids: &[i64], attention_mask: &[i64]) -> Result<f64, FactExtractionError> {
        let real = attention_mask.iter().take_while(|&&mask| mask == 1).count();
        let ids = input_ids.iter().take(real).map(|&id| u32::try_from(id))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| failed("a token id is not a u32"))?;
        let pad = input_ids.get(real).map_or(Ok(0), |&id| u32::try_from(id))
            .map_err(|_| failed("the pad id is not a u32"))?;
        let mut session = self.session.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let logits = arctic_onnx_logits(&mut session, &ids, pad, input_ids.len(), "logits").map_err(failed)?;
        if logits.len() != self.head.scores_columns {
            return Err(failed("logits is not scores_columns values"));
        }
        let scores: Vec<f64> = logits.iter().map(|&logit| f64::from(logit)).collect();
        support_probability(&scores, self.head.labels, self.head.support_index)
    }
}
