//! `CommunityLanCoordinator`: the five LAN endpoints' answers. Rust twin of
//! the status, policy, start, stop and refresh endpoints of
//! apps/mootx01/Sources/MootCommunityDaemon/CommunityLANCoordinator.swift.
//!
//! Rust has no LAN listener: it follows OAuth (R-95, R-98). So start is always
//! `denied{lan-authority-missing}`, the answer production Swift gives, whose
//! daemon builds its coordinator without authority; status is always
//! `stopped`, and serving is never restored on restart because nothing
//! serves. Policy and refresh count the capture ledger live.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use super::lan_constants::LAN_POLICY_DESCRIPTION;
use super::lan_eligibility_counts::lan_eligibility_counts;
use super::lan_eligibility_outcome::LanEligibilityOutcome;
use super::lan_policy::LanPolicy;
use super::lan_start_outcome::LanStartOutcome;
use super::lan_status::LanStatus;
use super::lan_stop_outcome::LanStopOutcome;

/// Answers the LAN endpoints over the capture ledger in `layout_dir`. Each
/// answer is the bare result object: Swift's LAN endpoints carry no MCP
/// envelope.
pub struct CommunityLanCoordinator {
    layout_dir: PathBuf,
    /// Set only by tests, to reach the `lan-policy-forbidden` refusal, as
    /// Swift's `policyForbidsRefresh`; false in the daemon.
    policy_forbids_refresh: AtomicBool,
}

impl CommunityLanCoordinator {
    pub fn new(layout_dir: PathBuf) -> Self {
        Self { layout_dir, policy_forbids_refresh: AtomicBool::new(false) }
    }

    /// Always `stopped`: there is no listener to be in any other state.
    pub fn status(&self) -> Value {
        LanStatus::Stopped.to_json()
    }

    /// The capture ledger's counts, read at each call, and the policy text.
    pub fn policy(&self) -> Value {
        let (eligible_count, ineligible_count) = lan_eligibility_counts(&self.layout_dir);
        LanPolicy { eligible_count, ineligible_count, policy_description: LAN_POLICY_DESCRIPTION.into() }.to_json()
    }

    /// Always `denied{lan-authority-missing}`, before any bind: the answer of
    /// production Swift, which has no LAN authority.
    pub fn start(&self) -> Value {
        LanStartOutcome::Denied { reason: "lan-authority-missing".into() }.to_json()
    }

    /// Always `stopped`: stopping what never serves is Swift's idempotent stop.
    pub fn stop(&self) -> Value {
        LanStopOutcome::Stopped.to_json()
    }

    /// `refused{lan-policy-forbidden}` when the policy forbids a refresh, else
    /// the ledger's counts read now.
    pub fn refresh_eligibility(&self) -> Value {
        if self.policy_forbids_refresh.load(Ordering::Relaxed) {
            return LanEligibilityOutcome::Refused { reason: "lan-policy-forbidden".into() }.to_json();
        }
        let (eligible_count, ineligible_count) = lan_eligibility_counts(&self.layout_dir);
        LanEligibilityOutcome::Updated { eligible_count, ineligible_count }.to_json()
    }

    /// Makes every later refresh `refused{lan-policy-forbidden}` (Swift
    /// `enablePolicyForbidsRefresh`).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn enable_policy_forbids_refresh(&self) {
        self.policy_forbids_refresh.store(true, Ordering::Relaxed);
    }
}
