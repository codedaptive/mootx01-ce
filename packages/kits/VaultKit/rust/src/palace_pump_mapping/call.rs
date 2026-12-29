// --- Four-noun mapping (drawer / tunnel / KG fact / diary) ---
//
// The four MemPalace tools the canonical pump drives, verified against the live
// server (v3.3.3). For each noun the mapper picks the tool, builds native args
// from `native_fields`, and folds `envelope_fields` into whichever native arg
// persists the noun's text.

use super::{
    PalaceCall, ADD_DRAWER_TOOL, CREATE_TUNNEL_TOOL, DIARY_WRITE_TOOL, KG_ADD_TOOL, PUMP_ACTOR,
};
use crate::palace_item::{PalaceItem, PalaceNoun};
use crate::palace_payload_envelope::{self, EnvelopeDecodeError};
use std::collections::BTreeMap;

/// Read a native field as a string, or `default` when absent/non-string.
fn native_str(item: &PalaceItem, key: &str, default: &str) -> String {
    item.native_fields
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
        .to_owned()
}

/// Build the MemPalace call for one [`PalaceItem`], dispatching on the noun.
/// The envelope is folded into the noun's text-bearing arg.
pub fn call(item: &PalaceItem) -> Result<PalaceCall, EnvelopeDecodeError> {
    match item.noun {
        PalaceNoun::Drawer => drawer_call(item),
        PalaceNoun::Tunnel => tunnel_call(item),
        PalaceNoun::KgFact => kg_fact_call(item),
        PalaceNoun::DiaryEntry => diary_call(item),
    }
}

/// Drawer → `add_drawer(wing, room, content+envelope, added_by)`.
fn drawer_call(item: &PalaceItem) -> Result<PalaceCall, EnvelopeDecodeError> {
    let wing = native_str(item, "wing", "wing_moot");
    let room = native_str(item, "room", "imported");
    let content = palace_payload_envelope::encode_fields(&item.body, &item.envelope_fields)?;
    let mut args = BTreeMap::new();
    args.insert("wing".to_owned(), serde_json::Value::String(wing));
    args.insert("room".to_owned(), serde_json::Value::String(room));
    args.insert("content".to_owned(), serde_json::Value::String(content));
    args.insert(
        "added_by".to_owned(),
        serde_json::Value::String(PUMP_ACTOR.to_owned()),
    );
    Ok(PalaceCall {
        tool: ADD_DRAWER_TOOL.to_owned(),
        arguments: args,
    })
}

/// Tunnel → `create_tunnel(endpoints, label+envelope)`. The envelope rides
/// `label` (create_tunnel has no free-text body); endpoints map natively.
fn tunnel_call(item: &PalaceItem) -> Result<PalaceCall, EnvelopeDecodeError> {
    let mut args = BTreeMap::new();
    for key in [
        "source_wing",
        "source_room",
        "target_wing",
        "target_room",
        "source_drawer_id",
        "target_drawer_id",
    ] {
        if let Some(v) = item.native_fields.get(key) {
            args.insert(key.to_owned(), v.clone());
        }
    }
    let human_label = native_str(item, "label", "");
    let label = palace_payload_envelope::encode_fields(&human_label, &item.envelope_fields)?;
    args.insert("label".to_owned(), serde_json::Value::String(label));
    Ok(PalaceCall {
        tool: CREATE_TUNNEL_TOOL.to_owned(),
        arguments: args,
    })
}

/// KGFact → `kg_add(subject, predicate, object, valid_from, source_closet)`.
/// The envelope rides `source_closet` (unbounded), never the 128-capped object.
/// An empty envelope sends no source_closet.
fn kg_fact_call(item: &PalaceItem) -> Result<PalaceCall, EnvelopeDecodeError> {
    let subject = native_str(item, "subject", "");
    let predicate = native_str(item, "predicate", "");
    let object = native_str(item, "object", "");
    let valid_from = native_str(item, "valid_from", "");
    let mut args = BTreeMap::new();
    args.insert("subject".to_owned(), serde_json::Value::String(subject));
    args.insert("predicate".to_owned(), serde_json::Value::String(predicate));
    args.insert("object".to_owned(), serde_json::Value::String(object));
    args.insert(
        "valid_from".to_owned(),
        serde_json::Value::String(valid_from),
    );
    let envelope = palace_payload_envelope::encode_fields("", &item.envelope_fields)?;
    if !envelope.is_empty() {
        args.insert(
            "source_closet".to_owned(),
            serde_json::Value::String(envelope),
        );
    }
    Ok(PalaceCall {
        tool: KG_ADD_TOOL.to_owned(),
        arguments: args,
    })
}

/// DiaryEntry → `diary_write(agent_name, entry+envelope, topic, wing)`. wing is
/// optional (server defaults to wing_<agent>), sent only when the source names
/// one.
fn diary_call(item: &PalaceItem) -> Result<PalaceCall, EnvelopeDecodeError> {
    let agent = native_str(item, "agent_name", "moot");
    let topic = native_str(item, "topic", "general");
    let wing = native_str(item, "wing", "");
    let entry = palace_payload_envelope::encode_fields(&item.body, &item.envelope_fields)?;
    let mut args = BTreeMap::new();
    args.insert("agent_name".to_owned(), serde_json::Value::String(agent));
    args.insert("entry".to_owned(), serde_json::Value::String(entry));
    args.insert("topic".to_owned(), serde_json::Value::String(topic));
    if !wing.is_empty() {
        args.insert("wing".to_owned(), serde_json::Value::String(wing));
    }
    Ok(PalaceCall {
        tool: DIARY_WRITE_TOOL.to_owned(),
        arguments: args,
    })
}
