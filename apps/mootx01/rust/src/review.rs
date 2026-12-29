//! review — deterministic review session engine.
//!
//! Produces byte-identical ReviewSession JSON for the same (kind, drawers, now)
//! inputs. The parity contract is enforced by
//! the shared canonical vector files in apps/mootx01/testdata/review-vectors/*.json.
//!
//! # ID Derivation
//!
//! All session/section/item/action/group/choice IDs use `derive_id`:
//!   SHA-256(NAMESPACE_BYTES + components.join("\0")), first 16 bytes,
//!   version bits = 0x50 (byte 6 high nibble), variant bits = 0x80 (byte 8 high two).
//!
//! Namespace: 4c6f7257-5265-7669-6577-000000000001 ("LocuRevi" + zeros).
//! Changing this namespace breaks all canonical vectors.
//!
//! # Estate Fingerprint
//!
//! SHA-256(sorted_active_IDs.join("\n")), first 32 hex chars, colon, active count.
//! An empty estate: SHA-256("") → e3b0c44298fc1c149afbf4c8996fb924... (first 32 chars).
//!
//! # Section Ordering
//!
//! Drawers sorted filedAt DESC then id ASC; cap 20.
//! One section per kind (titles: "First priorities" / "Today's items" / "This week's items").
//!
//! # Action Ordering
//!
//! One action per active drawer, sorted by drawer id ASC; cap 20.
//!
//! # Duplicate Detection
//!
//! Pass 1 — same normalized subject (NFC + lowercase + whitespace-collapse; uses
//!           unicode-normalization crate for full NFC spec compliance).
//! Pass 2 — identical trimmed content.
//! First match wins per drawer; groups sorted by group UUID string ASC.

mod build_obj;
mod derive_id;
mod detect_duplicates;
mod drawer_input;
mod drawer_subject;
mod drawers_from_vector;
mod estate_fingerprint;
mod generate_session;
mod generate_session_with_state;
mod is_swift_whitespace;
mod normalize_json;
mod normalize_subject;
mod offered_action_drawers;
mod review_kind;
mod review_kind_impl;
mod review_namespace;
mod trim_swift_whitespaces;
#[cfg(test)]
mod review_test_support;

pub use derive_id::derive_id;
pub use drawer_input::DrawerInput;
pub use drawers_from_vector::drawers_from_vector;
pub use estate_fingerprint::estate_fingerprint;
pub use generate_session::generate_session;
pub use generate_session_with_state::generate_session_with_state;
pub use normalize_json::normalize_json;
pub(crate) use offered_action_drawers::offered_action_drawers;
pub use review_kind::ReviewKind;

use build_obj::build_obj;
use detect_duplicates::detect_duplicates;
use drawer_subject::drawer_subject;
use trim_swift_whitespaces::trim_swift_whitespaces;
