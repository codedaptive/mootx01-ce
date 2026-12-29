// genius_locus_kit_error_display.rs: the text of `GeniusLocusKitError`. Each
// case shared with Swift renders exactly as Swift's `description`; the
// Rust-only cases carry their ruled texts. The shared vector
// `Tests/Conformance/genius_locus_kit_error_text_vectors.json` pins every line.

use std::fmt;

use corpus_kit::{CorpusIndexUnitPolicy, CorpusOperatingMode};
use uuid::Uuid;

use crate::coordinator::{FederatedReadRefusalReason, GeniusLocusKitError};

impl fmt::Display for GeniusLocusKitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidManifest { key, detail } => {
                write!(f, "invalid manifest field '{key}': {detail}")
            }
            Self::EstateNotOpen { estate_uuid } => {
                write!(f, "estate {} is not open in this kit", upper(&Uuid::from_bytes(*estate_uuid)))
            }
            Self::DuplicateEstate { estate_uuid } => {
                write!(f, "estate {} is already open", upper(&Uuid::from_bytes(*estate_uuid)))
            }
            Self::InvalidLatticeRegion { low, high } => {
                write!(f, "invalid lattice region: low {low} > high {high}")
            }
            Self::EstateOpenFailed { detail } => write!(f, "estate open failed: {detail}"),
            Self::IdentityFolderRequired => {
                f.write_str("a durable federating open requires the host's per-user identity folder")
            }
            Self::EstateQuiesced { estate_uuid } => write!(
                f,
                "estate {} is quiesced and not accepting new work",
                upper(&Uuid::from_bytes(*estate_uuid))
            ),
            Self::UnderlyingEstateFailure { reason } => {
                write!(f, "underlying LocusKit.Estate failure: {reason}")
            }
            Self::CrossEstateReadRefused { source, requester, reason } => write!(
                f,
                "cross-estate read of {} by {} refused: {}",
                upper(source),
                upper(requester),
                refusal_name(reason)
            ),
            Self::TemplateLibraryRefused(inner) => write!(f, "template library refused: {inner}"),
            Self::Cancelled => f.write_str("fact batch cancelled before its next source"),
            Self::CorpusModeViolation { mode, index_unit } => write!(
                f,
                "corpus engine in mode {} with index unit {} refused: GeniusLocusKit registers only attached, wholeContent engines",
                mode_name(*mode),
                index_unit_name(index_unit)
            ),
            Self::CounterExhausted => {
                f.write_str("HLC counter exhausted: the clock cannot mint a later stamp")
            }
            Self::MalformedDrawerId { drawer_id } => {
                write!(f, "drawer id '{drawer_id}' is not a hyphenated UUID")
            }
            Self::RetrainBasisReasonRequired => {
                f.write_str("a basis retrain is queued only with a reason")
            }
        }
    }
}

/// Uppercase hyphenated, as Swift's `UUID` prints; `uuid`'s own Display is lowercase.
fn upper(uuid: &Uuid) -> String {
    format!("{:X}", uuid.hyphenated())
}

/// Swift's case name, which is what Swift's string interpolation prints.
fn refusal_name(reason: &FederatedReadRefusalReason) -> &'static str {
    match reason {
        FederatedReadRefusalReason::NoActiveGrant => "noActiveGrant",
        FederatedReadRefusalReason::GrantExpired => "grantExpired",
        FederatedReadRefusalReason::GrantRevoked => "grantRevoked",
        FederatedReadRefusalReason::BudgetExhausted => "budgetExhausted",
        FederatedReadRefusalReason::CustodyRefused => "custodyRefused",
        FederatedReadRefusalReason::InvalidGrantSignature => "invalidGrantSignature",
    }
}

fn mode_name(mode: CorpusOperatingMode) -> &'static str {
    match mode {
        CorpusOperatingMode::Standalone => "standalone",
        CorpusOperatingMode::Attached => "attached",
    }
}

/// Compared, not matched: CorpusKit's `standalone-passages` feature adds a
/// token-window variant a `match` could not name in every build.
fn index_unit_name(index_unit: &CorpusIndexUnitPolicy) -> String {
    if *index_unit == CorpusIndexUnitPolicy::WholeContent {
        return "wholeContent".to_owned();
    }
    // Only a build with `standalone-passages` reaches here, and GLK does not enable it.
    format!("{index_unit:?}")
}
