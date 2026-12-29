// preferred_worker_control/worker_preferences.rs — the EstateCoordinator feature and device-execution
// preference reads and writes over the preferences table.

use crate::{coordinator::EstateCoordinator, handle::EstateHandle};
use crate::derivations::{DerivationStoreError, FactDerivationAdapter};
use crate::estate_preference_table::{EstatePreferenceTable, EstateSettingKeys};
use crate::preferred_worker::{DeviceExecutionPreference, FeaturePreference};

impl EstateCoordinator {
    /// The task's feature preference from the preferences table's
    /// `feature_preference.<taskId>` row; `FeaturePreference::absent` when the
    /// row is absent. The table comes from `worker_preference_table`, so a
    /// stale handle and a quiesced or draining estate fail, which keeps the
    /// writes that read this first from running on a quiesced estate.
    pub fn feature_preference(&self,handle:&EstateHandle,task_id:&str)->Result<FeaturePreference,String> {
        Self::feature_preference_row(&self.worker_preference_table(handle)?,task_id)
    }
    /// `table`'s `feature_preference.<task_id>` row decoded;
    /// `FeaturePreference::absent` when the row is absent. Shared by
    /// `feature_preference` and `feature_enabled` (the fact-extraction gate and `task_permitted`),
    /// which differ only in how they resolve the handle.
    pub(crate) fn feature_preference_row(table:&EstatePreferenceTable,task_id:&str)->Result<FeaturePreference,String> {
        Self::decode_feature_preference(table.setting(&format!("{}{task_id}",EstateSettingKeys::FEATURE_PREFERENCE_PREFIX))
            .map_err(|e|e.to_string())?,task_id)
    }
    /// A `feature_preference.<task_id>` row's stored text decoded;
    /// `FeaturePreference::absent` when `stored` is `None`.
    pub(super) fn decode_feature_preference(stored:Option<String>,task_id:&str)->Result<FeaturePreference,String> {
        stored.map(|raw|serde_json::from_str(&raw)).transpose()
            .map_err(|e|e.to_string()).map(|value|value.unwrap_or_else(||FeaturePreference::absent(task_id)))
    }
    /// Every stored feature and device-execution preference row, with the
    /// absent defaults filled in for the two known tasks.
    pub fn worker_preferences(&self,handle:&EstateHandle)->Result<std::collections::BTreeMap<String,String>,String> {
        let table=self.worker_preference_table(handle)?;
        let mut values=table.settings(EstateSettingKeys::FEATURE_PREFERENCE_PREFIX).map_err(|e|e.to_string())?;
        values.extend(table.settings(EstateSettingKeys::DEVICE_EXECUTION_PREFIX).map_err(|e|e.to_string())?);
        for task in ["fact-extraction","lattice-score"] {
            values.entry(format!("feature_preference.{task}")).or_insert(sorted_key_json(&FeaturePreference::absent(task))?);
            if let Some(config)=self.preferred_worker_configurations.get(handle) {
                values.entry(format!("device_execution.{}.{task}",config.local_device_id)).or_insert(
                    serde_json::to_string(&DeviceExecutionPreference::automatic(&config.local_device_id,task,config.resource_class)).map_err(|e|e.to_string())?);
            }
        }
        Ok(values)
    }
    pub fn worker_preference_json(&self,handle:&EstateHandle,key:&str)->Result<Option<String>,String> {
        if !key.starts_with("feature_preference.") && !key.starts_with("device_execution.") {return Err("unknown worker preference".into());}
        self.worker_preference_table(handle)?.setting(key).map_err(|e|e.to_string())
    }
    /// Validate a preferred-worker preference's JSON against its key and
    /// store it; `now_ms` stamps the row.
    pub fn set_worker_preference_json(&self,handle:&EstateHandle,key:&str,value:&str,now_ms:i64)->Result<(),String> {
        if key.starts_with("feature_preference.") {
            let preference:FeaturePreference=serde_json::from_str(value).map_err(|e|e.to_string())?;
            if key!=format!("feature_preference.{}",preference.task_id) {return Err("preference identity mismatch".into());}
            self.set_feature_preference(handle,&preference,now_ms)
        } else if key.starts_with("device_execution.") {
            let preference:DeviceExecutionPreference=serde_json::from_str(value).map_err(|e|e.to_string())?;
            if key!=format!("device_execution.{}.{}",preference.device_id,preference.task_id) {return Err("preference identity mismatch".into());}
            self.set_device_execution_preference(handle,&preference,now_ms)
        } else {Err("unknown worker preference".into())}
    }
    /// Store a feature preference in the preferences table's
    /// `feature_preference.<taskId>` row; `now_ms` stamps it. For
    /// `fact-extraction`, a write whose `enabled` differs from the stored row's
    /// (an absent row is disabled) is refused with nothing written:
    /// `set_fact_extraction_enabled` is the one writer of that flag. A profile
    /// or policy edit that keeps `enabled` is stored. The stored row is read
    /// and the new one written in one transaction (`store_feature_preference`).
    pub fn set_feature_preference(&self,handle:&EstateHandle,preference:&FeaturePreference,now_ms:i64)->Result<(),String> {
        self.store_feature_preference(handle,&preference.task_id,now_ms,&|stored| {
            if preference.task_id==FactDerivationAdapter::TASK_ID
                && Self::decode_feature_preference(stored,&preference.task_id)?.enabled!=preference.enabled {
                return Err(DerivationStoreError::Invalid(format!("{} is set only through set_fact_extraction_enabled",EstatePreferenceTable::FACT_EXTRACTION_FEATURE_PREFERENCE)).to_string());
            }
            Ok(preference.clone())
        })
    }
    /// Store a device-execution preference in the preferences table's
    /// `device_execution.<deviceId>.<taskId>` row; `now_ms` stamps it.
    pub fn set_device_execution_preference(&self,handle:&EstateHandle,preference:&DeviceExecutionPreference,now_ms:i64)->Result<(),String> {
        if preference.device_id.is_empty() || preference.task_id.is_empty() || !(0..=30*86_400_000).contains(&preference.remote_wait_millis) {return Err("invalid device preference".into());}
        self.worker_preference_table(handle)?.set_setting(
            &format!("{}{}.{}",EstateSettingKeys::DEVICE_EXECUTION_PREFIX,preference.device_id,preference.task_id),&serde_json::to_string(preference).map_err(|e|e.to_string())?,now_ms).map_err(|e|e.to_string())
    }
    /// The preferences table of `handle`; a stale handle fails as every
    /// preferred-worker control's estate lookup does.
    pub(super) fn worker_preference_table(&self,handle:&EstateHandle)->Result<EstatePreferenceTable,String> {
        self.estate_for_verb(handle).map_err(|e|e.to_string())?;
        self.preference_table(handle).map_err(|e|e.to_string())
    }
}

/// `value` as JSON with object keys sorted at every level, the bytes Swift's
/// `JSONEncoder` with `.sortedKeys` writes, so `mootx01 preference list` prints
/// the absent defaults identically in both ports. A `Value` round trip alone
/// keeps insertion order: the crate builds serde_json with `preserve_order`.
fn sorted_key_json(value:&impl serde::Serialize)->Result<String,String> {
    let mut value=serde_json::to_value(value).map_err(|e|e.to_string())?;
    sort_keys(&mut value);
    serde_json::to_string(&value).map_err(|e|e.to_string())
}
/// Sort every object's keys in `value`; `Map::sort_keys` sorts one level only.
fn sort_keys(value:&mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map)=>{map.sort_keys(); map.values_mut().for_each(sort_keys);}
        serde_json::Value::Array(items)=>items.iter_mut().for_each(sort_keys),
        _=>{}
    }
}
