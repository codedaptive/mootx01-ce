//! The mutable state of one shadow mutation session: whether it is closed,
//! running an operation or poisoned, the effect log its participants write,
//! and the generation each model holds inside the session.

use super::shadow_effect::ShadowEffect;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct ShadowSessionState {
    pub(super) closed: bool,
    pub(super) in_flight: bool,
    pub(super) poisoned: bool,
    pub(super) log: Vec<ShadowEffect>,
    pub(super) current: HashMap<String, (i64, u64)>,
}
