// preferred_worker/provider_upgrade_mode.rs — ProviderUpgradeMode, whether bounded upgrades run.

use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]
#[serde(rename_all="camelCase")]
pub enum ProviderUpgradeMode { #[default] Disabled, SelectedSources }
