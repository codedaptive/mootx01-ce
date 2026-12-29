//! Shared helpers for the `_distilled_from` and provenance privacy tests: a hand-built
//! provenance tunnel and the vault's markdown walk.

use std::path::{Path, PathBuf};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    frames::TunnelCaptureFrame,
    tunnel_operational::{TunnelKind, TunnelOriginClass},
};

use crate::charter_support::{walkdir_all, NOW};

// ─────────────────────────────────────────────────────────────────
// Provenance tunnel target privacy
// ─────────────────────────────────────────────────────────────────

/// One end of a provenance tunnel: the drawer it names, and the wing and room
/// that drawer is filed under in the tunnel frame.
pub(super) struct ProvenanceEnd<'a> {
    pub(super) drawer_id: &'a str,
    pub(super) wing: &'a str,
    pub(super) room: &'a str,
}

/// Capture a `_distilled_from` provenance tunnel built by hand from a factoid
/// drawer to a source drawer.
pub(super) fn capture_provenance_tunnel(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    factoid: ProvenanceEnd<'_>,
    source: ProvenanceEnd<'_>,
) {
    let estate = coord.estate_for(handle).expect("estate_for");
    let mut frame = TunnelCaptureFrame::new(
        factoid.wing.to_owned(),
        factoid.room.to_owned(),
        source.wing.to_owned(),
        source.room.to_owned(),
        "_distilled_from".to_owned(),
        "test".to_owned(),
    );
    frame.source_drawer_id = Some(factoid.drawer_id.to_owned());
    frame.target_drawer_id = Some(source.drawer_id.to_owned());
    frame.kind = TunnelKind::References;
    frame.origin_class = TunnelOriginClass::Derived;
    estate.capture_tunnel(frame, NOW).expect("capture provenance tunnel");
}

/// All `.md` text under a vault, concatenated (shared helper for prov tests).
pub(super) fn prov_all_markdown(vault: &Path) -> String {
    walkdir_md(vault)
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect::<Vec<_>>()
        .join("\n")
}

// ─────────────────────────────────────────────────────────────────
// Filesystem helpers
// ─────────────────────────────────────────────────────────────────

/// Walk all `.md` files under `dir` recursively.
pub(super) fn walkdir_md(dir: &Path) -> Vec<PathBuf> {
    walkdir_all(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect()
}
