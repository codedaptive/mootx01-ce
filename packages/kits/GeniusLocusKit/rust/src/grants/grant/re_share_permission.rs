// re_share_permission.rs — ReSharePermission, whether a grantee may re-share, and its token.

/// Whether and how a grantee may re-share, per §6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReSharePermission {
    None,
    WithAudit,
    Free,
}

impl ReSharePermission {
    pub fn signing_token(&self) -> &'static str {
        match self {
            ReSharePermission::None => "none",
            ReSharePermission::WithAudit => "withAudit",
            ReSharePermission::Free => "free",
        }
    }
}
