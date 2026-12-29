//! Error-message parity + FDC seam classification tests.
//!
//! Error surfacing: verifies that errors at the MCP boundary carry
//! actionable English reasons, not raw Rust type names like
//! `VerbDispatchError`, `UnderlyingEstateFailure`, `GeniusLocusKitError`, etc.
//!
//! One-door (FDC seam): verifies that `moot_file_memory` content is classified
//! in the GeniusLocusKit capture seam (`capture_with_mode`), not per-caller.
//! The standard path produces a real classified code; later tests cover
//! unclassifiable content and high-frequency jargon where "000" (the UDC root)
//! or non-empty is the accepted fallback.

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

mod boundary_error_messages;
mod fdc_seam_classification;
mod capture_seam_parity;
