//! Community daemon contract surface. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon.
//!
//!   bookmark_argument — the `bookmark` argument field: non-empty strict
//!                      base64, decoded
//!   community_dispatch_for — the community dispatch over the served estate
//!   community_layout_dir — the directory of the lifecycle sidecars,
//!                      review-state.json and transfer-jobs.json, and of the
//!                      manager lane's verifier and setup challenge files
//!   community_layout_dir_under — the same folder inside a given configuration
//!                      directory
//!   community_provider_state_for — the daemon's live identity for the served
//!                      estate
//!   community_review_unlock_from_policy — the review unlock from AriaMcpKit's
//!                      recall policy; built with `amk-community-hook`
//!   community_tool_handler — AriaMcpKit's `CommunityToolHandler` for
//!                      `CommunityDispatch`; built with `amk-community-hook`
//!   contract         — contract constants, the MCP result envelope, argument
//!                      parsing and the tool dispatch, which hands the review
//!                      tools to `review`, the Obsidian tools to `obsidian`, the
//!                      transfer tools to `transfer` and the LAN tools to
//!                      `lan`, one item per file under `contract/`
//!                      (Swift CommunityContractDispatch, CommunityContractConstants)
//!   decode_base64    — strict standard base64, as Swift's
//!                      `Data(base64Encoded:)` reads it
//!   encode_base64    — standard base64 with padding and base64url without
//!                      (RFC 4648)
//!   estate_lifecycle — the six estate-lifecycle endpoints over an estate opener
//!                      and two JSON sidecars, one item per file under
//!                      `estate_lifecycle/` (Swift CommunityEstateLifecycleCoordinator,
//!                      its model files)
//!   glk_estate_opener — the estate opener over the served estate
//!   glk_review_estate — the review estate over the served estate, through
//!                      GeniusLocusKit's coordinator
//!   glk_transfer_estate — the transfer estate over the served estate, through
//!                      GeniusLocusKit's coordinator and VaultKit's JSON import
//!                      and exchange export
//!   known_fields     — an argument object refused when it holds a key the
//!                      tool does not take
//!   lan              — the five LAN endpoints: result models, the capture
//!                      ledger's eligibility counts, the coordinator, routes and
//!                      listings, one item per file under `lan/` (Swift
//!                      the LAN* model files, CommunityLANCoordinator). No
//!                      listener: start is always denied{lan-authority-missing},
//!                      as production Swift; the listener follows OAuth (R-95,
//!                      R-98)
//!   manager_lane     — the manager lane: the gate (the setup window, the
//!                      SCRAM-SHA-256 exchange, session tokens, the throttle
//!                      and the owner-only verifier file), its loopback HTTP
//!                      listener and router, and the Rust-only setup-control
//!                      port, one item per file under `manager_lane/`
//!                      (Swift ManagerLane/)
//!   manager_lane_run — the manager lane and its setup-control port as
//!                      `mootx01 serve` starts and stops them
//!   manager_lane_unavailable_line — the stderr line for a manager lane
//!                      listener that cannot start, as Swift prints it
//!   obsidian         — the six Obsidian endpoints: result models, the vault
//!                      authorization and sync state sidecars, the vault note
//!                      count, the coordinator over a vault sync, and the
//!                      Obsidian tools' routes and listings, one item per file
//!                      under `obsidian/` (Swift Obsidian* model files,
//!                      CommunityObsidianCoordinator)
//!   resident_vault_sync — the vault sync over VaultKit's resident service on
//!                      the served estate; built with `vault-resident-hook`
//!   resolve_bookmark — the location a community bookmark names: a file URL
//!                      in UTF-8 text (Swift CommunityBookmarkResolution's
//!                      second form; Rust has no bookmark API)
//!   review           — the six review endpoints over a review estate and the
//!                      review-state.json sidecar, and the review tools'
//!                      routes and listings (Swift
//!                      CommunityReviewCoordinator, the Review* model files)
//!   review_expunge_result — a GeniusLocusKit expunge result as the review
//!                      reads it
//!   served_community_handler — the resident serve's community tools, built
//!                      once the runtime attaches its served estate
//!   served_community_handler_tool_handler — AriaMcpKit's
//!                      `CommunityToolHandler` for `ServedCommunityHandler`;
//!                      built with `amk-community-hook`
//!   served_estate    — the estate the serve has already opened
//!   setup_control_enabled — whether the serve starts the setup-control port:
//!                      off the Mac only (S-547 item 6)
//!   text_argument    — a non-empty string argument field, kept as sent
//!   transfer         — the nine transfer endpoints: result models, the job
//!                      sidecar, the plan helpers, the coordinator over a
//!                      transfer estate and a job runner, and the transfer
//!                      tools' routes and listings, one item per file under
//!                      `transfer/` (Swift Transfer*, Export* and Job* model files,
//!                      CommunityTransferCoordinator)
//!   wire_uuids       — the UUID arguments of a tool that takes only UUIDs

mod bookmark_argument;
mod community_dispatch_for;
pub mod community_layout_dir;
mod community_layout_dir_under;
mod community_provider_state_for;
#[cfg(feature = "amk-community-hook")]
mod community_review_unlock_from_policy;
#[cfg(feature = "amk-community-hook")]
mod community_tool_handler;
pub mod contract;
pub(crate) mod decode_base64;
pub(crate) mod encode_base64;
pub mod estate_lifecycle;
mod glk_estate_opener;
mod glk_review_estate;
mod glk_transfer_estate;
mod known_fields;
pub mod lan;
pub mod manager_lane;
pub mod manager_lane_run;
mod manager_lane_unavailable_line;
pub mod obsidian;
#[cfg(feature = "vault-resident-hook")]
mod resident_vault_sync;
mod resolve_bookmark;
pub mod review;
mod review_expunge_result;
pub mod served_community_handler;
#[cfg(feature = "amk-community-hook")]
mod served_community_handler_tool_handler;
mod served_estate;
pub mod setup_control_enabled;
mod text_argument;
pub mod transfer;
mod wire_uuids;

pub(crate) use bookmark_argument::bookmark_argument;
pub use community_dispatch_for::community_dispatch_for;
pub use community_provider_state_for::community_provider_state_for;
pub(crate) use decode_base64::decode_base64;
pub use glk_estate_opener::GlkEstateOpener;
pub use glk_review_estate::GlkReviewEstate;
pub use glk_transfer_estate::GlkTransferEstate;
#[cfg(feature = "vault-resident-hook")]
pub use resident_vault_sync::ResidentVaultSync;
pub(crate) use resolve_bookmark::resolve_bookmark;
pub use served_estate::ServedEstate;
pub(crate) use text_argument::text_argument;
