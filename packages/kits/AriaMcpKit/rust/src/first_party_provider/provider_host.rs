//! What the dispatcher lends the provider for one call.

use context_distill_lib::complete_content::ReferenceExpansionLimits;

use crate::estate_posture::EstatePosture;
use crate::estate_registry::EstateRegistry;

use super::Sessions;

/// What the dispatcher lends the provider for one call. The provider reads no
/// grant ledger: every ceiling it applies is passed explicitly.
pub(crate) struct ProviderHost<'a> {
    pub(crate) registry: &'a EstateRegistry,
    pub(crate) posture: EstatePosture,
    pub(crate) reference_expansion_limits: ReferenceExpansionLimits,
    pub(crate) sessions: &'a Sessions,
}
