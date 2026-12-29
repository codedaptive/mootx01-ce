use super::*;

/// The floor a peer sent in a row's operational bits 17-35, as access fields;
/// `None` when no operational bitmap was sent or bit 17 is clear. It is read
/// only through the arrival rule ([`normalized_arrival`]; LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Floor, Arrived), and
/// refused as the adjective is ([`readable_adjective`]), naming the field and
/// never the value: a sensitivity field that is not one of
/// [`SENSITIVITY_TIERS`], or secret with public (I-22), is a
/// `ConstraintViolation`.
pub fn readable_floor(operational: Option<i64>) -> StorageResult<Option<i64>> {
    let Some(floor) = operational.and_then(KGFact::access_floor_of) else { return Ok(None) };
    if !SENSITIVITY_TIERS.contains(&((floor >> 6) & 63)) {
        return Err(StorageError::ConstraintViolation {
            detail: "operationalBitmap: the floor's sensitivity field (bits 18-23) is not one of the four tiers".to_string(),
        });
    }
    if without_i22(floor) != floor {
        return Err(StorageError::ConstraintViolation {
            detail: "operationalBitmap: the floor holds secret sensitivity with public exportability, I-22".to_string(),
        });
    }
    Ok(Some(floor))
}
