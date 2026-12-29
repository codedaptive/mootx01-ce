//! commands/preference/validate.rs — refuse a bad key or value before any estate is resolved.

use genius_locus_kit::EstatePreferenceValue;

use super::fact_extraction_key::FACT_EXTRACTION_KEY;
use super::operation::Operation;
use super::parse_switch::parse_switch;
use super::preference_keys::parse_key;
use super::quality_levels::{quality_level_kind, validate_quality_level};
use super::table_rows::table_key;

pub(super) fn validate(operation: &Operation) -> Result<(), String> {
    match operation {
        Operation::List => Ok(()),
        Operation::Get { key } if key == FACT_EXTRACTION_KEY => Ok(()),
        Operation::Set { key, value } if key == FACT_EXTRACTION_KEY => parse_switch(value).map(|_| ()),
        Operation::Get { key } if key.starts_with("feature_preference.") || key.starts_with("device_execution.") => Ok(()),
        Operation::Set {key,..} if key.starts_with("feature_preference.") || key.starts_with("device_execution.") => Ok(()),
        Operation::Get { key } if table_key(key).is_some() => Ok(()),
        Operation::Get { key } if quality_level_kind(key).is_some() => validate_quality_level(quality_level_kind(key).unwrap(), None),
        Operation::Set { key, value } if quality_level_kind(key).is_some() =>
            validate_quality_level(quality_level_kind(key).unwrap(), Some(value)),
        Operation::Set { key, value } if table_key(key).is_some() => {
            let (_, values) = table_key(key).unwrap();
            if values.contains(&value.as_str()) { Ok(()) } else {
                Err(format!("invalid value '{value}' for '{key}'; allowed: {}", values.join(", ")))
            }
        }
        Operation::Get { key } => parse_key(key).map(|_| ()),
        Operation::Set { key, value } => {
            let key = parse_key(key)?;
            EstatePreferenceValue::from_str(value)
                .filter(|v| key.allowed_values().contains(v)).map(|_| ())
                .ok_or_else(|| {
                    let allowed = key.allowed_values().iter().map(|v| v.as_str()).collect::<Vec<_>>();
                    format!("invalid value '{value}' for '{}'; allowed: {}", key.as_str(), allowed.join(", "))
                })
        }
    }
}
