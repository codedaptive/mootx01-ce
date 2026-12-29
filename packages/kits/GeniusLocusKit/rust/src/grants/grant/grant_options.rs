// grant_options.rs — GrantOptions, the caller's request to issue a grant.

use uuid::Uuid;

use super::{CustodyMode, GrantLifetime, GrantScope, ReSharePermission};

/// Options for issuing a grant.
#[derive(Debug, Clone)]
pub struct GrantOptions {
    pub grantee_estate_id: Uuid,
    pub scope: GrantScope,
    pub custody_mode: CustodyMode,
    pub lifetime: GrantLifetime,
    pub content_level: i64,
    pub re_share_permission: ReSharePermission,
}
