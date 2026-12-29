//! Precise recall and the five provider lenses.

use serde_json::{Map, Value};

use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest};

use super::super::call::Call;
use super::{decode, CEILING};

pub(super) fn run(call: &Call<'_>, mut arguments: Map<String, Value>) -> Result<Value, String> {
    let operation = match call.name {
        "moot_recall_precise" => V2RecallLensOperation::RecallPrecise,
        "moot_lens_keystones" => V2RecallLensOperation::LensKeystones,
        "moot_lens_theme_weather" => V2RecallLensOperation::LensThemeWeather,
        "moot_lens_cohesion" => V2RecallLensOperation::LensCohesion,
        "moot_lens_contradiction" => V2RecallLensOperation::LensContradiction,
        "moot_lens_drift" => V2RecallLensOperation::LensDrift,
        other => return Err(format!("Method not found: {other}")),
    };
    // The provider types these options; the lens decoder reads them as text.
    if let Some(top_k) = arguments.get("topK").and_then(Value::as_i64) {
        arguments.insert("topK".to_owned(), Value::String(top_k.to_string()));
    }
    if let Some(keystone_only) = arguments.get("keystoneOnly").and_then(Value::as_bool) {
        arguments.insert("keystoneOnly".to_owned(), Value::String(keystone_only.to_string()));
    }
    let request = decode(&arguments, |value| V2RecallLensRequest::decode(operation, value))?;
    crate::surface::execute_recall(
        request, call.host.registry, &call.meta, call.now_millis,
        Some(CEILING), Some(CEILING), call.host.reference_expansion_limits,
    )
    .map_err(|error| error.message)
}
