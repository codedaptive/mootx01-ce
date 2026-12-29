//! Decoding of `moot_update_memory` arguments, with the closed-set and
//! payload-field refusals only this decoder uses.

use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer_store::{subject_length, SUBJECT_LENGTH_CONTRACT},
};

use serving_lib::JsonValue;
use crate::v2::codec::{
    optional_string, optional_uuid, required_string, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument,
};

use super::{V2UpdateMemoryRequest, V2UpdateMutation};

impl V2UpdateMemoryRequest {
    /// Decode order: the identity and mutation, the payload values (an
    /// unsupported sensitivity or exportability is refused as it is read), the
    /// payload-field checks, then the mutation itself.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, [
            "memory_id", "mutation", "subject", "sensitivity", "exportability", "note", "estate_id",
        ])?;
        let memory_id = required_uuid(object, "memory_id")?;
        let mutation_name = required_string(object, "mutation")?;
        let subject = optional_string(object, "subject")?;
        let sensitivity = optional_string(object, "sensitivity")?
            .map(|value| closed_value("sensitivity", value, &["normal", "elevated", "restricted", "secret"]))
            .transpose()?;
        let exportability = optional_string(object, "exportability")?
            .map(|value| closed_value("exportability", value, &["private", "public"]))
            .transpose()?;
        let note = optional_string(object, "note")?.map(str::to_owned);
        let estate_id = optional_uuid(object, "estate_id")?;
        if subject.is_some() && mutation_name != "set_subject" {
            return Err(only_valid("subject", "set_subject"));
        }
        if sensitivity.is_some() && mutation_name != "correct_sensitivity" {
            return Err(only_valid("sensitivity", "correct_sensitivity"));
        }
        if exportability.is_some() && mutation_name != "correct_exportability" {
            return Err(only_valid("exportability", "correct_exportability"));
        }
        if note.is_some() && mutation_name == "confirm" {
            return Err(V2InvalidArgument::new(
                "$.note",
                "'note' is not accepted for mutation 'confirm' because the lower confirmation verb does not persist it.",
            ));
        }
        let mutation = decode_update_mutation(mutation_name, subject, sensitivity, exportability)?;
        Ok(Self { memory_id, mutation, note, estate_id })
    }
}

/// The typed mutation for a validated payload: a payload
/// mutation without its field is `mutation '<m>' requires '<field>'.`; an
/// unknown mutation names itself with the documented values.
fn decode_update_mutation(
    value: &str,
    subject: Option<&str>,
    sensitivity: Option<&str>,
    exportability: Option<&str>,
) -> V2DecodeResult<V2UpdateMutation> {
    let simple = match value {
        "confirm" => Some(V2UpdateMutation::Confirm),
        "reject" => Some(V2UpdateMutation::Reject),
        "contest" => Some(V2UpdateMutation::Contest),
        "resolve" => Some(V2UpdateMutation::Resolve),
        "supersede" => Some(V2UpdateMutation::Supersede),
        "revive" => Some(V2UpdateMutation::Revive),
        "accept" => Some(V2UpdateMutation::Accept),
        _ => None,
    };
    if let Some(mutation) = simple {
        return Ok(mutation);
    }
    match value {
        "set_subject" => {
            let raw = subject.ok_or_else(|| requires(value, "subject"))?;
            // Trim and reject emptiness first, then count the trimmed subject's
            // grapheme clusters against the length contract.
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(V2InvalidArgument::new("$.subject", "Argument 'subject' must not be empty."));
            }
            if subject_length(trimmed) > SUBJECT_LENGTH_CONTRACT {
                return Err(V2InvalidArgument::new("$.subject", "Argument 'subject' exceeds the subject length contract."));
            }
            Ok(V2UpdateMutation::SetSubject(trimmed.to_owned()))
        }
        "correct_sensitivity" => match sensitivity.ok_or_else(|| requires(value, "sensitivity"))? {
            "normal" => Ok(V2UpdateMutation::CorrectSensitivity(AdjectiveSensitivity::Normal)),
            "elevated" => Ok(V2UpdateMutation::CorrectSensitivity(AdjectiveSensitivity::Elevated)),
            "restricted" => Ok(V2UpdateMutation::CorrectSensitivity(AdjectiveSensitivity::Restricted)),
            "secret" => Ok(V2UpdateMutation::CorrectSensitivity(AdjectiveSensitivity::Secret)),
            // closed_value admitted only the four; an arm per value keeps a
            // later addition to that set from mapping silently to a tier.
            other => Err(closed_value_error("sensitivity", other, &["normal", "elevated", "restricted", "secret"])),
        },
        "correct_exportability" => match exportability.ok_or_else(|| requires(value, "exportability"))? {
            "private" => Ok(V2UpdateMutation::CorrectExportability(AdjectiveExportability::Private)),
            "public" => Ok(V2UpdateMutation::CorrectExportability(AdjectiveExportability::Public)),
            // An arm per value: anything else is refused, never mapped to
            // Public, the tier that allows export.
            other => Err(closed_value_error("exportability", other, &["private", "public"])),
        },
        _ => Err(V2InvalidArgument::new("$.mutation", format!("Unsupported mutation '{}'.", crate::v2::codec::echo(value)))
            .allowed(["accept", "confirm", "contest", "correct_exportability", "correct_sensitivity", "reject", "resolve", "revive", "set_subject", "supersede"].map(str::to_owned))
            .correction("use one of the documented mutation values")),
    }
}

/// A value of a closed set: returned when it is a member,
/// else `Unsupported <key> '<value>'.` with the set and a correction.
fn closed_value<'a>(key: &str, value: &'a str, allowed: &[&str]) -> V2DecodeResult<&'a str> {
    if allowed.contains(&value) {
        return Ok(value);
    }
    Err(closed_value_error(key, value, allowed))
}

/// The refusal for a value outside a closed set, carrying the set.
fn closed_value_error(key: &str, value: &str, allowed: &[&str]) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{key}"), format!("Unsupported {key} '{}'.", crate::v2::codec::echo(value)))
        .allowed(allowed.iter().map(|value| (*value).to_owned()))
        .correction(format!("use a documented {key} value"))
}

/// A payload mutation without its required field.
fn requires(mutation: &str, field: &str) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{field}"), format!("mutation '{mutation}' requires '{field}'."))
}

/// A payload field that the mutation does not take.
fn only_valid(field: &str, mutation: &str) -> V2InvalidArgument {
    V2InvalidArgument::new(format!("$.{field}"), format!("'{field}' is only valid for mutation '{mutation}'."))
}
