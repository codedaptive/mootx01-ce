// grant.rs — Grant types, their signing tokens, and the grant error enum.
//
// The signing payload covers every grant field except the signature.
//
// Date representation: `issued_at`, `revoked_at`, and `decay_started_at` are
// f64 Unix epoch seconds (1970-01-01 UTC) in memory (SPEC I-9a). Stored dates
// are read through the PersistenceKit codec (`timestamp::parse_iso8601`); a
// native `TypedValue::Timestamp` is epoch milliseconds and is divided by 1000.
//
// The signing token is the cross-port contract (R-22): it carries `issued_at`,
// the `until:` instant and the decay `start:` as Apple reference-date seconds
// (2001-01-01 UTC), the form Swift signs with `timeIntervalSinceReferenceDate`.
// Every token builder converts through `reference_date_seconds`
// (`grant/signing_format.rs`), so a grant signed in either port verifies in the
// other.

mod custody_mode;
mod decay_policy;
mod drift_rate;
// `Grant` lives in `grant/grant.rs`, named after its type like every piece here.
#[allow(clippy::module_inception)]
mod grant;
mod grant_error;
mod grant_lifetime;
mod grant_options;
mod grant_scope;
mod issue_grant_result;
mod re_share_permission;
mod signing_format;
mod stored_grant;

pub use custody_mode::CustodyMode;
pub use decay_policy::DecayPolicy;
pub use drift_rate::DriftRate;
pub use grant::Grant;
pub use grant_error::GrantError;
pub use grant_lifetime::GrantLifetime;
pub use grant_options::GrantOptions;
pub use grant_scope::GrantScope;
pub use issue_grant_result::IssueGrantResult;
pub use re_share_permission::ReSharePermission;
pub use stored_grant::StoredGrant;
