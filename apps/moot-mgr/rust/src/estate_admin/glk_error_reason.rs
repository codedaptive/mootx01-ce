//! The reason text `estate_admin`'s verb results carry for a `GeniusLocusKitError`.

use genius_locus_kit::GeniusLocusKitError;

/// The reason text for a `GeniusLocusKitError`, surfaced in the verb result: GLK's Display
/// text, which renders each case GLK shares with Swift exactly as Swift's
/// `GeniusLocusKitError.description`. `IdentityFolderRequired` is Rust-only and renders as its
/// case name, the reason text MOOT_MGR_SPEC names for that refusal.
pub(super) fn glk_error_reason(e: &GeniusLocusKitError) -> String {
    match e {
        GeniusLocusKitError::IdentityFolderRequired => "IdentityFolderRequired".to_string(),
        other => other.to_string(),
    }
}
