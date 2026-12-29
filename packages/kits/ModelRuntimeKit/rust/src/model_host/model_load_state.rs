use serde::{Deserialize, Serialize};

/// Where a model stands. `Waiting` is never a failure: the caller keeps the
/// work and sends it again later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModelLoadState {
    /// Running on its preferred unit.
    Running,
    /// Running on a lower unit than it prefers; the reason says why.
    RunningLower,
    /// The Neural Engine refused it in this process, which loads nothing on the
    /// GPU after a refusal: a fresh process started with it GPU-first runs it.
    Waiting,
    /// Missing, not hosted by this process, or broken; the reason says which.
    Off,
}
