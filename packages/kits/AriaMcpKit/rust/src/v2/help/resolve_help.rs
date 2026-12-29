use crate::v2::registry::V2EffectiveRegistry;
use super::v2_help_request::V2HelpRequest;
use super::v2_help_result::V2HelpResult;

/// Unknown tools return `None`; unmatched intents remain successful empty lists.
pub fn resolve_help(registry: &V2EffectiveRegistry, request: &V2HelpRequest) -> Option<V2HelpResult> {
    if let Some(tool)=&request.tool { return registry.operation(tool).cloned().map(V2HelpResult::Operation); }
    if let Some(intent)=&request.intent {
        let needle=intent.trim().to_lowercase();
        let operations=registry.operations().filter(|op| op.help.intents.iter().any(|candidate| candidate.trim().to_lowercase()==needle)).cloned().collect();
        return Some(V2HelpResult::Intent { intent:intent.clone(), operations });
    }
    Some(V2HelpResult::Directory { operations:registry.operations().cloned().collect(), directory_records:registry.directory_records().cloned().collect() })
}
