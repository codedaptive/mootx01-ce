use super::*;

/// Whether a stored fact's adjective bitmap agrees with the bitmap a derivation
/// artifact carries for it, for the derivation receiver's row check. Outside the
/// access fields (bits 6-23) and the state field (bits 0-5) the two must be
/// equal. The state fields agree when equal, or when the stored one is
/// contested and the artifact's accepted: a tightening of the source contested
/// this device's copy (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
/// Derivation receiver). The access fields agree when
/// all three equal the held source's (a re-grade copied them), or when each is
/// at least as strict as the artifact's: the sensitivity ranks at or above it,
/// the exportability is private or the artifact's is public, and the trust
/// equals the artifact's, the held source's ([`arrived`] produces this) or the
/// stored row's recorded filed-access floor's, `floor` (a re-grade keeps the
/// stricter of the floor and the source), when that floor holds a trust: a
/// floor trust at its laxest (raw 0) is no floor (LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Receiver, Derivation receiver) and excuses
/// nothing. A mix laxer than the artifact never agrees, and a stored
/// sensitivity outside the four tiers agrees only as the artifact's own raw (the
/// product reads such a raw as normal).
pub fn stored_access_agrees(stored: i64, artifact: i64, source_adjective: Option<i64>, floor: Option<i64>) -> bool {
    if stored & !(ACCESS_MASK | STATE_FIELD) != artifact & !(ACCESS_MASK | STATE_FIELD) { return false; }
    // The state field agrees when equal, or when a tightening of the source
    // contested this device's copy of a fact the artifact carries accepted
    // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Derivation receiver);
    // the access rule below still applies.
    if stored & STATE_FIELD != artifact & STATE_FIELD
        && !(is_accepted(artifact) && stored & STATE_FIELD == RowState::Contested as i64) { return false; }
    if source_adjective.is_some_and(|source| stored & ACCESS_MASK == source & ACCESS_MASK) { return true; }
    let trust = (stored >> 18) & 63;
    let trust_agrees = trust == (artifact >> 18) & 63
        || source_adjective.is_some_and(|source| trust == (source >> 18) & 63)
        // A floor field at its laxest value (trust raw 0) is unfloored.
        || floor.is_some_and(|floor| (floor >> 18) & 63 != 0 && trust == (floor >> 18) & 63);
    // A stored sensitivity outside the four tiers names no tier (the typed
    // reader reads it as secret), so it agrees only when it is the artifact's
    // own raw.
    let stored_sensitivity = (stored >> 6) & 63;
    let canonical = matches!(stored_sensitivity, 0 | 16 | 32 | 48) || stored_sensitivity == (artifact >> 6) & 63;
    canonical && sensitivity_rank(stored) >= sensitivity_rank(artifact) && (!is_public(stored) || is_public(artifact)) && trust_agrees
}
