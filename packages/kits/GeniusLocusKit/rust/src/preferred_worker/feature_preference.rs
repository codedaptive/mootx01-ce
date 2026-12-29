// preferred_worker/feature_preference.rs — FeaturePreference, whether and how a task is wanted.

use super::ProviderUpgradePolicy;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeaturePreference {
    pub task_id: String, pub enabled: bool,
    // Omitting it matches Swift's synthesized encoder for a nil optional,
    // which writes no key. A missing key decodes as None.
    #[serde(skip_serializing_if = "Option::is_none")] pub desired_quality_profile: Option<String>,
    #[serde(default)] pub upgrade_policy: ProviderUpgradePolicy,
}
impl FeaturePreference {
    pub fn enabled(task_id: impl Into<String>) -> Self {
        Self { task_id: task_id.into(), enabled: true, desired_quality_profile: None, upgrade_policy: ProviderUpgradePolicy::default() }
    }
}
