//! The reply builders of `V2SettingSetConfirmation`.
use serde_json::{Map, Value};

use super::json_fields::sent;
use super::{V2SettingSetConfirmation, V2WriteConfirmation};
use crate::v2::fact_quality_level::CHANGE_TAKES_EFFECT as FACT_QUALITY_CHANGE_TAKES_EFFECT;
use crate::v2::jev_judge::CHANGE_TAKES_EFFECT as JEV_CHANGE_TAKES_EFFECT;

impl V2SettingSetConfirmation {
    /// `{origin}`, plus the `level` in force when the server reports another
    /// origin than `setting` (the sent level is then not the one in force).
    pub fn fact_quality_level(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let origin = string(server, "origin");
        let mut data = origin_data(origin);
        let mut text = format!("Fact quality level saved ({origin}).");
        if origin != "setting" {
            let level = string(server, "level");
            data.insert("level".into(), Value::String(level.to_owned()));
            text.push_str(&format!(" Level in force: {level}."));
        }
        V2WriteConfirmation::new(data, format!("{text} {FACT_QUALITY_CHANGE_TAKES_EFFECT}"))
    }

    /// `{origin}`, plus `judge` when the call sent no `judge` and `key_set`
    /// when it sent no `clear_key`: the call set the other.
    pub fn jev_judge(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let origin = string(server, "origin");
        let mut data = origin_data(origin);
        let mut text = format!("Jev judge saved ({origin}).");
        if !sent(arguments, "judge") {
            let judge = string(server, "judge");
            data.insert("judge".into(), Value::String(judge.to_owned()));
            text.push_str(&format!(" Jev judge is {judge}."));
        }
        if let (false, Some(key_set)) = (sent(arguments, "clear_key"), server.get("key_set").and_then(Value::as_bool)) {
            data.insert("key_set".into(), Value::Bool(key_set));
            text.push_str(if key_set { " A key is set." } else { " No key is set." });
        }
        V2WriteConfirmation::new(data, format!("{text} {JEV_CHANGE_TAKES_EFFECT}"))
    }

    /// `{}`: the state read back always equals the `enabled` the call sent.
    pub fn monitoring(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Monitoring saved.")
    }

    /// `{origin, persisted?}`: the pick read back equals the one sent.
    pub fn candidate_pick(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        recall_setting("Candidate pick", server)
    }

    /// `{origin, persisted?}`: the effort read back equals the one sent.
    pub fn effort(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        recall_setting("Recall effort", server)
    }
}

/// A recall setting's reply: its origin, and what the estate's preferences
/// table holds when that differs from the value in force (`refused` for a
/// refused row).
fn recall_setting(label: &str, server: &Value) -> V2WriteConfirmation {
    let origin = string(server, "origin");
    let mut data = origin_data(origin);
    let mut text = format!("{label} saved ({origin}).");
    if let Some(persisted) = server.get("persisted").and_then(Value::as_str) {
        data.insert("persisted".into(), Value::String(persisted.to_owned()));
        text.push_str(&if persisted == "refused" {
            " The estate preferences are refused; this server keeps the value above.".to_owned()
        } else {
            format!(" The estate preferences hold {persisted}, which this server takes at its next start.")
        });
    }
    V2WriteConfirmation::new(data, text)
}

fn origin_data(origin: &str) -> Map<String, Value> {
    Map::from_iter([("origin".to_owned(), Value::String(origin.to_owned()))])
}

fn string<'a>(server: &'a Value, key: &str) -> &'a str {
    server.get(key).and_then(Value::as_str).unwrap_or("")
}
