//! Shared helpers for the live PostgreSQL tests: the PERSISTENCEKIT_PG_URL
//! guard, unique names, the capture frame and the required-switch decision.

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn url() -> Option<String> {
    match std::env::var("PERSISTENCEKIT_PG_URL") {
        Ok(u) if !u.is_empty() => Some(u),
        _ => {
            eprintln!("postgres_live_tests: skipped (PERSISTENCEKIT_PG_URL unset)");
            None
        }
    }
}

/// `prefix` plus a fresh uuid: a wing or room name no other case and no
/// earlier run on the shared database has used.
pub(super) fn unique(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::new_v4().simple())
}

pub(super) fn frame(content: &str, wing: &str, room: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, room, LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
    f.wing = Some(wing.to_string());
    f
}

/// Whether the live upgrade can run, must fail for lack of a URL, or records a skip.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum RequiredSwitchDecision {
    Run(String),
    Fail,
    Skip,
}

/// A non-empty URL always runs; without it, only the exact required flag "1" fails.
pub(super) fn required_switch_decision(url: Option<&str>, required: Option<&str>) -> RequiredSwitchDecision {
    match url {
        Some(url) if !url.is_empty() => RequiredSwitchDecision::Run(url.to_owned()),
        _ if required == Some("1") => RequiredSwitchDecision::Fail,
        _ => RequiredSwitchDecision::Skip,
    }
}
