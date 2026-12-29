use crate::backend::RawMcpBackend;
use crate::config::VerbMap;

/// A handle to one configured backend: its live transport, name, and verbMap.
pub struct BridgeBackend {
    pub transport: RawMcpBackend,
    pub name: String,
    pub verb_map: VerbMap,
}
