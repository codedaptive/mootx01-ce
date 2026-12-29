//! Stable GLK estate-format identity owned by the current runtime.
//!
//! Concrete historical migrations live in the optional sibling migration
//! crate. Core knows only how to stamp a fresh estate and require the one
//! format it can serve.

mod estate_format_error;
mod estate_format_error_display;
mod estate_format_store;
mod estate_format_version;
mod migration_required_cause;
mod open_refusal_text;

pub use estate_format_error::EstateFormatError;
pub use estate_format_store::EstateFormatStore;
pub use estate_format_version::EstateFormatVersion;
pub use migration_required_cause::MigrationRequiredCause;
pub(crate) use open_refusal_text::open_refusal_text;
