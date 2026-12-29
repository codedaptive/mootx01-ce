use super::signal_boundaries;

/// The byte of probability `p` (FACTEXTRACTIONKIT_SPEC § Finder router, item 3:
/// `round(255 * (clamp(logit(p), -8, 8) + 8) / 16)`): the count of boundaries
/// at or below `p`, so a `p` exactly on a boundary rounds up. A NaN has no
/// byte and is the caller's to refuse. Swift: `FactSignalQuant.byte`.
pub fn signal_byte(p: f64) -> u8 {
    signal_boundaries().partition_point(|boundary| *boundary <= p) as u8
}
