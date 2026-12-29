// preferred_worker/provider_upgrade_state.rs — ProviderUpgradeState, where an upgrade ticket stands.

use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub enum ProviderUpgradeState {Pending,Accepted,Rejected,Stale}
