// maintenance_cycle/deferred_health_duty_impl.rs
//
// Inherent impl of `DeferredHealthDuty`.

use intellectus_lib::{report, StatSample};

use super::DeferredHealthDuty;

impl DeferredHealthDuty {
    /// Execute the original window, reporting a failure with the originating cycle.
    pub(crate) fn run(&mut self) -> Option<i64> {
        match self.duty.run_health_duty(self.watermark_ms, self.now_epoch_secs) {
            Ok(watermark) => Some(watermark),
            Err(_) => {
                let mut tags = std::collections::HashMap::new();
                tags.insert("cycle".to_string(), self.cycle.to_string());
                report!(StatSample::metric(
                    "neuronkit.perf_health.duty_error".to_string(), 1.0, tags, self.now_epoch_secs,
                ));
                None
            }
        }
    }
}
