//! Strict shared v2 argument decoding.
//!
//! V2 accepts canonical argument spellings only.  These helpers reject
//! unknown fields and malformed scalar values before a typed operation runs.

// Every error the decoders in this module build is worded identically in both
// ports (message, `allowed` and `correction`, byte for byte), and the
// top-level message is the data message. `data.path` is JSONPath (`$.key`, `$`
// for the arguments object), the form ARIA_MCP_INTERFACE.md § 16.1 (Error
// boundary) sets for both ports. The shared fixture
// `Tests/Conformance/aria_v2_argument_error_parity.json` pins the rest in both
// ports.

mod argument_path;
mod canonical_uuid;
mod decode_uuid;
mod echo;
mod invalid_scalar;
mod json_path;
mod json_path_member;
mod missing;
mod not_an_object;
mod optional_bool;
mod optional_integer;
mod optional_string;
mod optional_uuid;
mod reject_unknown_fields;
mod require_exactly_one;
mod required_bool;
mod required_string;
mod required_uuid;
mod required_value;
mod strict_object;
mod v2_decode_result;
mod v2_invalid_argument;
mod v2_invalid_argument_impl;

pub use canonical_uuid::canonical_uuid;
pub use decode_uuid::decode_uuid;
pub use echo::echo;
pub use invalid_scalar::invalid_scalar;
pub use json_path::json_path;
pub use json_path_member::json_path_member;
pub(crate) use missing::missing;
pub use not_an_object::not_an_object;
pub use optional_bool::optional_bool;
pub use optional_integer::optional_integer;
pub use optional_string::optional_string;
pub use optional_uuid::optional_uuid;
pub use reject_unknown_fields::reject_unknown_fields;
pub use require_exactly_one::require_exactly_one;
pub use required_bool::required_bool;
pub use required_string::required_string;
pub use required_uuid::required_uuid;
pub use strict_object::strict_object;
pub use v2_decode_result::V2DecodeResult;
pub use v2_invalid_argument::V2InvalidArgument;
