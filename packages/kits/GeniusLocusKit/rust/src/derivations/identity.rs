// identity.rs: provider-independent source and work identity, and the derivation digests.

mod derivation_identity;
mod source_revision;
mod swift_number_text;
mod work_key;

pub use derivation_identity::DerivationIdentity;
pub use source_revision::SourceRevision;
pub(crate) use swift_number_text::swift_number_text;
pub use work_key::WorkKey;
