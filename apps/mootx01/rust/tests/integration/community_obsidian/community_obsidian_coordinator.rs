//! `CommunityObsidianCoordinator`'s endpoints end to end: select_vault,
//! enable, disable, retry, resume, the health check, status and authorization.
//!
//! Integration group: it reads and writes obsidian-authorization.json and
//! obsidian-state.json in a temporary layout directory, and creates, writes
//! and removes a vault folder beside them.
//!
//! The tests live in `community_obsidian_coordinator/`; shared setup is in `support`.

mod authorization;
mod enable_disable;
mod retry_resume;
mod status_and_health;
mod support;
