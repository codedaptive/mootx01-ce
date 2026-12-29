//! Optional owning-domain authorization of cached outbound rows.

mod outbound_decision;
mod outbound_sync_authorizing;
mod sync_manifest_authorize_outbound;
mod sync_manifest_outbound_decision;

pub use outbound_decision::OutboundDecision;
pub use outbound_sync_authorizing::OutboundSyncAuthorizing;
