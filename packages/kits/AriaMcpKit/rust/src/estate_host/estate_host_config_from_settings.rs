use std::path::PathBuf;

use genius_locus_kit::brain::duty_queue::DutyLimits;
use genius_locus_kit::brain::signals::SpanEncodeSignal;

use super::duty_schedule::DutySchedule;
use super::{EstateHostConfig, EstateHostOwnership};

impl EstateHostConfig {
    pub fn new(ownership: EstateHostOwnership, launch_now_ms: i64) -> Self {
        Self::from_settings(
            ownership,
            &moot_product_identity::settings::ProductSettings::default(),
            None,
            launch_now_ms,
        )
    }

    pub fn from_settings(
        ownership: EstateHostOwnership,
        settings: &moot_product_identity::settings::ProductSettings,
        settings_directory: Option<PathBuf>,
        launch_now_ms: i64,
    ) -> Self {
        Self {
            ownership,
            marker: None,
            pool_paths: None,
            duty_cadence_secs: settings.duty_fact_extraction_cadence_seconds,
            fast_cadence_secs: SpanEncodeSignal::DEFAULT_CADENCE_SECONDS,
            slow_duty_secs: DutySchedule::PRODUCT_SLOW_DUTY_SECS,
            anomaly_sweep_secs: DutySchedule::PRODUCT_ANOMALY_SWEEP_SECS,
            launches_matrix_refresh: false,
            launch_now_ms,
            connection_secret: None,
            stats_store: None,
            settings_directory,
            duty_limits: DutyLimits::from_settings(settings),
        }
    }
}
