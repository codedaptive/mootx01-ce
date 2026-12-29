use std::collections::BTreeMap;
use super::{ChildKey, HostingPart, MootAIHosting, MootAIModelChild};

#[derive(Default)]
pub(super) struct Children {
    pub(super) hosting: MootAIHosting,
    pub(super) by_model: BTreeMap<ChildKey, MootAIModelChild>,
    pub(super) parts: BTreeMap<ChildKey, HostingPart>,
}
