//! The Community LAN endpoints: their result models, the eligibility
//! engine, the coordinator, the tools' routes and their listings. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/: its LAN*.swift model files,
//! CommunityLANCoordinator.swift and the LAN routing of
//! CommunityContractDispatch.swift.
//!
//! The models serialize to the exact JSON shapes of the five LAN endpoints'
//! results (fixtures/lan.json). The engine counts the records of the capture
//! ledger, `capture-ledger.json` in the layout directory, that may be served
//! over the LAN: sensitivity normal or elevated, export-eligible and
//! LAN-eligible. No Rust code writes that ledger, so the daemon's counts are
//! 0/0. Rust has no LAN listener (it follows OAuth, R-95, R-98): status is
//! always `stopped` and start always `denied{lan-authority-missing}`, as
//! production Swift answers.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_lan_coordinator;
mod is_lan_eligible;
mod lan_authentication;
mod lan_constants;
pub(crate) mod lan_dispatch;
mod lan_eligibility_counts;
mod lan_eligibility_outcome;
mod lan_ledger_entry;
mod lan_policy;
mod lan_start_outcome;
mod lan_status;
mod lan_stop_outcome;
mod lan_tool_specs;
mod read_lan_ledger;

pub use community_lan_coordinator::CommunityLanCoordinator;
pub use is_lan_eligible::is_lan_eligible;
pub use lan_authentication::LanAuthentication;
pub use lan_constants::{CAPTURE_LEDGER_FILE, LAN_POLICY_DESCRIPTION};
pub use lan_eligibility_counts::lan_eligibility_counts;
pub use lan_eligibility_outcome::LanEligibilityOutcome;
pub use lan_ledger_entry::LanLedgerEntry;
pub use lan_policy::LanPolicy;
pub use lan_start_outcome::LanStartOutcome;
pub use lan_status::LanStatus;
pub use lan_stop_outcome::LanStopOutcome;
pub use lan_tool_specs::lan_tool_specs;
pub use read_lan_ledger::read_lan_ledger;
pub(crate) use lan_dispatch::lan_dispatch;
