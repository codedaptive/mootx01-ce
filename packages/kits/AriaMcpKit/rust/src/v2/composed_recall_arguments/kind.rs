use locus_kit::tunnel_operational::TunnelKind;

use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::refuse_allowed::refuse_allowed;
use super::KIND_NAMES;

pub(super) fn kind(value: &JsonValue, path: &str) -> V2DecodeResult<TunnelKind> {
    let names: Vec<&str> = KIND_NAMES.iter().map(|(name, _)| *name).collect();
    value
        .as_str()
        .and_then(|raw| KIND_NAMES.iter().find(|(name, _)| *name == raw).map(|(_, kind)| *kind))
        .ok_or_else(|| refuse_allowed(path, &format!("must be a tunnel kind: {}", names.join(", ")), &names))
}
