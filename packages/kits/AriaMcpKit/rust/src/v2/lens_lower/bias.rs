//! `CoordinatorRecallLensLower::bias`: the bias lens.

use cognition_kit::run_bias;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, reference, result, row};

impl CoordinatorRecallLensLower {
    pub(super) fn bias(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let reference = reference(request)?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let report = run_bias(
            &coordinator,
            &admission.estate_handle,
            &reference,
            admission.now_millis,
        )
        .map_err(|_| ())?;

        let mut rows = Vec::new();
        rows.extend(report.biased_for.into_iter().map(|bias| {
            row([
                ("kind", JsonValue::String("for".to_owned())),
                ("label", JsonValue::String(bias.label)),
                ("estate_share", JsonValue::Double(bias.estate_share)),
                ("reference_share", JsonValue::Double(bias.reference_share)),
                ("bias", JsonValue::Double(bias.bias)),
            ])
        }));
        rows.extend(report.biased_against.into_iter().map(|bias| {
            row([
                ("kind", JsonValue::String("against".to_owned())),
                ("label", JsonValue::String(bias.label)),
                ("estate_share", JsonValue::Double(bias.estate_share)),
                ("reference_share", JsonValue::Double(bias.reference_share)),
                ("bias", JsonValue::Double(bias.bias)),
            ])
        }));
        rows.extend(report.dismissal.into_iter().map(|(label, rate)| {
            row([
                ("kind", JsonValue::String("dismissal".to_owned())),
                ("label", JsonValue::String(label)),
                ("rate", JsonValue::Double(rate)),
            ])
        }));
        rows.extend(report.learned.into_iter().map(|preference| {
            row([
                ("kind", JsonValue::String("learned".to_owned())),
                ("label", JsonValue::String(preference.label)),
                ("strength", JsonValue::Double(preference.strength)),
                (
                    "confidence_low",
                    JsonValue::Double(preference.confidence_low),
                ),
                (
                    "confidence_high",
                    JsonValue::Double(preference.confidence_high),
                ),
                ("endorsements", JsonValue::Integer(preference.endorsements)),
                ("dismissals", JsonValue::Integer(preference.dismissals)),
            ])
        }));

        Ok(result(request.operation, rows))
    }
}
