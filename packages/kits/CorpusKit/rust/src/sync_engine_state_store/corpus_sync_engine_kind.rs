/// A sync backend available to the Rust standalone composition. Rust has no CloudKit backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CorpusSyncEngineKind { Federation }
