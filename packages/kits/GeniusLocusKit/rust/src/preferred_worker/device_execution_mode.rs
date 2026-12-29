// preferred_worker/device_execution_mode.rs — DeviceExecutionMode, a device's run-here preference.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceExecutionMode { Auto, Local, #[serde(rename="defer")] DeferToPartner }
