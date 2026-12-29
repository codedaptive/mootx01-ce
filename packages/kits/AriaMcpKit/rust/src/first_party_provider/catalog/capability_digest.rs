//! The provider's capability digest, as an owned string.

use super::digest;

/// The capability digest of [`super::descriptors`], computed with the v2 digest.
pub fn capability_digest() -> String {
    digest().to_owned()
}
