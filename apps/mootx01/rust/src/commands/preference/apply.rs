//! commands/preference/apply.rs — perform one operation on the open estate and return what the
//! command prints.

use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;
use genius_locus_kit::{EstateCoordinator, EstateHandle, EstatePreferenceKey, EstatePreferenceValue};

use super::fact_extraction_key::FACT_EXTRACTION_KEY;
use super::operation::Operation;
use super::parse_switch::parse_switch;
use super::preference_keys::parse_key;
use super::quality_levels::{quality_level, quality_level_kind, validate_quality_level};
use super::read_switch::read_switch;
use super::switch_line::switch_line;
use super::table_rows::{table_key, table_value};
use super::PREFERENCE_TABLE_KEYS;
use crate::commands::wall_now_millis::wall_now_millis;

/// Perform one operation and return exactly what the command prints on
/// success (one `\n`-terminated line per value), or the refusal message.
pub(super) fn apply(
    operation: &Operation,
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
) -> Result<String, String> {
    match operation {
        Operation::Get { key } if key == FACT_EXTRACTION_KEY => Ok(if read_switch(coordinator, handle)? { "on\n" } else { "off\n" }.into()),
        Operation::Set { key, value } if key == FACT_EXTRACTION_KEY => {
            coordinator.set_fact_extraction_enabled(handle, parse_switch(value)?, wall_now_millis())?;
            Ok(switch_line(read_switch(coordinator, handle)?))
        }
        Operation::Get {key} if key.starts_with("feature_preference.") || key.starts_with("device_execution.") =>
            coordinator.worker_preference_json(handle,key).map(|v|format!("{}\n",v.unwrap_or_else(||"default".into()))),
        Operation::Set {key,value} if key.starts_with("feature_preference.") || key.starts_with("device_execution.") => {
            coordinator.set_worker_preference_json(handle,key,value,wall_now_millis())?;
            Ok(format!("{key} {}\n",coordinator.worker_preference_json(handle,key)?.unwrap_or_else(||"default".into())))
        },
        Operation::Get { key } if table_key(key).is_some() => {
            let (row, _) = table_key(key).unwrap();
            Ok(format!("{}\n", table_value(coordinator, handle, row)?.unwrap_or_else(|| "default".into())))
        }
        Operation::Set { key, value } if table_key(key).is_some() => {
            let (row, values) = table_key(key).unwrap();
            if !values.contains(&value.as_str()) {
                return Err(format!("invalid value '{value}' for '{key}'; allowed: {}", values.join(", ")));
            }
            coordinator.preference_table(handle).map_err(|e| format!("could not set '{key}': {e:?}"))?
                .set(row, value, wall_now_millis()).map_err(|e| format!("could not set '{key}': {e:?}"))?;
            Ok(format!("{key} {}\n", table_value(coordinator, handle, row)?.unwrap_or_else(|| "default".into())))
        }
        Operation::Get { key } if quality_level_kind(key).is_some() => {
            let kind = quality_level_kind(key).unwrap();
            validate_quality_level(kind, None)?;
            Ok(format!("{}\n", quality_level(coordinator, handle, kind)?))
        }
        Operation::Set { key, value } if quality_level_kind(key).is_some() => {
            let kind = quality_level_kind(key).unwrap();
            validate_quality_level(kind, Some(value))?;
            coordinator.preference_table(handle).map_err(|e| format!("could not set '{key}': {e:?}"))?
                .set_quality_level(kind, value, wall_now_millis()).map_err(|e| e.to_string())?;
            Ok(format!("{key} {}\n", quality_level(coordinator, handle, kind)?))
        }

        Operation::List => {
            let mut out = switch_line(read_switch(coordinator, handle)?);
            for key in EstatePreferenceKey::ALL {
                let value = read(coordinator, handle, key)?;
                out.push_str(&format!("{} {}\n", key.as_str(), value.as_str()));
            }
            for (key,value) in coordinator.worker_preferences(handle)? {out.push_str(&format!("{key} {value}\n"));}
            out.push_str("device_execution.<deviceId>.<taskId> default (auto; local or defer override)\n");
            for (row, _) in PREFERENCE_TABLE_KEYS {
                out.push_str(&format!("{} {}\n", row.as_str(), table_value(coordinator, handle, row)?.unwrap_or_else(|| "default".into())));
            }
            for kind in FactQualityLevelSetting::KINDS {
                out.push_str(&format!("{} {}\n", FactQualityLevelSetting::key(kind), quality_level(coordinator, handle, kind)?));
            }
            let budget=model_runtime_kit::read_memory_preference(&genius_locus_kit::EstateCatalog::configuration_directory())
                .map_err(|e|format!("{e:?}"))?.map(|n|n.to_string()).unwrap_or_else(||"default".into());
            out.push_str(&format!("runtime_memory_budget_bytes {budget}\n"));
            Ok(out)
        }
        Operation::Get { key } => {
            let key = parse_key(key)?;
            let value = read(coordinator, handle, key)?;
            Ok(format!("{}\n", value.as_str()))
        }
        Operation::Set { key, value } => {
            let key = parse_key(key)?;
            let value = EstatePreferenceValue::from_str(value)
                .filter(|v| key.allowed_values().contains(v))
                .ok_or_else(|| {
                    let allowed: Vec<&str> = key.allowed_values().iter().map(|v| v.as_str()).collect();
                    format!("invalid value '{value}' for '{}'; allowed: {}", key.as_str(), allowed.join(", "))
                })?;
            coordinator
                .provision_preference(handle, key, value, wall_now_millis())
                .map_err(|e| format!("could not set '{}': {e:?}", key.as_str()))?;
            // The read-back is what the estate now holds, not what was asked
            // for; the two agree unless the write failed silently.
            let stored = read(coordinator, handle, key)?;
            Ok(format!("{} {}\n", key.as_str(), stored.as_str()))
        }
    }
}

fn read(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    key: EstatePreferenceKey,
) -> Result<EstatePreferenceValue, String> {
    coordinator
        .provisioned_preference(handle, key)
        .map_err(|e| format!("could not read '{}': {e:?}", key.as_str()))
}
