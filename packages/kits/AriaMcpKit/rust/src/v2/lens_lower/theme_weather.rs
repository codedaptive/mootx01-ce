//! `CoordinatorRecallLensLower::theme_weather`: the theme-weather lens.

use cognition_kit::run_theme_weather;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, result, row};

impl CoordinatorRecallLensLower {
    pub(super) fn theme_weather(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let weather = run_theme_weather(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            604_800.0,
            admission.now_millis,
        )
        .map_err(|_| ())?;
        Ok(result(
            request.operation,
            weather
                .into_iter()
                .map(|weather| {
                    row([
                        ("category", JsonValue::String(weather.category)),
                        ("momentum", JsonValue::Double(weather.momentum)),
                    ])
                })
                .collect(),
        ))
    }
}
