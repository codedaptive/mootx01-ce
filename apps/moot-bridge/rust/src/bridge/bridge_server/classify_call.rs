use crate::bridge::{BridgeCallType, BridgeServer};
use crate::config::VerbMap;

impl BridgeServer {
    /// Classifies a tools/call by tool name against a verbMap. None when neither
    /// verb matches (unclassifiable → primary-only, no fan-out).
    pub fn classify_call(tool_name: &str, verb_map: &VerbMap) -> Option<BridgeCallType> {
        if tool_name == verb_map.write {
            Some(BridgeCallType::Write)
        } else if tool_name == verb_map.query {
            Some(BridgeCallType::Query)
        } else {
            None
        }
    }
}
