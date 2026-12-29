// EstatePreferenceTable: the Jev judge setting's read, its checked change, and the audited write.

use std::collections::BTreeMap;

use persistence_kit::{IsolationLevel, StorageError, TypedValue};

use super::{EstatePreferenceRow, EstatePreferenceTable, JevJudgeSettingError, JevJudgeSettingState};

/// Whether `key` (already trimmed) holds only visible ASCII.
fn key_is_visible_ascii(key: &str) -> bool { key.bytes().all(|b| (0x21..=0x7e).contains(&b)) }

impl EstatePreferenceTable {
    /// The Jev judge setting in this estate. Reads whether the key row is set,
    /// never returns its value.
    pub fn jev_judge_state(&self) -> Result<JevJudgeSettingState, StorageError> {
        let rows = self.values()?;
        let key_set = rows.get(&EstatePreferenceRow::JevJudgeKey).is_some_and(|key| !key.trim().is_empty());
        let (judge, origin) = match rows.get(&EstatePreferenceRow::JevJudgeSwitch).map(String::as_str) {
            None => ("off", "default"),
            Some("on") => ("on", "setting"),
            Some("off") => ("off", "setting"),
            Some(_) => ("off", "refused"),
        };
        Ok(JevJudgeSettingState { judge, origin, key_set })
    }

    /// Change the Jev judge setting: the switch (`on` / `off`) when given, the
    /// key when given (trimmed), the key row removed when `clear_key`. Every
    /// argument is checked before anything is written: a key is refused where
    /// the table stores in clear (`stores_in_clear`) unless
    /// `allow_plaintext_key`. The writes share one timestamp `now_ms` and one
    /// transaction with their audit events (one per row written, value never
    /// named). Returns the setting read back.
    pub fn set_jev_judge(&self, judge: Option<&str>, key: Option<&str>, clear_key: bool, allow_plaintext_key: bool,
                         now_ms: i64) -> Result<JevJudgeSettingState, JevJudgeSettingError> {
        if judge.is_none() && key.is_none() && !clear_key { return Err(JevJudgeSettingError::NothingToChange); }
        if key.is_some() && clear_key { return Err(JevJudgeSettingError::KeyAndClear); }
        if let Some(judge) = judge { if judge != "on" && judge != "off" { return Err(JevJudgeSettingError::UnknownSwitch); } }
        let key = key.map(str::trim);
        if key.is_some_and(str::is_empty) { return Err(JevJudgeSettingError::EmptyKey); }
        if key.is_some_and(|key| !key_is_visible_ascii(key)) { return Err(JevJudgeSettingError::InvalidKey); }
        if key.is_some() && self.stores_in_clear() && !allow_plaintext_key { return Err(JevJudgeSettingError::PlaintextKeyRefused); }
        let storage = |error: StorageError| JevJudgeSettingError::Storage(error.to_string());
        let mut rows: Vec<(EstatePreferenceRow, String, &str)> = Vec::new();
        if let Some(judge) = judge { rows.push((EstatePreferenceRow::JevJudgeSwitch, judge.to_string(), judge)); }
        if let Some(key) = key { rows.push((EstatePreferenceRow::JevJudgeKey, key.to_string(), "set")); }
        self.write_jev(&rows, clear_key, now_ms).map_err(storage)?;
        self.jev_judge_state().map_err(storage)
    }

    /// The audit verb of a Jev row write: an informational event (before and
    /// after bitmaps equal and zero), anchored on the estate, so no unified
    /// audit entry or training lane reads it.
    pub const JEV_AUDIT_VERB: &'static str = "preferenceChanged";
    /// The audit actor of a Jev row write.
    pub const JEV_AUDIT_ACTOR: &'static str = "estate-preferences";

    /// Write the Jev `rows` (row, value, action), remove the key row when
    /// `clear_key`, and append one audit event per row written, all in one
    /// transaction. Each event's reason is `<row>=<action>`; no value appears
    /// in it.
    fn write_jev(&self, rows: &[(EstatePreferenceRow, String, &str)], clear_key: bool, now_ms: i64)
        -> Result<(), StorageError> {
        // The stamp and the audit HLC share one clamped millisecond: the codec's
        // write clamp to years 0001-9999, applied once here.
        let now_ms = persistence_kit::timestamp::clamp_round_trip_ms(now_ms);
        self.ensure()?;
        let stamp = persistence_kit::timestamp::format_iso8601_whole_seconds(now_ms);
        let mut reasons: Vec<String> = rows.iter().map(|(row, _, action)| format!("{}={action}", row.as_str())).collect();
        if clear_key { reasons.push(format!("{}=cleared", EstatePreferenceRow::JevJudgeKey.as_str())); }
        let events: Vec<persistence_kit::audit_log::AuditEvent> = reasons.into_iter().enumerate().map(|(index, reason)| {
            persistence_kit::audit_log::AuditEvent {
                event_id: uuid::Uuid::new_v4(),
                estate_uuid: self.estate_id,
                row_id: self.estate_id,
                hlc: substrate_types::hlc::HLC { physical_time: now_ms, logical_count: index as i32, node_id: 0 },
                verb: Self::JEV_AUDIT_VERB.to_string(),
                before_adjective: Some(0),
                before_operational: Some(0),
                before_provenance: Some(0),
                after_adjective: 0,
                after_operational: 0,
                after_provenance: 0,
                before_lattice_anchor: None,
                after_lattice_anchor: 0,
                before_lattice_qid: None,
                after_lattice_qid: 0,
                actor: Self::JEV_AUDIT_ACTOR.to_string(),
                reason: Some(reason),
            }
        }).collect();
        self.storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
            for (row, value, _) in rows {
                transaction.row_store().upsert(
                    Self::TABLE_NAME,
                    BTreeMap::from([
                        ("key".to_string(), TypedValue::Text(row.as_str().to_string())),
                        ("value".to_string(), TypedValue::Text(value.clone())),
                        ("updated_at".to_string(), TypedValue::Text(stamp.clone())),
                    ]),
                    &["key".to_string()],
                )?;
            }
            if clear_key {
                transaction.row_store().delete(Self::TABLE_NAME, &Self::key_is(EstatePreferenceRow::JevJudgeKey))?;
            }
            for event in &events { transaction.audit_log().append(event.clone())?; }
            Ok(())
        })
    }
}
