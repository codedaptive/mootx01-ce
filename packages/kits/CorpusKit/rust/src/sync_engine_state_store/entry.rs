use super::{Binding, CorpusSyncEngineKind};
use persistence_kit::Storage;
use std::collections::BTreeMap;
use std::sync::Weak;

pub(super) struct Entry { pub(super) storage: Weak<dyn Storage>, pub(super) engines: BTreeMap<CorpusSyncEngineKind, Binding> }
