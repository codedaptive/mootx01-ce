//! The provider's capability digest, borrowed from the catalog.

use super::DIGEST;

pub(crate) fn digest() -> &'static str {
    &DIGEST
}
