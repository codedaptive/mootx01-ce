//! `CoordinatorRecallLensLower::latent_themes`: the latent-themes lens.

use cognition_kit::run_latent_themes;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn latent_themes(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let themes = run_latent_themes(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            3,
            admission.now_millis,
        )
        .map_err(|_| ())?;
        let loadings = themes
            .loadings
            .into_iter()
            .map(|loading| {
                Ok(JsonValue::Object(row([
                    ("label", JsonValue::String(loading.label)),
                    ("dominantTheme", usize_value(loading.dominant_theme)?),
                ])))
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        Ok(result(
            request.operation,
            vec![row([
                ("k", usize_value(themes.k)?),
                ("loadings", JsonValue::Array(loadings)),
            ])],
        ))
    }
}
