use genius_locus_kit::{EstateOpenPosture, EstateRecord};

use super::requested_posture::refusal_line;

pub(crate) fn declared_posture_refusal(command: &str, record: &EstateRecord) -> Option<String> {
    let (_posture, _encryption, _key_origin, declaration) = EstateOpenPosture::resolve_with_key_origin(record).ok()?;
    declaration.map_or(Ok(()), |declared| EstateOpenPosture::require_requested_posture(record, declared))
        .err().map(|mismatch| refusal_line(command, &mismatch))
}
