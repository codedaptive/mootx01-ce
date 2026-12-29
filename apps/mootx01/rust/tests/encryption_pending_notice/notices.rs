//! The notice lines more than one gate file asserts in full.

/// The notice GeniusLocusKit owns. The gates assert the full text, so a drift
/// from the Swift port's `EstateOpenPosture.encryptionPendingNotice` fails.
pub(super) const NOTICE: &str = "encryption pending: run mootx01 upgrade";

/// The restored-key line a create or install writes to stderr when it recreates a missing
/// `db.key` from an existing backup record. The full line is asserted, so a drift
/// in wording fails the gates.
pub(super) const RESTORED_NOTICE: &str = "Restored the estate key from an existing key backup.";
