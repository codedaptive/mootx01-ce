use crate::bridge::{BridgeCallType, BridgeServer};
use crate::config::VerbMap;
use serde_json::{json, Value};

impl BridgeServer {
    /// Translates a primary-side tools/call into a secondary-side tools/call:
    /// secondary tool name + secondary constantArgs + the variable arg mapped
    /// from the primary's arg-role key to the secondary's. `fresh_id` is the
    /// JSON-RPC id (never the client's). None when the content/query is absent.
    pub fn translate_call(
        client_parsed: Option<&Value>,
        call_type: BridgeCallType,
        primary_verb_map: &VerbMap,
        secondary_verb_map: &VerbMap,
        fresh_id: i64,
    ) -> Option<String> {
        let client_args = client_parsed?
            .get("params")?
            .get("arguments")?
            .as_object()?;

        // Start with the secondary's constant write-context.
        let mut secondary_args = serde_json::Map::new();
        for (k, v) in &secondary_verb_map.constant_args {
            secondary_args.insert(k.clone(), Value::String(v.clone()));
        }

        let secondary_tool = match call_type {
            BridgeCallType::Write => {
                let value = client_args.get(&primary_verb_map.content_arg)?;
                secondary_args.insert(secondary_verb_map.content_arg.clone(), value.clone());
                // A write tool that requires a subject gets one derived from the
                // content when the client's call carries none under that key.
                if let Some(subject_arg) = &secondary_verb_map.subject_arg {
                    if !secondary_args.contains_key(subject_arg) {
                        match client_args.get(subject_arg) {
                            Some(given) if given.is_string() => {
                                secondary_args.insert(subject_arg.clone(), given.clone());
                            }
                            _ => {
                                if let Some(text) = value.as_str() {
                                    secondary_args.insert(
                                        subject_arg.clone(),
                                        Value::String(Self::derived_subject(text)),
                                    );
                                }
                            }
                        }
                    }
                }
                &secondary_verb_map.write
            }
            BridgeCallType::Query => {
                let value = client_args.get(&primary_verb_map.query_arg)?;
                secondary_args.insert(secondary_verb_map.query_arg.clone(), value.clone());
                &secondary_verb_map.query
            }
        };

        let envelope = json!({
            "jsonrpc": "2.0",
            "id": fresh_id,
            "method": "tools/call",
            "params": { "name": secondary_tool, "arguments": Value::Object(secondary_args) }
        });
        serde_json::to_string(&envelope).ok()
    }
}
